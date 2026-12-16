//! All controls and forces use the same 60 Hz step. A text decision advances
//! ten of these steps, including each deliberate Select wait.
use crystal_core::input::GameButton;
use crystal_core::northstar::weather::Weather;

use super::super::canvas::wave;
use super::water::{Habitat, Slot, Water};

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
    school: [Swimmer; 3],
    cooldown: i32,
    rate: i32,
    delay: i32,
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
        let school = std::array::from_fn(|i| Swimmer {
            slot: water.choose(&mut rng, tackle == Tackle::Prism && i != 0),
            phase: rng.i32(0..240),
            center: 37 + i as i32 * (reach - 56) / 2,
            depth: 49 + i as i32 * 22,
            pace: rng.i32(62..92),
            size: rng.i32(78..=122) + i as i32 * 3,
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
            y: if tackle == Tackle::Jig { 91 } else { 69 },
            reach,
            wind,
            target: 0,
            interest: 0,
            window: if tackle == Tackle::Spoon { 67 } else { 49 },
            tension: 38,
            distance: 100,
            clean: true,
            best_hook: false,
            accuracy: 0,
            shadow: water.current,
            counter: 0,
            stamina: 100,
            school,
            cooldown: 0,
            rate: 2 + i32::from(water.bite) / 90 + i32::from(weather.wet()),
            delay: rng.i32(40..=87),
        }
    }

    pub(super) fn catch(&self) -> &Slot {
        &self.school[self.target].slot
    }

    pub(super) fn length(&self) -> u16 {
        (u32::from(self.catch().base) * self.school[self.target].size as u32 / 100) as u16
    }

    pub(super) fn score(&self) -> u16 {
        // Ratios keep every species competitive across all three rods.
        let size = self.school[self.target].size;
        (size
            + self.accuracy
            + if self.best_hook { 18 } else { 0 }
            + if self.clean { 18 } else { 0 }) as u16
    }

    pub(super) fn swimmer(&self, i: usize) -> (&str, i32, i32, bool) {
        let fish = &self.school[i];
        let t = self.total + fish.phase;
        let range = 19 + i as i32;
        let x = fish.center - range + wave(t, fish.pace, range * 2);
        let y = fish.depth - 4 + wave(t + 17, 44, 8);
        (&fish.slot.name, x, y, (t / fish.pace) % 2 == 0)
    }

    pub(super) fn landing_x(&self) -> i32 {
        (self.x + self.wind).clamp(12, self.reach)
    }

    pub(super) fn pull_left(&self) -> bool {
        (self.age / 52 + self.target as i32 + self.delay) % 2 == 0
    }

    pub(super) fn surging(&self) -> bool {
        self.stamina > 0 && (self.age + self.delay) % 95 < 34
    }

    fn change(&mut self, stage: Stage) {
        self.stage = stage;
        self.age = 0;
    }

    pub(super) fn rod(&mut self, button: GameButton) -> Event {
        use GameButton::{A, B, Down, Left, Right, Start, Up};
        if self.paused {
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
                Up => self.y = (self.y - 9).max(42),
                Down => self.y = (self.y + 9).min(98),
                Left | Right if self.stage == Stage::Drift && self.water != Habitat::Ice => {
                    self.x = (self.x + if button == Left { -8 } else { 8 }).clamp(12, self.reach);
                }
                A if self.stage == Stage::Drift => self.interest = (self.interest + 12).min(99),
                _ => {}
            },
            Stage::Nibble if button == A => return self.lose("TOO SOON"),
            Stage::Strike if button == A => {
                self.best_hook = self.age <= 22;
                self.distance = 85 + self.school[self.target].size / 5 + self.target as i32 * 6;
                self.change(Stage::Fight);
                return Event::Hook;
            }
            Stage::Fight => match button {
                A if self.cooldown == 0 => {
                    self.cooldown = 8;
                    self.tension += if self.surging() { 24 } else { 14 };
                    if self.counter > 0 {
                        self.tension -= 5;
                    }
                    if self.tension >= 100 {
                        return self.lose("LINE SNAPPED");
                    }
                    let gain = if self.surging() { 4 } else { 9 };
                    self.distance -=
                        gain + self.class as i32 + if self.counter > 0 { 5 } else { 0 };
                    self.stamina = (self.stamina - 6).max(0);
                    if self.distance <= 0 {
                        return self.land();
                    }
                    return Event::Pull;
                }
                B if self.cooldown == 0 => {
                    self.tension -= 23;
                    self.distance = (self.distance + 2).min(125);
                    self.cooldown = 6;
                    if self.tension <= 0 {
                        return self.lose("TOO MUCH SLACK");
                    }
                }
                Left | Right => {
                    if (button == Right) == self.pull_left() {
                        self.counter = 24;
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
        (0..3)
            .map(|i| {
                let (_, x, y, _) = self.swimmer(i);
                let dx = self.x - x;
                let dy = self.y - y;
                (dx * dx + dy * dy, i)
            })
            .min()
            .expect("three swimmers")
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
        let reach = if self.tackle == Tackle::Berry { 37 } else { 24 };
        if d <= reach * reach {
            let dim = matches!(self.water, Habitat::Cavern | Habitat::Ice) || self.y >= 78;
            let glow = if dim && self.tackle == Tackle::Glow {
                4
            } else {
                0
            };
            self.interest += self.rate + glow;
            if self.interest >= 100 {
                self.target = target;
                self.change(Stage::Nibble);
                return Event::Nibble;
            }
        } else {
            self.interest = (self.interest - 1).max(0);
        }
        if self.age >= 600 {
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
                Stage::Aim => self.x = 13 + wave(self.age, 80, self.reach - 13),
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
                    self.cooldown = (self.cooldown - 1).max(0);
                    self.counter = (self.counter - 1).max(0);
                    let surge = self.surging() && self.counter == 0;
                    if self.age % 3 == 0 {
                        self.tension += if surge { 1 } else { -1 };
                    }
                    if surge && self.age % 10 == 0 {
                        self.distance = (self.distance + 1).min(125);
                    }
                    if !(14..=86).contains(&self.tension) {
                        self.clean = false;
                    }
                    if self.tension <= 0 {
                        return self.lose("HOOK CAME LOOSE");
                    }
                    if self.tension >= 100 {
                        return self.lose("LINE SNAPPED");
                    }
                    if self.age >= 1_200 {
                        return self.lose("IT GOT AWAY");
                    }
                }
                _ => {}
            }
        }
        Event::Quiet
    }
}
