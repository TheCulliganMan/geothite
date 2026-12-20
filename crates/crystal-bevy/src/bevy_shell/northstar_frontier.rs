//! Ely's postgame circuit. Only the registration desk and destination map
//! live here. Matches use the same live commands, animations and clocks as
//! field trainers; control returns here after the final knockout.
mod art;
mod exhibition;
mod league;
mod screen;
mod session;

use anyhow::{Context, Result};
use crystal_core::input::GameButton;
use crystal_core::state::GameState;

use super::{BevyRuntimeShell, mark_runtime_snapshot_dirty, northstar_field_audio, trim_event_log};
pub(super) use exhibition::{finish, in_match};
use session::Action;
pub(super) use session::Session;

pub(super) fn active(shell: &BevyRuntimeShell) -> bool {
    shell.frontier.is_some() && !in_match(shell) && shell.battle_messages.is_empty()
}

pub(super) fn available(state: &GameState) -> bool {
    (state.hall_of_fame.count > 0 || !state.hall_of_fame.entries.is_empty())
        && state.link_session.link_mode == 0
}

pub(super) enum Entrance {
    Map,
    Medals,
    Exchange,
}

pub(super) fn open(shell: &mut BevyRuntimeShell, entrance: Entrance) {
    if !available(shell.shell.session().state()) {
        return;
    }
    let session = Session::open(shell.shell.session().state(), entrance);
    shell.frontier = Some(session);
    mark_runtime_snapshot_dirty(shell);
}

fn sound(shell: &mut BevyRuntimeShell, cue: &str) -> Result<()> {
    northstar_field_audio::play(shell, cue)?;
    trim_event_log(&mut shell.last_audio_events);
    Ok(())
}

pub(super) fn press(shell: &mut BevyRuntimeShell, button: GameButton) -> Result<()> {
    if !active(shell) {
        return Ok(());
    }
    let ui = shell.frontier.as_mut().context("Frontier closed")?;
    let action = ui.press(
        shell.runtime.data(),
        shell.shell.session_mut().state_mut(),
        button,
    );
    ui.cache(&shell.asset_root);
    mark_runtime_snapshot_dirty(shell);
    match action {
        Action::Close => {
            shell.outings = shell.frontier.take().and_then(|ui| ui.return_to);
            sound(shell, "SFX_QUIT_SLOTS")
        }
        Action::Launch => exhibition::launch(shell),
        Action::Buy => sound(shell, "SFX_GET_COIN_FROM_SLOTS"),
        Action::Confirm => sound(shell, "SFX_POKEBALLS_PLACED_ON_TABLE"),
        Action::Move => sound(shell, "SFX_SWITCH_POCKETS"),
        Action::Blocked => sound(shell, "SFX_STOP_SLOT"),
        Action::None => Ok(()),
    }
}

pub(super) fn render(shell: &BevyRuntimeShell) -> Option<Vec<u8>> {
    if !active(shell) {
        return None;
    }
    let ui = shell.frontier.as_ref()?;
    let record = &shell.shell.session().state().northstar.frontier;
    let frame = if super::northstar_opening::prefers_reduced_motion() {
        0
    } else {
        shell.lcd_animation_frame
    };
    Some(screen::draw(ui, record, frame, true).pixels())
}

pub(super) fn lines(shell: &BevyRuntimeShell) -> Option<(&'static str, String)> {
    if !active(shell) {
        return None;
    }
    let ui = shell.frontier.as_ref()?;
    let record = &shell.shell.session().state().northstar.frontier;
    Some((
        "BATTLE FRONTIER",
        screen::draw(ui, record, 0, false).labels.join("\n"),
    ))
}

#[cfg(test)]
pub(super) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    use crystal_core::northstar::frontier::{FrontierRecords, Venue};
    use session::Page;

    let mut records = FrontierRecords {
        points: 85,
        earned: 320,
        ..Default::default()
    };
    for r in &mut records.results {
        r.starts = 2;
        r.wins = 7;
        r.best = 7;
        r.streak = 7;
        r.medals = 1;
    }
    let mut ui = Session::desk(true, Venue::Lighthouse);
    [
        ("frontier", Page::Map),
        ("frontier-lighthouse", Page::Guide),
        ("frontier-medals", Page::Case),
        ("frontier-shop", Page::Shop),
    ]
    .into_iter()
    .map(|(name, page)| {
        ui.page = page;
        (name, screen::draw(&ui, &records, 53, true).pixels())
    })
    .collect()
}
