//! Minnesota field activities share the native pause menu, input dispatch,
//! light, weather and artwork. A page owns input until it explicitly returns.
mod access;
pub(super) mod angling;
mod cabin;
mod camera;
pub(super) mod camp;
mod canvas;
mod city;
mod daybook;
mod forecast;
mod invitations;
mod nursery;
#[cfg(test)]
pub(super) mod previews;
mod scenery;
pub(super) mod show;
mod trailhead;

pub(super) use city::street_shift;
pub(super) use trailhead::reminder;

use anyhow::Result;
use crystal_assets::music_revisions::games;
use crystal_core::input::GameButton;
use crystal_core::northstar::weather::Sky;

use super::{
    BevyRuntimeShell, mark_runtime_presentation_dirty, mark_runtime_snapshot_dirty,
    northstar_field_audio, northstar_frontier, northstar_opening, trim_event_log,
};
use canvas::{Art, Canvas, GOLD, NIGHT, PAPER};
use daybook::Shortcut;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Destination {
    Camp,
    Partners,
    Angling,
    Camera,
    Cabin,
    Nursery,
    City,
    Frontier,
    Forecast,
}

impl Destination {
    fn name(self) -> &'static str {
        match self {
            Self::Camp => "Camp",
            Self::Partners => "Partners",
            Self::Angling => "Fishing",
            Self::Camera => "Camera",
            Self::Cabin => "Cabin",
            Self::Nursery => "Nursery",
            Self::City => "Towns",
            Self::Frontier => "Frontier",
            Self::Forecast => "Forecast",
        }
    }
}

enum Action {
    Stay,
    Cue(&'static str),
    Notice(String, String),
    Go(Destination),
    Frontier(northstar_frontier::Entrance),
    Shortcut(Shortcut),
    Back,
    Field,
}

fn notice(top: impl Into<String>, bottom: impl Into<String>) -> Action {
    Action::Notice(top.into(), bottom.into())
}

fn cycle(i: usize, n: usize, backwards: bool) -> usize {
    if n == 0 {
        0
    } else if backwards {
        (i + n - 1) % n
    } else {
        (i + 1) % n
    }
}

/// The page borrows the authoritative session for every operation. In
/// particular the album, shop and camp never maintain separate wallets.
trait Page: Send + Sync {
    fn animated(&self, visit: &Visit) -> bool {
        !visit.reduced
    }

    fn frame_interval(&self) -> u32 {
        3
    }

    fn music(&self) -> Option<&'static games::Game> {
        None
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        button: GameButton,
    ) -> Result<Action>;
    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, visit: &Visit);
    fn held(&mut self, _action: bool, _left: bool, _right: bool) {}
    fn tick(
        &mut self,
        _shell: &mut BevyRuntimeShell,
        _visit: &mut Visit,
        _ticks: usize,
    ) -> Result<Action> {
        Ok(Action::Stay)
    }
}

struct Visit {
    art: Art,
    sky: Sky,
    map: String,
    clock: u32,
    reduced: bool,
    text: bool,
    partner: usize,
    visitor: Option<String>,
}

impl Visit {
    fn new(shell: &BevyRuntimeShell) -> Self {
        let state = shell.shell.session().state();
        let mut art = Art::default();
        for mon in state.storage.party.pokemon.iter().flatten() {
            art.load_mon(&shell.asset_root, mon);
        }
        let map = shell.shell.current_map_name().to_string();
        let sky = Sky::at(&state.time, &map);
        let partner = state
            .storage
            .party
            .pokemon
            .iter()
            .position(|m| m.as_ref().is_some_and(|m| !m.is_egg))
            .unwrap_or(0);
        let visitor = local_visitor(shell, &map, sky);
        if let Some(species) = &visitor {
            art.load(&shell.asset_root, species, false);
        }
        Self {
            art,
            sky,
            map,
            clock: 0,
            reduced: northstar_opening::prefers_reduced_motion(),
            text: false,
            partner,
            visitor,
        }
    }

    fn time(&self) -> i32 {
        if self.reduced {
            0
        } else {
            (self.clock % 65536) as i32
        }
    }
}

// Only ordinary local encounters are eligible to wander into camp. This
// never reveals a static encounter, registers a sighting, or advances RNG.
fn local_visitor(shell: &BevyRuntimeShell, map: &str, sky: Sky) -> Option<String> {
    let s = shell.shell.snapshot().ok()?;
    let road = super::northstar_radio::local_road(map)?;
    let wild = s
        .encounters
        .wild
        .get(map)
        .filter(|w| w.grass.is_some())
        .or_else(|| s.encounters.wild.get(&format!("MnR{road:02}C00R00")))?;
    let access = super::regional_dex_areas::starter_habitats(&s);
    let slots = access.slots(wild.grass.as_ref()?.slots(s.progression.time.time_of_day));
    let candidates = slots
        .iter()
        .filter(|slot| {
            s.pokemon
                .iter()
                .any(|p| p.species_id == slot.species && p.minnesota_dex_number.is_some())
        })
        .collect::<Vec<_>>();
    let index = crystal_core::northstar::day(&s.progression.time) as usize
        + sky.weather as usize
        + usize::from(sky.hour / 3);
    candidates
        .get(index % candidates.len().max(1))
        .map(|slot| slot.species.clone())
}

pub(super) struct Session {
    visit: Visit,
    chosen: Destination,
    // Only the top page owns input, held controls, music and time. A camera
    // opened from camp can return to the same partner and activity.
    pages: Vec<Box<dyn Page>>,
    fishing: angling::Spot,
    message: Option<(String, String)>,
}

pub(super) fn active(shell: &BevyRuntimeShell) -> bool {
    shell.show.is_some() || shell.outings.is_some() || northstar_frontier::active(shell)
}

pub(super) fn text_turn(shell: &mut BevyRuntimeShell) {
    if let Some(s) = &mut shell.outings {
        s.visit.text = true;
    }
}

pub(super) fn invitations(shell: &mut BevyRuntimeShell) {
    if shell.outings.is_none() {
        return;
    }
    let book = invitations::Book::new(shell);
    if let Some(session) = shell.outings.as_mut() {
        session.pages.push(Box::new(book));
    }
    mark_runtime_snapshot_dirty(shell);
}

pub(super) fn open(shell: &mut BevyRuntimeShell) -> Result<()> {
    let state = shell.shell.session().state();
    if !access::gear(state) || !shell.shell.current_map_name().starts_with("Mn") {
        return Ok(());
    }
    let welcome = !state.script_runtime.memory.contains_key(access::GUIDE);
    shell.shell.session_mut().state_mut().apply_joypad_mask(0)?;
    let mut s = Session {
        visit: Visit::new(shell),
        chosen: Destination::Camp,
        pages: if welcome {
            vec![Box::new(trailhead::Welcome)]
        } else {
            Vec::new()
        },
        fishing: angling::Spot::here(shell),
        message: None,
    };
    if s.chosen.locked(shell, &s.visit, s.fishing).is_some() {
        s.chosen = if Destination::Partners
            .locked(shell, &s.visit, s.fishing)
            .is_none()
        {
            Destination::Partners
        } else {
            Destination::Forecast
        };
    }
    shell.outings = Some(s);
    mark_runtime_snapshot_dirty(shell);
    Ok(())
}

impl Session {
    pub(super) fn music(&self) -> Option<&'static games::Game> {
        self.pages.last()?.music()
    }

    fn show(&self, shell: &BevyRuntimeShell, paint: bool) -> Canvas {
        let mut c = Canvas::new(paint);
        if let Some(page) = self.pages.last() {
            page.draw(&mut c, shell, &self.visit);
        } else {
            trailhead::draw(&mut c, self.chosen, shell, &self.visit, self.fishing);
        }
        if let Some((a, b)) = &self.message {
            // Hidden actions underneath a modal are not available to text players.
            c.0.labels.clear();
            c.frame(1, 101, 158, 29, GOLD, NIGHT);
            c.center(107, a, GOLD);
            c.center(118, b, PAPER);
            c.footer("A OR B   CONTINUE");
        }
        c
    }

    fn enter(&mut self, shell: &mut BevyRuntimeShell, dest: Destination) {
        let page: Box<dyn Page> = match dest {
            Destination::Camp | Destination::Partners => Box::new(camp::Camp::new(
                shell,
                &mut self.visit,
                dest == Destination::Partners,
            )),
            Destination::Camera => Box::new(camera::Camera::new(shell, &mut self.visit)),
            Destination::Angling => Box::new(angling::Fishing::new(shell, &mut self.visit)),
            Destination::Cabin => Box::new(cabin::Cabin::new(shell, &mut self.visit)),
            Destination::Nursery => Box::new(nursery::Nursery::new(shell, &mut self.visit)),
            Destination::City => Box::new(city::Town::new(shell, &mut self.visit)),
            Destination::Forecast => Box::new(forecast::Forecast::default()),
            Destination::Frontier => {
                northstar_frontier::open(shell, northstar_frontier::Entrance::Map);
                return;
            }
        };
        self.pages.push(page);
    }

    fn finish(mut self, shell: &mut BevyRuntimeShell, action: Action, button: bool) -> Result<()> {
        let mut keep = true;
        let target = match &action {
            Action::Go(d) => Some(*d),
            Action::Frontier(_) => Some(Destination::Frontier),
            Action::Shortcut(link) => link.stop(),
            _ => None,
        };
        let action = if let Some(stop) = target
            && let Some(reason) = stop.locked(shell, &self.visit, self.fishing)
        {
            notice(format!("{}  LOCKED", stop.name()), reason)
        } else {
            action
        };
        let cue = match action {
            Action::Field => {
                keep = false;
                None
            }
            Action::Back => {
                keep = self.pages.pop().is_some();
                Some("SFX_READ_TEXT_2")
            }
            Action::Stay => button.then_some("SFX_SWITCH_POCKETS"),
            Action::Cue(id) => Some(id),
            Action::Go(dest) => {
                self.enter(shell, dest);
                Some("SFX_ENTER_MENU")
            }
            Action::Frontier(entrance) => {
                northstar_frontier::open(shell, entrance);
                Some("SFX_ENTER_MENU")
            }
            Action::Shortcut(shortcut) => {
                let page = shortcut.open(shell, &mut self.visit, self.fishing);
                self.pages.push(page);
                Some("SFX_ENTER_MENU")
            }
            Action::Notice(a, b) => {
                self.message = Some((a, b));
                Some("SFX_READ_TEXT")
            }
        };
        if keep && let Some(frontier) = &mut shell.frontier {
            frontier.return_to = Some(self);
        } else if keep {
            shell.outings = Some(self);
        }
        if button || cue.is_some() || !keep {
            mark_runtime_snapshot_dirty(shell);
        }
        if let Some(id) = cue {
            northstar_field_audio::play(shell, id)?;
            trim_event_log(&mut shell.last_audio_events);
        }
        Ok(())
    }
}

pub(super) fn press(shell: &mut BevyRuntimeShell, button: GameButton) -> Result<()> {
    if shell.show.is_some() {
        return show::press(shell, button);
    }
    let Some(mut s) = shell.outings.take() else {
        return northstar_frontier::press(shell, button);
    };
    let action = if s.message.is_some() {
        if matches!(button, GameButton::A | GameButton::B | GameButton::Start) {
            s.message = None;
        }
        Action::Stay
    } else if let Some(page) = s.pages.last_mut() {
        page.input(shell, &mut s.visit, button)?
    } else {
        trailhead::input(&mut s.chosen, button)
    };
    s.finish(shell, action, true)
}

pub(super) fn held(shell: &mut BevyRuntimeShell, action: bool, left: bool, right: bool) {
    if let Some(s) = &mut shell.outings
        && !s.visit.text
        && s.message.is_none()
        && let Some(page) = s.pages.last_mut()
    {
        page.held(action, left, right);
    }
}

pub(super) fn advance(shell: &mut BevyRuntimeShell, ticks: usize) -> Result<()> {
    if let Some(show) = shell.show.as_mut() {
        if show.tick(ticks) {
            mark_runtime_presentation_dirty(shell);
        }
        return Ok(());
    }
    if ticks == 0 {
        return Ok(());
    }
    let Some(mut s) = shell.outings.take() else {
        if northstar_frontier::active(shell) && !northstar_opening::prefers_reduced_motion() {
            mark_runtime_presentation_dirty(shell);
        }
        return Ok(());
    };
    if s.message.is_some() {
        shell.outings = Some(s);
        return Ok(());
    }
    let before = s.visit.clock;
    let dt = ticks.min(15);
    s.visit.clock = s.visit.clock.wrapping_add(dt as u32);
    let action = if let Some(page) = s.pages.last_mut() {
        page.tick(shell, &mut s.visit, dt)?
    } else {
        Action::Stay
    };
    let page = s.pages.last();
    let frames = page.map_or(3, |p| p.frame_interval());
    if before / frames != s.visit.clock / frames
        && page.map_or(!s.visit.reduced, |p| p.animated(&s.visit))
    {
        mark_runtime_presentation_dirty(shell);
    }
    s.finish(shell, action, false)
}

pub(super) fn render(shell: &BevyRuntimeShell) -> Option<Vec<u8>> {
    if let Some(s) = &shell.outings {
        Some(s.show(shell, true).0.pixels())
    } else {
        northstar_frontier::render(shell)
    }
}

pub(super) fn lines(shell: &BevyRuntimeShell) -> Option<(&'static str, String)> {
    if let Some(show) = &shell.show {
        return Some(("best_in_show", show.view(shell.shell.session().state(), false).0.labels.join("\n")));
    }
    if let Some(s) = &shell.outings {
        Some(("outings", s.show(shell, false).0.labels.join("\n")))
    } else {
        northstar_frontier::lines(shell)
    }
}
