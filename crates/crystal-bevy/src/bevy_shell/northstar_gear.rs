//! Minnesota cards. A save remembers a landmark, map or route key,
//! never an atlas cursor whose meaning could change in a newer edition.
#[path = "northstar_flight.rs"]
pub(super) mod flight;
#[path = "northstar_gear_screen.rs"]
mod screen;

use anyhow::{Context, Result};

pub(super) use screen::art::{map, point, shore};
pub(super) use screen::{controls, stop_name, strip, tabs};

use super::minnesota_atlas_routes::Stop;
use super::northstar_directions::{self, Guide};
use super::{
    BevyRuntimeShell, PokegearPage, RuntimeShellSnapshot, cycle_visible_pokegear_page,
    mark_runtime_presentation_dirty, minnesota_map_active, northstar_radio,
    queue_visible_pokegear_restored_music, set_visible_stopped_music_state, visible_minnesota_cue,
};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum Reminder {
    #[default]
    Trail,
    Gyms,
    Pin,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum Filter {
    #[default]
    All,
    Towns,
    Routes,
}

impl Filter {
    fn matches(self, stop: &Stop) -> bool {
        match self {
            Self::All => true,
            Self::Towns => stop.route.is_none(),
            Self::Routes => stop.route.is_some(),
        }
    }
}

#[derive(Debug, Default, Hash)]
pub(super) struct Gear {
    here: Option<usize>,
    pub(super) directory: Option<super::keepsakes_phone::Line>,
    pin: Option<usize>,
    filter: Filter,
    guide_page: Option<usize>,
    reminder: Reminder,
    station: usize,
    bulletin: usize,
}

impl Gear {
    pub(super) fn close(&mut self) {
        self.here = None;
        self.directory = None;
        self.guide_page = None;
        self.filter = Filter::All;
    }

    pub(super) fn reading_guide(&self) -> bool {
        self.guide_page.is_some()
    }

    fn adjacent_reminder(&self, delta: isize) -> Reminder {
        match (self.reminder, delta < 0) {
            (Reminder::Trail, false) | (Reminder::Pin, true) => Reminder::Gyms,
            (Reminder::Trail, true) | (Reminder::Gyms, false) if self.pin.is_some() => {
                Reminder::Pin
            }
            (Reminder::Trail, true) => Reminder::Gyms,
            _ => Reminder::Trail,
        }
    }

    // Start returns to the player first. From there it recalls the pin.
    fn jump_target(&self, cursor: usize) -> Option<usize> {
        let here = self.here?;
        if here == cursor {
            self.pin.filter(|&id| id != here)
        } else {
            Some(here)
        }
    }
}

const TRAVEL_PIN: &str = "wMnTravelPin";

fn pin_key(stop: &Stop) -> String {
    match stop.route {
        Some(n) => format!("R{n}"),
        None if stop.is_soudan() => crystal_assets::soudan::MINE.into(),
        None if stop.fair.is_some() => "MnStateFairgrounds".into(),
        None => stop.landmark.constant.clone(),
    }
}

pub(super) fn journal_guide(shell: &mut BevyRuntimeShell, target: usize) {
    shell.pokegear_page = PokegearPage::Map;
    shell.keepsakes_line = None;
    reveal(shell, target);
    shell.northstar_gear.guide_page = Some(0);
    mark_runtime_presentation_dirty(shell);
}

pub(super) fn open(shell: &mut BevyRuntimeShell, s: &RuntimeShellSnapshot) {
    let gear = &mut shell.northstar_gear;
    gear.close();
    if minnesota_map_active(s) {
        gear.here = Some(shell.pokegear_cursor);
        gear.pin = shell
            .shell
            .session()
            .state()
            .script_runtime
            .memory
            .get(TRAVEL_PIN)
            .and_then(|id| {
                shell
                    .minnesota_atlas
                    .iter()
                    .find(|stop| pin_key(stop) == *id)
            })
            .map(|stop| stop.cursor);
        gear.reminder = Reminder::Trail;
        if s.progression
            .active_engine_flags
            .contains("ENGINE_MAP_CARD")
            && let Some(pin) = gear
                .pin
                .filter(|&id| shell.minnesota_atlas.iter().any(|s| s.cursor == id))
        {
            shell.pokegear_cursor = pin;
            gear.reminder = Reminder::Pin;
        } else {
            gear.pin = None;
        }
    }
}

pub(super) fn active(shell: &BevyRuntimeShell) -> bool {
    shell.northstar_gear.here.is_some()
        && shell.pokegear_menu_open
        && !shell.pokegear_standalone_map
        && shell.pokegear_map_radio_delay.is_none()
}

pub(super) fn custom_card(shell: &BevyRuntimeShell) -> bool {
    active(shell) && shell.pokegear_page != PokegearPage::Phone
}

fn guide(shell: &BevyRuntimeShell, destination: usize) -> Result<Guide> {
    let mut trip = northstar_directions::guide(
        &shell.minnesota_atlas,
        shell.northstar_gear.here.context("missing atlas origin")?,
        destination,
    )
    .context("unknown Minnesota stop")?;
    if shell.northstar_gear.reading_guide() || shell.pokegear_page == PokegearPage::Clock {
        let state = shell.shell.session().state();
        let home_trip = shell.shell.runtime().data().union_depot_accepts_town_visit(state);
        northstar_directions::add_rail(&mut trip, &shell.minnesota_atlas, home_trip, |flag| {
            state.flags.is_event_flag_set(flag).unwrap_or(false)
        });
    }
    Ok(trip)
}

pub(super) fn render(shell: &BevyRuntimeShell, s: &RuntimeShellSnapshot) -> Result<Vec<u8>> {
    Ok(screen::compose(shell, s, true)?.pixels())
}

pub(super) fn lines(shell: &BevyRuntimeShell, s: &RuntimeShellSnapshot) -> Result<Vec<String>> {
    Ok(screen::compose(shell, s, false)?.labels)
}

pub(super) fn tune(shell: &mut BevyRuntimeShell) -> Result<()> {
    let station = northstar_radio::STATIONS[shell.northstar_gear.station];
    let song = visible_minnesota_cue(shell, station.music).unwrap_or(station.fallback_music);
    shell.active_pokegear_radio = None;
    shell
        .pending_audio
        .retain(|command| command.kind != super::ModpackAudioKind::Music);
    set_visible_stopped_music_state(shell, Some("MUSIC_NONE"));
    queue_visible_pokegear_restored_music(shell, song.to_owned())?;
    mark_runtime_presentation_dirty(shell);
    Ok(())
}

pub(super) fn choose(shell: &mut BevyRuntimeShell) {
    let gear = &mut shell.northstar_gear;
    match shell.pokegear_page {
        PokegearPage::Clock => gear.reminder = gear.adjacent_reminder(1),
        PokegearPage::Map if gear.reading_guide() => {
            let memory = &mut shell.shell.session_mut().state_mut().script_runtime.memory;
            if gear.pin == Some(shell.pokegear_cursor) {
                memory.remove(TRAVEL_PIN);
                gear.pin = None;
                gear.reminder = Reminder::Trail;
            } else {
                let Some(stop) = shell
                    .minnesota_atlas
                    .iter()
                    .find(|stop| stop.cursor == shell.pokegear_cursor)
                else {
                    return;
                };
                memory.insert(TRAVEL_PIN.into(), pin_key(stop));
                gear.pin = Some(shell.pokegear_cursor);
                gear.reminder = Reminder::Pin;
            }
            super::mark_runtime_snapshot_dirty(shell);
        }
        PokegearPage::Map => gear.guide_page = Some(0),
        PokegearPage::Radio => gear.bulletin = (gear.bulletin + 1) % northstar_radio::PAGES,
        PokegearPage::Phone => return,
    }
    mark_runtime_presentation_dirty(shell);
}

pub(super) fn back(shell: &mut BevyRuntimeShell) -> bool {
    if !active(shell) {
        return false;
    }
    match shell.pokegear_page {
        PokegearPage::Map if shell.northstar_gear.guide_page.take().is_some() => {}
        PokegearPage::Phone
            if shell.keepsakes_line.is_none()
                && shell.pokegear_phone_call.is_none()
                && shell.pokegear_phone_menu.is_none()
                && shell.northstar_gear.directory.is_some() =>
        {
            shell.keepsakes_line = shell.northstar_gear.directory.take();
            shell.pokegear_phone_status = None;
            shell.pokegear_phone_delete_question_retained = false;
        }
        _ => return false,
    }
    mark_runtime_presentation_dirty(shell);
    true
}

/// Follow the Clock reminder even if the player has since browsed to another stop.
pub(super) fn open_pinned_guide(shell: &mut BevyRuntimeShell) -> Result<bool> {
    if !active(shell) || shell.northstar_gear.reminder != Reminder::Pin {
        return Ok(false);
    }
    let pin = shell.northstar_gear.pin.context("missing travel pin")?;
    cycle_visible_pokegear_page(shell, 1)?;
    if shell.pokegear_page != PokegearPage::Map {
        return Ok(false);
    }
    reveal(shell, pin);
    choose(shell);
    Ok(true)
}

pub(super) fn jump(shell: &mut BevyRuntimeShell) {
    let gear = &mut shell.northstar_gear;
    if gear.reading_guide() {
        return;
    }
    let Some(target) = gear.jump_target(shell.pokegear_cursor) else {
        return;
    };
    reveal(shell, target);
}

// Both shortcuts retain a compatible list filter when the guide closes.
fn reveal(shell: &mut BevyRuntimeShell, target: usize) {
    let gear = &mut shell.northstar_gear;
    if let Some(stop) = shell.minnesota_atlas.iter().find(|s| s.cursor == target) {
        if !gear.filter.matches(stop) {
            gear.filter = Filter::All;
        }
        shell.pokegear_cursor = target;
        mark_runtime_presentation_dirty(shell);
    }
}

pub(super) fn filter(shell: &mut BevyRuntimeShell) {
    let gear = &mut shell.northstar_gear;
    if gear.reading_guide() {
        return;
    }
    let next = match gear.filter {
        Filter::All => Filter::Towns,
        Filter::Towns => Filter::Routes,
        Filter::Routes => Filter::All,
    };
    let stops = &shell.minnesota_atlas;
    let current = stops
        .iter()
        .position(|stop| stop.cursor == shell.pokegear_cursor)
        .unwrap_or(0);
    if let Some(stop) = stops
        .iter()
        .cycle()
        .skip(current)
        .take(stops.len())
        .find(|s| next.matches(s))
    {
        gear.filter = next;
        shell.pokegear_cursor = stop.cursor;
    } else {
        gear.filter = Filter::All;
    }
    mark_runtime_presentation_dirty(shell);
}

pub(super) fn step(shell: &mut BevyRuntimeShell, delta: isize) -> Result<()> {
    let gear = &shell.northstar_gear;
    match shell.pokegear_page {
        PokegearPage::Clock => shell.northstar_gear.reminder = gear.adjacent_reminder(delta),
        PokegearPage::Radio => {
            let count = northstar_radio::STATIONS.len() as isize;
            shell.northstar_gear.station =
                (gear.station as isize + delta).rem_euclid(count) as usize;
            shell.northstar_gear.bulletin = 0;
            return tune(shell);
        }
        PokegearPage::Map if gear.reading_guide() => {
            let page = gear.guide_page.context("guide page")?;
            let rows = guide(shell, shell.pokegear_cursor)?.rows.len();
            let pages = rows.div_ceil(screen::STEPS).max(1);
            shell.northstar_gear.guide_page =
                Some(page.saturating_add_signed(delta).min(pages - 1));
        }
        PokegearPage::Map => {
            let stops = &shell.minnesota_atlas;
            let index = stops
                .iter()
                .position(|s| s.cursor == shell.pokegear_cursor)
                .context("Minnesota cursor outside atlas")?;
            // Match the source map. Up advances in route order.
            for offset in 1..=stops.len() {
                let next =
                    (index as isize - offset as isize * delta).rem_euclid(stops.len() as isize);
                let stop = &stops[next as usize];
                if gear.filter.matches(stop) {
                    shell.pokegear_cursor = stop.cursor;
                    break;
                }
            }
        }
        PokegearPage::Phone => return Ok(()),
    }
    mark_runtime_presentation_dirty(shell);
    Ok(())
}
