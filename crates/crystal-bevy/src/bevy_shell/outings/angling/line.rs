//! One fixed simulation for all rods. The lake clock is independent of RPG
//! fast-forward, controller repeat and the rendering refresh rate.
use crystal_core::input::GameButton;
use crystal_core::northstar::weather::Weather;

use super::super::canvas::wave;
use super::water::{Habitat, SURFACE, Slot, Water, behavior};

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) enum Pace {
    Calm,
    #[default]
    Steady,
    Sport,
}

impl Pace {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Calm => "CALM",
            Self::Steady => "STEADY",
            Self::Sport => "SPORT",
        }
    }

    fn change(self, back: bool) -> Self {
        [Self::Calm, Self::Steady, Self::Sport][(self as usize + if back { 2 } else { 1 }) % 3]
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Tackle {
    Spoon,
    Berry,
    Jig,
    Glow,
    Prism,
}

impl Tackle {
    pub(super) const ALL: [Self; 5] =
        [Self::Spoon, Self::Berry, Self::Jig, Self::Glow, Self::Prism];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Spoon => "SPOON",
            Self::Berry => "BERRY",
            Self::Jig => "JIG",
            Self::Glow => "GLOW",
            Self::Prism => "PRISM",
        }
    }

    pub(super) fn needed(self) -> u32 {
        match self {
            Self::Spoon | Self::Berry => 0,
            Self::Jig => 2,
            Self::Glow => 5,
            Self::Prism => 10,
        }
    }

    pub(super) fn tip(self) -> &'static str {
        match self {
            Self::Spoon => "LONGER HOOK WINDOW",
            Self::Berry => "SPEND 1 BERRY FOR RANGE",
            Self::Jig => "DEEP DROP  LESS DRIFT",
            Self::Glow => "FAST BITE IN DARK WATER",
            Self::Prism => "DRAWS RARER SCHOOLS",
        }
    }

    fn hook_window(self) -> i32 {
        if self == Self::Spoon { 124 } else { 92 }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Stage {
    Aim,
    Flight,
    Drift,
    Nibble,
    Strike,
    Fight,
    Landed,
    Lost(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Event {
    Quiet,
    Cast,
    Splash,
    Nibble,
    Strike,
    Hook,
    Pull,
    Spook(&'static str),
    Land,
}

struct Swimmer {
    slot: Slot,
    phase: i32,
    center: i32,
    depth: i32,
    pace: i32,
    size: i32,
    power: i32,
    rest: i32,
    run: i32,
    leaps: bool,
    favorite: Tackle,
}

pub(super) struct Line {
    pub(super) stage: Stage,
    pub(super) water: Habitat,
    pub(super) tackle: Tackle,
    pub(super) age: i32,
    pub(super) total: i32,
    pub(super) paused: bool,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) reach: i32,
    pub(super) wind: i32,
    pub(super) target: usize,
    pub(super) interest: i32,
    pub(super) window: i32,
    pub(super) tension: i32,
    pub(super) distance: i32,
    pub(super) clean: bool,
    pub(super) shadow: bool,
    pub(super) counter: i32,
    pub(super) stamina: i32,
    pub(super) best_hook: bool,
    pub(super) accuracy: i32,
    pub(super) class: usize,
    pub(super) pace: Pace,
    pub(super) manual: bool,
    pub(super) drag: i32,
    pub(super) jig: i32,
    pub(super) early: bool,
    pub(super) matched: bool,
    pub(super) perfect: bool,
    school: [Swimmer; 3],
    cooldown: i32,
    rate: i32,
    delay: i32,
    fraction: usize,
    reeling: bool,
    lean: i32,
    last_target: Option<usize>,
    initial_distance: i32,
    strain: i32,
}

impl Line {
    pub(super) fn new(
        water: &Water,
        class: usize,
        tackle: Tackle,
        weather: Weather,
        seed: u64,
    ) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        let ice = water.habitat == Habitat::Ice;
        let reach = if ice { 134 } else { [99, 124, 147][class] };
        let wind = if matches!(water.habitat, Habitat::Ice | Habitat::Cavern) {
            0
        } else {
            let strength = match weather {
                Weather::Wind | Weather::Storm => 11,
                Weather::Rain | Weather::Snow => 6,
                _ => 3,
            };
            rng.i32(-strength..=strength)
        };
        let school = std::array::from_fn(|i| {
            let slot = water.choose(&mut rng, tackle == Tackle::Prism && i != 0);
            let p = behavior(&slot.name);
            let channel = [49, 68, 88][i];
            let drift = rng.i32(-4..=4);
            let depth = match slot.name.as_str() {
                "TESSLARV" => 90,
                _ if p.depth == SURFACE => SURFACE,
                _ => ((channel + p.depth * 2) / 3 + drift).clamp(47, 90),
            };
            Swimmer {
                slot,
                phase: rng.i32(0..240),
                center: 37 + i as i32 * (reach - 56) / 2,
                depth,
                pace: p.speed + rng.i32(-6..=6),
                size: rng.i32(78..=122) + i as i32 * 3,
                power: p.power,
                rest: p.rest + rng.i32(-6..=6),
                run: p.run,
                leaps: p.leap,
                favorite: p.lure,
            }
        });
        Self {
            stage: Stage::Aim,
            water: water.habitat,
            class,
            tackle,
            age: 0,
            total: 0,
            paused: false,
            x: 24,
            y: if school.iter().all(|fish| fish.depth == SURFACE) {
                SURFACE
            } else if tackle == Tackle::Jig {
                91
            } else {
                69
            },
            reach,
            wind,
            target: 0,
            interest: 0,
            window: tackle.hook_window(),
            tension: 44,
            distance: 100,
            clean: true,
            best_hook: false,
            accuracy: 0,
            shadow: water.current,
            counter: 0,
            stamina: 100,
            school,
            cooldown: 0,
            rate: 2 + i32::from(water.bite) / 110 + i32::from(weather.wet()),
            delay: rng.i32(55..=90),
            pace: Pace::Steady,
            manual: false,
            drag: 1,
            jig: 0,
            early: false,
            matched: false,
            perfect: false,
            fraction: 0,
            reeling: false,
            lean: 0,
            last_target: None,
            initial_distance: 100,
            strain: 0,
        }
    }

    pub(super) fn aim_at_depth(&mut self, depth: i32) {
        if self.school.iter().all(|fish| fish.depth == SURFACE) {
            self.y = SURFACE;
        } else if depth != SURFACE || self.has_surface() {
            self.y = depth;
        }
    }

    pub(super) fn rig(&mut self, tackle: Tackle, depth: i32) {
        self.tackle = tackle;
        self.window = tackle.hook_window();
        self.aim_at_depth(depth);
    }

    pub(super) fn catch(&self) -> &Slot {
        &self.school[self.target].slot
    }

    pub(super) fn skims(&self, index: usize) -> bool {
        self.school[index].depth == SURFACE
    }

    pub(super) fn has_surface(&self) -> bool {
        self.school.iter().any(|fish| fish.depth == SURFACE)
    }

    pub(super) fn on_surface(&self) -> bool {
        self.y == SURFACE
    }

    /// Use each swimmer's final roll for campaign scaling, not the start
    /// of the weighted interval. All subsequent displays use this value.
    pub(super) fn bind_levels(&mut self, scale: impl Fn(u8, u8) -> u8) {
        for fish in &mut self.school {
            fish.slot.level = scale(fish.slot.level, fish.slot.roll);
        }
    }

    pub(super) fn length(&self) -> u16 {
        self.length_of(self.target)
    }

    fn length_of(&self, i: usize) -> u16 {
        let fish = &self.school[i];
        (u32::from(fish.slot.base) * fish.size as u32 / 100) as u16
    }

    /// A compressed scale keeps small species legible while preserving
    /// the same individual's relative size on the line and on the bottom.
    pub(super) fn body_size(&self, i: usize) -> i32 {
        let mm = i32::from(self.length_of(i));
        14 + (mm.isqrt() / 8).clamp(1, 8)
    }

    pub(super) fn score(&self) -> u16 {
        // Ratios keep every species competitive across all three rods.
        let size = self.school[self.target].size;
        (size
            + self.accuracy
            + if self.best_hook { 18 } else { 0 }
            + if self.clean { 18 } else { 0 }
            + if self.perfect { 5 } else { 0 }) as u16
    }

    pub(super) fn swimmer(&self, i: usize) -> (&str, i32, i32, bool) {
        let fish = &self.school[i];
        let t = self.total + fish.phase;
        let range = 18 + i as i32;
        let mut x = fish.center - range + wave(t, fish.pace, range * 2);
        let mut y = fish.depth - 4 + wave(t + 17, 52, 8);
        if matches!(self.stage, Stage::Drift | Stage::Nibble | Stage::Strike)
            && self.last_target == Some(i)
        {
            let follow = self.interest.clamp(0, 100);
            x += (self.x - x) * follow / 100;
            y += (self.y - y) * follow / 100;
        }
        let facing = if self.last_target == Some(i)
            && self.interest > 0
            && self.stage == Stage::Drift
            && x != self.x
        {
            x < self.x
        } else {
            (t / fish.pace) % 2 == 0
        };
        // A skimmer follows the float horizontally and cannot dive after
        // the bait when the player lowers it.
        if self.skims(i) {
            y = SURFACE;
        }
        (&fish.slot.name, x, y, facing)
    }

    pub(super) fn landing_x(&self) -> i32 {
        if self.stage == Stage::Aim {
            (self.x + self.wind).clamp(12, self.reach)
        } else {
            self.x
        }
    }

    fn rhythm(&self) -> (i32, i32, i32) {
        let fish = &self.school[self.target];
        // An opening lull gives the trainer time to read the hook. As the
        // swimmer tires, its runs shorten and recovery stretches out.
        let period = fish.rest + fish.run;
        let run = fish.run * (50 + self.stamina / 2) / 100;
        (self.age / period, self.age % period, period - run)
    }

    pub(super) fn pull_left(&self) -> bool {
        let (cycle, phase, run) = self.rhythm();
        let turn = cycle * 2 + i32::from(phase >= run - 27);
        let seed = self.school[self.target].phase;
        (seed + turn + turn / 3) % 2 == 0
    }

    pub(super) fn surging(&self) -> bool {
        let (_, phase, run) = self.rhythm();
        self.stage == Stage::Fight && self.stamina > 0 && phase >= run
    }

    pub(super) fn warning(&self) -> bool {
        let (_, phase, run) = self.rhythm();
        self.stage == Stage::Fight && self.stamina > 0 && (run - 27..run).contains(&phase)
    }

    pub(super) fn jumping(&self) -> bool {
        self.surging() && self.school[self.target].leaps && self.water != Habitat::Ice
    }

    pub(super) fn fight_position(&self) -> (i32, i32) {
        let fish = &self.school[self.target];
        let distance = self.distance.clamp(0, self.initial_distance);
        let bank = if self.water == Habitat::Ice {
            self.x
        } else {
            16
        };
        let (_, phase, run) = self.rhythm();
        let amp = if self.surging() { 15 } else { 7 };
        let side = if self.pull_left() { -1 } else { 1 };
        let pull = side * wave(self.age, 28, amp) * (self.age.min(20)) / 20;
        let x = bank + (self.x - bank) * distance / self.initial_distance + pull;
        if self.on_surface() {
            return (x.clamp(12, 147), SURFACE);
        }
        let swim = wave(self.age + fish.phase, 30, 6) - 3;
        let mut y = 44 + (self.y - 44) * distance / self.initial_distance + swim;
        if self.jumping() {
            let half = ((fish.rest + fish.run - run) / 2).max(1);
            y -= wave(phase - run, half, (y - 38).max(0));
        }
        (x.clamp(12, 147), y.clamp(40, 93))
    }

    /// Pauses and text input never cache a held reel through a stage change.
    pub(super) fn held(&mut self, reel: bool, left: bool, right: bool) {
        self.reeling = !self.paused && reel && self.stage == Stage::Fight;
        self.lean = if !self.paused && self.stage == Stage::Fight {
            i32::from(right) - i32::from(left)
        } else {
            0
        };
    }

    pub(super) fn realtime(&mut self, ticks: usize) -> Event {
        if self.paused {
            return Event::Quiet;
        }
        // One input tick is 1/60 second. Keep quarter steps across draws.
        self.fraction += ticks
            * match self.pace {
                Pace::Calm => 2,
                Pace::Steady => 3,
                Pace::Sport => 4,
            };
        let steps = self.fraction / 4;
        self.fraction %= 4;
        self.tick(steps)
    }

    pub(super) fn drag_name(&self) -> &'static str {
        ["LIGHT", "MED", "FIRM"][self.drag as usize]
    }

    fn reel(&mut self) -> Event {
        let counter = self.counter > 0;
        let fish = &self.school[self.target];
        let run = self.surging();
        let force = if run { 16 + 2 * fish.power } else { 9 };
        self.tension += force + self.drag * 3 - if counter { 4 } else { 0 };
        self.cooldown = 16;
        if self.tension >= 100 {
            return self.lose("LINE SNAPPED");
        }
        if self.tension >= 87 {
            self.clean = false;
        }
        let gain = if run { 2 } else { 6 };
        self.distance -= gain + self.drag * 2 + self.class as i32 + if counter { 4 } else { 0 };
        self.stamina = (self.stamina - if counter { 9 } else { 6 }).max(0);
        if self.distance <= 0 {
            return self.land();
        }
        Event::Pull
    }

    fn fight(&mut self) -> Event {
        self.cooldown = (self.cooldown - 1).max(0);
        self.counter = (self.counter - 1).max(0);
        if self.lean != 0 {
            self.counter = if (self.lean > 0) == self.pull_left() {
                36
            } else {
                0
            };
        }
        if self.reeling && self.cooldown == 0 && self.age > 18 {
            return self.reel();
        }
        let surge = self.surging();
        if self.age % 6 == 0 {
            if surge && self.counter == 0 {
                self.tension += self.drag + self.school[self.target].power / 2;
                self.distance = (self.distance + 2 - self.drag).min(self.initial_distance + 14);
            } else if self.age > 25 && (!surge || self.age % 12 == 0) {
                self.tension -= 1;
            }
        }
        if self.age % 10 == 0 && surge && self.counter > 0 {
            self.stamina = (self.stamina - 2).max(0);
        }
        if !(14..=86).contains(&self.tension) {
            self.clean = false;
        }
        // A brief red-zone grace period applies to the fish's own momentum,
        // never to deliberate over-reeling or cutting the line.
        if self.tension >= 99 || self.tension <= 1 {
            self.tension = self.tension.clamp(1, 99);
            self.strain += 1;
            if self.strain >= 32 {
                return self.lose(if self.tension == 1 {
                    "HOOK CAME LOOSE"
                } else {
                    "LINE SNAPPED"
                });
            }
        } else {
            self.strain = 0;
        }
        if self.age >= 2_400 {
            return self.lose("IT GOT AWAY");
        }
        Event::Quiet
    }

    fn change(&mut self, stage: Stage) {
        self.stage = stage;
        self.age = 0;
    }

    pub(super) fn rod(&mut self, button: GameButton) -> Event {
        use GameButton::{A, B, Down, Left, Right, Start, Up};
        if self.paused {
            if matches!(button, Left | Right) {
                self.pace = self.pace.change(button == Left);
                self.fraction = 0;
                return Event::Quiet;
            }
            if button == B {
                self.paused = false;
                return self.lose("YOU CUT THE LINE");
            }
            if matches!(button, Start | A) {
                self.paused = false;
            }
            return Event::Quiet;
        }
        if button == Start {
            self.paused = true;
            self.held(false, false, false);
            return Event::Quiet;
        }
        if button == B && self.stage != Stage::Fight {
            return self.lose("REELED IN");
        }
        match self.stage {
            Stage::Aim if button == A => {
                self.x = self.landing_x();
                self.change(Stage::Flight);
                return Event::Cast;
            }
            Stage::Aim | Stage::Drift => match button {
                Up => self.y = (self.y - 9).max(if self.has_surface() { SURFACE } else { 42 }),
                Down => self.y = (self.y + 9).min(98),
                Left | Right if self.stage == Stage::Aim || self.water != Habitat::Ice => {
                    self.manual = true;
                    self.x = (self.x + if button == Left { -7 } else { 7 }).clamp(12, self.reach);
                }
                A if self.stage == Stage::Drift && self.jig == 0 => {
                    self.jig = 32;
                    if self.last_target.is_some() {
                        self.interest = (self.interest + 15).min(99);
                    }
                }
                _ => {}
            },
            Stage::Nibble if button == A => {
                if self.early {
                    return self.lose("TOO SOON");
                }
                self.early = true;
                return Event::Nibble;
            }
            Stage::Strike if button == A => {
                self.best_hook = !self.early && self.age <= 39;
                self.perfect = self.best_hook && (9..=26).contains(&self.age);
                let fish = &self.school[self.target];
                self.distance = 48 + fish.power * 10 + fish.size / 6 + (self.x + self.y) / 6;
                self.initial_distance = self.distance;
                self.cooldown = 16;
                self.stamina = if self.perfect { 82 } else { 100 };
                self.change(Stage::Fight);
                return Event::Hook;
            }
            Stage::Fight => match button {
                A if self.cooldown == 0 => return self.reel(),
                B if self.cooldown <= 12 => {
                    self.tension -= 19;
                    self.distance = (self.distance + 2).min(self.initial_distance + 14);
                    self.cooldown = 16;
                    if self.tension <= 0 {
                        return self.lose("TOO MUCH SLACK");
                    }
                }
                Up => self.drag = (self.drag + 1).min(2),
                Down => self.drag = (self.drag - 1).max(0),
                Left | Right => {
                    if (button == Right) == self.pull_left() {
                        self.counter = 36;
                    } else {
                        self.counter = 0;
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Event::Quiet
    }

    fn land(&mut self) -> Event {
        self.change(Stage::Landed);
        Event::Land
    }

    fn lose(&mut self, reason: &'static str) -> Event {
        self.change(Stage::Lost(reason));
        Event::Spook(reason)
    }

    fn nearest(&self) -> (i32, usize) {
        // Once committed, the visible follower keeps the bite. A passing
        // neighbor cannot steal its identity on the last approach frame.
        if self.stage == Stage::Drift
            && self.interest >= 40
            && let Some(i) = self.last_target
            && self.skims(i) == self.on_surface()
        {
            let (_, x, y, _) = self.swimmer(i);
            let d = (self.x - x).pow(2) + (self.y - y).pow(2);
            if d <= 23 * 23 {
                return (d, i);
            }
        }
        (0..3)
            .filter(|&i| self.skims(i) == self.on_surface())
            .map(|i| {
                let (_, x, y, _) = self.swimmer(i);
                let dx = self.x - x;
                let dy = self.y - y;
                (dx * dx + dy * dy, i)
            })
            .min()
            // An all-surface school will never take a sinking lure.
            .unwrap_or((160 * 160, 0))
    }

    fn drift(&mut self) -> Event {
        let slip = if self.water == Habitat::River { 9 } else { 22 };
        if self.tackle != Tackle::Jig && self.water != Habitat::Ice && self.age % slip == 0 {
            let current = if self.water == Habitat::River {
                1
            } else {
                self.wind.signum()
            };
            self.x = (self.x + current).clamp(12, self.reach);
        }
        let (d, target) = self.nearest();
        self.jig = (self.jig - 1).max(0);
        let favorite = self.school[target].favorite == self.tackle;
        let reach = match self.tackle {
            Tackle::Berry => 37,
            Tackle::Jig if self.y >= 75 => 30,
            _ => 23,
        } + if favorite { 6 } else { 0 }
            + if self.jig > 15 { 5 } else { 0 };
        if d <= reach * reach {
            if self.last_target != Some(target) {
                self.interest /= 4;
            }
            self.last_target = Some(target);
            self.matched = favorite;
            let dark = matches!(self.water, Habitat::Cavern | Habitat::Ice) || self.y >= 78;
            let glow = if dark && self.tackle == Tackle::Glow {
                3
            } else {
                0
            };
            if self.age % 2 == 0 {
                self.interest += self.rate + glow + if favorite { 2 } else { 0 };
            }
            if self.interest >= 100 {
                self.interest = 100;
                self.target = target;
                self.change(Stage::Nibble);
                return Event::Nibble;
            }
        } else {
            self.last_target = None;
            self.matched = false;
            self.interest = (self.interest - 2).max(0);
        }
        if self.age >= 1200 {
            return self.lose("NO BITE THIS CAST");
        }
        Event::Quiet
    }

    pub(super) fn tick(&mut self, frames: usize) -> Event {
        if self.paused {
            return Event::Quiet;
        }
        for _ in 0..frames {
            self.total = (self.total + 1) % 1_000_000;
            self.age = (self.age + 1) % 1_000_000;
            match self.stage {
                Stage::Aim if !self.manual => self.x = 13 + wave(self.age, 122, self.reach - 13),
                Stage::Flight if self.age >= 38 => {
                    self.accuracy = (23 - self.nearest().0.isqrt()).max(0);
                    self.change(Stage::Drift);
                    return Event::Splash;
                }
                Stage::Drift => {
                    let event = self.drift();
                    if event != Event::Quiet {
                        return event;
                    }
                }
                Stage::Nibble if self.age >= self.delay => {
                    self.change(Stage::Strike);
                    return Event::Strike;
                }
                Stage::Strike if self.age >= self.window => return self.lose("MISSED THE BITE"),
                Stage::Fight => {
                    let event = self.fight();
                    if event != Event::Quiet {
                        return event;
                    }
                }
                _ => {}
            }
        }
        Event::Quiet
    }
}
