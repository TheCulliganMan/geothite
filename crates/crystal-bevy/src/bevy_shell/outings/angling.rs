//! North Star's rod outing. Casting from the Pack remains the classic shortcut.
//! All hooks come from a carried rod and its active regional fishing table.
mod derby;
mod display;
mod line;
#[cfg(test)]
mod tests;
mod water;

#[cfg(test)]
pub(in crate::bevy_shell) use tests::{field_guide, previews};

use anyhow::Result;
use crystal_assets::music_revisions::games;
use crystal_core::input::GameButton;

use super::super::{BevyRuntimeShell, angler_capture_blocker, land_visible_angler_catch};
use super::{Action, Canvas, Page, Visit, cycle, notice};
use derby::ResultCard;
use line::{Event, Line, Pace, Stage, Tackle};
use water::Rod;

/// Resolve the bank once on entry, without spending bait, rolling a school
/// or enrolling the trainer in the weekly derby. The rod page rechecks it.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    class: Option<usize>,
    site: Result<water::Habitat, &'static str>,
}

impl Spot {
    pub(super) fn here(shell: &BevyRuntimeShell) -> Self {
        Self::best(shell, &Rod::bag(shell))
    }

    fn best(shell: &BevyRuntimeShell, rods: &[Rod]) -> Self {
        let mut spot = Self {
            class: None,
            site: Err("FIND A ROD FIRST"),
        };
        for rod in rods.iter().rev() {
            spot.class = Some(rod.class);
            spot.site = rod.water(shell).map(|w| w.habitat);
            if spot.site != Err("TRY A DIFFERENT ROD") {
                break;
            }
        }
        spot
    }

    pub(super) fn local(self) -> bool {
        self.site.is_ok()
    }

    pub(super) fn report(self) -> String {
        match (self.class, self.site) {
            (Some(class), Ok(site)) => format!("{}  {}", water::RODS[class], site.name()),
            (_, Err(reason)) => reason.into(),
            (None, _) => "FIND A ROD FIRST".into(),
        }
    }
}

pub(super) fn next_goal(landed: u32) -> String {
    if let Some(next) = Tackle::ALL.into_iter().find(|lure| landed < lure.needed()) {
        format!("{} MORE FOR {}", next.needed() - landed, next.name())
    } else {
        format!("{landed} LANDED  ALL LURES")
    }
}

#[derive(Clone, Copy)]
enum View {
    Tackle,
    Guide(usize),
    Local(usize),
    Derby,
    Log,
    Fishing,
    Release,
}

pub(super) struct Fishing {
    rods: Vec<Rod>,
    rod: usize,
    tackle: usize,
    preferred_depth: Option<i32>,
    record: usize,
    class: usize,
    view: View,
    line: Option<Line>,
    card: ResultCard,
    site: Result<water::Habitat, &'static str>,
    local: Vec<String>,
    pace: Pace,
    seed: u64,
}

impl Fishing {
    pub(super) fn new(shell: &mut BevyRuntimeShell, visit: &mut Visit) -> Self {
        derby::enter(shell.shell.session_mut().state_mut());
        let rods = Rod::bag(shell);
        let spot = Spot::best(shell, &rods);
        let rod = rods
            .iter()
            .position(|r| Some(r.class) == spot.class)
            .unwrap_or(0);
        let class = rods.get(rod).map_or(0, |r| r.class);
        let site = spot.site;
        let state = shell.shell.session().state();
        let seed = getrandom::u64().unwrap_or(state.frame_counter ^ u64::from(state.player_id));
        for id in state.northstar.fishing.longest.keys() {
            if shell
                .runtime
                .data()
                .minnesota_dex_members()
                .any(|name| name == id)
            {
                visit.art.load(&shell.asset_root, id, false);
            }
        }
        Self {
            local: Vec::new(),
            pace: if visit.reduced {
                Pace::Calm
            } else {
                Pace::Steady
            },
            rods,
            rod,
            class,
            view: View::Tackle,
            line: None,
            card: ResultCard::default(),
            tackle: 0,
            preferred_depth: None,
            record: 0,
            site,
            seed,
        }
    }

    pub(super) fn open_log(&mut self) {
        self.view = View::Log;
    }

    pub(super) fn open_derby(&mut self) {
        self.view = View::Derby;
    }

    fn prepare(&mut self, shell: &BevyRuntimeShell, visit: &mut Visit) -> Action {
        let Some(rod) = self.rods.get(self.rod) else {
            return notice("NO ROD IN THE PACK", "VISIT A FISHING GURU");
        };
        let water = match rod.water(shell) {
            Ok(water) => water,
            Err(reason) => return notice(reason, "TRY A FISHING PIER"),
        };
        let tackle = Tackle::ALL[self.tackle];
        let state = shell.shell.session().state();
        if state.northstar.fishing.landed < tackle.needed() {
            return notice(
                "TACKLE LOCKED",
                format!("LAND {} TO UNLOCK", tackle.needed()),
            );
        }
        if tackle == Tackle::Berry
            && !shell
                .runtime
                .data()
                .item("BERRY")
                .is_ok_and(|item| state.bag.has_item(item))
        {
            return notice("NEED ONE BERRY", "TRY THE SPOON");
        }
        water.load(shell, visit);
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut line = Line::new(&water, rod.class, tackle, visit.sky.weather, self.seed);
        line.bind_levels(|level, roll| {
            shell.runtime.data().outing_fishing_level(
                state,
                shell.shell.current_map_name(),
                level,
                roll,
            )
        });
        line.pace = self.pace;
        if let Some(depth) = self.preferred_depth {
            line.aim_at_depth(depth);
        }
        self.line = Some(line);
        self.class = rod.class;
        self.view = View::Fishing;
        Action::Cue("SFX_ENTER_MENU")
    }

    fn resolve(&mut self, shell: &mut BevyRuntimeShell, event: Event) -> Action {
        let state = shell.shell.session_mut().state_mut();
        match event {
            Event::Quiet => Action::Stay,
            Event::Cast => Action::Cue("SFX_JUMP_OVER_LEDGE"),
            Event::Splash => Action::Cue("SFX_BUBBLEBEAM"),
            Event::Nibble => Action::Cue("SFX_READ_TEXT_2"),
            Event::Strike => Action::Cue("SFX_HIT_END_OF_EXP_BAR"),
            Event::Hook | Event::Pull => Action::Cue("SFX_POKEBALLS_PLACED_ON_TABLE"),
            Event::Spook(_) => {
                let fishing = &mut state.northstar.fishing;
                fishing.missed = fishing.missed.saturating_add(1);
                Action::Cue("SFX_QUIT_SLOTS")
            }
            Event::Land => {
                derby::enter(state);
                let line = self.line.as_ref().expect("landed line");
                self.card = derby::register(&mut state.northstar.fishing, line);
                crystal_assets::record_pier_landing(state, &line.catch().group);
                self.record = state
                    .northstar
                    .fishing
                    .longest
                    .keys()
                    .position(|name| name == &line.catch().name)
                    .unwrap_or(0);
                Action::Cue("SFX_GET_COIN_FROM_SLOTS")
            }
        }
    }

    fn scout(&mut self, shell: &BevyRuntimeShell, visit: &mut Visit) -> Action {
        let Some(rod) = self.rods.get(self.rod) else {
            return notice("NO ROD IN THE PACK", "VISIT A FISHING GURU");
        };
        let water = match rod.water(shell) {
            Ok(w) => w,
            Err(reason) => return notice(reason, "TRY A FISHING PIER"),
        };
        water.load(shell, visit);
        self.local.clear();
        for slot in water.pool {
            if !self.local.contains(&slot.name) {
                self.local.push(slot.name);
            }
        }
        self.view = View::Local(0);
        Action::Stay
    }

    fn step(&mut self, shell: &mut BevyRuntimeShell, ticks: usize, text: bool) -> Action {
        let Some(line) = &mut self.line else {
            return Action::Stay;
        };
        let event = if text {
            line.tick(ticks)
        } else {
            line.realtime(ticks)
        };
        if line.shadow && line.total >= 68 {
            shell
                .shell
                .session_mut()
                .state_mut()
                .northstar
                .fishing
                .saw_current = true;
        }
        self.resolve(shell, event)
    }

    fn handle_rod(
        &mut self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Select, Start};

        let line = self.line.as_mut().expect("rod control requires an outing");
        match line.stage {
            Stage::Aim if button == Select && !line.paused => return Ok(self.scout(shell, visit)),
            Stage::Landed if button == A => {
                let rod = &self.rods[self.rod];
                let slot = line.catch();
                if let Some((why, details)) = angler_capture_blocker(shell) {
                    return Ok(notice(why, details));
                }
                if let Err(error) = land_visible_angler_catch(
                    shell,
                    &rod.item,
                    slot.roll,
                    &slot.name,
                    slot.level,
                    &slot.group,
                    slot.time,
                ) {
                    super::super::record_visible_runtime_error(shell, &error);
                    return Ok(notice("CANNOT START ENCOUNTER", "CATCH HELD  A TO RETRY"));
                }
                return Ok(Action::Field);
            }
            Stage::Landed => {
                if button == B {
                    self.view = View::Release;
                }
                return Ok(Action::Stay);
            }
            Stage::Lost(_) => {
                if matches!(button, A | B) {
                    self.line = None;
                    self.view = View::Tackle;
                    if button == A {
                        return Ok(self.prepare(shell, visit));
                    }
                }
                return Ok(Action::Stay);
            }
            Stage::Aim if button == B => {
                self.line = None;
                self.view = View::Tackle;
                return Ok(Action::Stay);
            }
            Stage::Aim if button == A && !line.paused && line.tackle == Tackle::Berry => {
                let item = shell.runtime.data().item("BERRY")?;
                let state = shell.shell.session_mut().state_mut();
                if !state.bag.remove_item(item, 1).map_err(anyhow::Error::msg)? {
                    self.line = None;
                    self.view = View::Tackle;
                    return Ok(notice("NEED ONE BERRY", "TRY THE SPOON"));
                }
            }
            _ => {}
        }
        let event = line.rod(button);
        self.pace = line.pace;
        if event != Event::Quiet
            && !(visit.text && matches!(event, Event::Pull | Event::Hook | Event::Cast))
        {
            return Ok(self.resolve(shell, event));
        }
        // Select waits exactly one decision. A draw or a browser refresh cannot
        // advance a text player's line, and strike windows stop at their edge.
        if visit.text && button != Start && !line.paused {
            let resulting = self.step(shell, 10, true);
            if matches!(resulting, Action::Stay) && event != Event::Quiet {
                return Ok(self.resolve(shell, event));
            }
            return Ok(resulting);
        }
        Ok(Action::Stay)
    }
}

impl Page for Fishing {
    fn animated(&self, visit: &Visit) -> bool {
        match self.view {
            View::Fishing => self.line.as_ref().is_some_and(|line| !line.paused),
            View::Release => false,
            _ => !visit.reduced,
        }
    }

    fn frame_interval(&self) -> u32 {
        2
    }

    fn music(&self) -> Option<&'static games::Game> {
        // Keep the cast, result card and derby on one continuous loop.
        let water = self
            .line
            .as_ref()
            .map(|line| line.water)
            .or(self.site.as_ref().ok().copied());
        Some(match water {
            Some(water::Habitat::Ice) => &games::ICE_FISHING,
            _ => &games::FISHING,
        })
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};

        match self.view {
            View::Fishing => return self.handle_rod(shell, visit, button),
            View::Release => match button {
                A => {
                    self.line = None;
                    self.view = View::Tackle;
                }
                B | Start => self.view = View::Fishing,
                _ => {}
            },
            View::Tackle => match button {
                B => return Ok(Action::Back),
                A => return Ok(self.prepare(shell, visit)),
                Start => self.view = View::Derby,
                Select => self.view = View::Log,
                Left | Right => {
                    self.preferred_depth = None;
                    self.rod = cycle(self.rod, self.rods.len(), button == Left);
                    if let Some(rod) = self.rods.get(self.rod) {
                        self.class = rod.class;
                        self.site = rod.water(shell).map(|w| w.habitat);
                    }
                }
                Up | Down => {
                    self.preferred_depth = None;
                    self.tackle = cycle(self.tackle, Tackle::ALL.len(), button == Up);
                }
            },
            View::Log => match button {
                B => self.view = View::Tackle,
                A => self.view = View::Guide(0),
                Select => return Ok(self.scout(shell, visit)),
                Start => self.view = View::Derby,
                _ => {
                    let count = shell
                        .shell
                        .session()
                        .state()
                        .northstar
                        .fishing
                        .longest
                        .len();
                    self.record = cycle(self.record, count, matches!(button, Left | Up));
                }
            },
            View::Local(index) => match button {
                B | Select => {
                    self.view = if self.line.is_some() {
                        View::Fishing
                    } else {
                        View::Log
                    }
                }
                A => {
                    let fish = water::behavior(&self.local[index]);
                    let preferred = fish.lure;
                    let state = shell.shell.session().state();
                    if state.northstar.fishing.landed < preferred.needed() {
                        return Ok(notice(
                            "LURE STILL LOCKED",
                            format!("LAND {} TO UNLOCK", preferred.needed()),
                        ));
                    }
                    if preferred == Tackle::Berry
                        && !shell
                            .runtime
                            .data()
                            .item("BERRY")
                            .is_ok_and(|item| state.bag.has_item(item))
                    {
                        return Ok(notice("NO BERRY IN THE PACK", "ANY LURE CAN WORK"));
                    }
                    self.tackle = Tackle::ALL
                        .iter()
                        .position(|lure| *lure == preferred)
                        .unwrap_or(0);
                    self.preferred_depth = Some(fish.depth);
                    if let Some(line) = &mut self.line {
                        // Returning from a scouting page must not reroll the
                        // visible school or lose a carefully aimed cast.
                        line.rig(preferred, fish.depth);
                        self.view = View::Fishing;
                    } else {
                        self.view = View::Tackle;
                    }
                }
                _ => {
                    self.view =
                        View::Local(cycle(index, self.local.len(), matches!(button, Up | Left)))
                }
            },
            View::Guide(page) => match button {
                B | Select => self.view = View::Log,
                _ => {
                    self.view = View::Guide(cycle(
                        page,
                        display::HELP.len(),
                        matches!(button, Up | Left),
                    ))
                }
            },
            View::Derby => match button {
                B | Start => self.view = View::Tackle,
                Select => self.view = View::Log,
                A => {
                    let state = shell.shell.session_mut().state_mut();
                    let (top, bottom) = derby::claim(shell.runtime.data(), state);
                    return Ok(notice(top, bottom));
                }
                _ => self.class = cycle(self.class, 3, matches!(button, Left | Up)),
            },
        }
        Ok(Action::Stay)
    }

    fn tick(
        &mut self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        ticks: usize,
    ) -> Result<Action> {
        if visit.text || !matches!(self.view, View::Fishing) {
            return Ok(Action::Stay);
        }
        Ok(self.step(shell, ticks, false))
    }

    fn held(&mut self, action: bool, left: bool, right: bool) {
        if matches!(self.view, View::Fishing)
            && let Some(line) = &mut self.line
        {
            line.held(action, left, right);
        }
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, visit: &Visit) {
        display::draw(c, shell, visit, self);
    }
}
