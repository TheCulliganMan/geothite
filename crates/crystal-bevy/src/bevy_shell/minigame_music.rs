//! Follow the active game across inputs, replays and results. Nothing about
//! the soundtrack needs to be written into a save or a map script.

use crystal_assets::music_revisions::games;

use super::afterglow::{Booth, Round};
use super::northstar_journal::Section;
use super::{BevyRuntimeShell, VisibleTrainerCardPage, casino};

pub(super) fn current(shell: &BevyRuntimeShell) -> Option<&'static games::Game> {
    let map = shell.shell.current_map_name();
    if !map.starts_with("Mn") {
        return None;
    }
    if shell.ring_toss.is_some() {
        return Some(&games::RING_TOSS);
    }
    if shell.show.is_some() {
        return Some(&games::SHOW_RING);
    }
    if let Some(session) = &shell.outings {
        return session.music();
    }
    if shell.trainer_card_open
        && let VisibleTrainerCardPage::Journal(Section::Midway(game)) = &shell.trainer_card_page
    {
        if matches!(game.round, Round::Menu | Round::Guide { .. }) {
            return None;
        }
        // Photo keeps the winning booth's tune until the player dismisses it.
        return Some(match game.booth {
            Booth::Roast => &games::CORN_ROAST,
            Booth::Herd => &games::HAY_SLIDE,
            Booth::Sky => &games::GIANT_WHEEL,
        });
    }
    if casino::active(shell) {
        return casino::music(shell);
    }
    if let Some(cursor) = &shell.active_script_cursor {
        if cursor.origin_map_name != map {
            return None;
        }
        return scripted(map, &cursor.source_script);
    }

    // A final text page can outlive the command cursor. Use the pack's
    // association so stamp and prize text keep the same tune as the question.
    let state = &shell.shell.session().state().script_runtime;
    let label = state.active_text_label.as_deref()?;
    let room = shell.shell.runtime().data().maps.get(map)?;
    room.script_text_commands
        .iter()
        .filter(|text| text.text_label.as_deref() == Some(label))
        .find_map(|text| scripted(map, &text.source_script))
}

// Vertical menus close the text window between questions. Follow the script
// through retries and outcomes, excluding unrelated speakers in the same room.
fn scripted(map: &str, script: &str) -> Option<&'static games::Game> {
    Some(match map {
        "MnFairBarn" if script.starts_with("MnBrush") => &games::BARN_BRUSH,
        "MnFairDairy" if script.starts_with("MnTray") => &games::DAIRY_TRAY,
        "MnStateFairgrounds"
            if script.starts_with("MnFairMaterial")
                || script.starts_with("MnFairWho")
                || script.starts_with("MnFairQuiz") =>
        {
            &games::FAIR_QUIZ
        }
        "MnFairGrandstand"
            if matches!(
                script.strip_suffix("Menu").unwrap_or(script),
                "MnGrandFirst" | "MnGrandSecond" | "MnGrandEarly" | "MnGrandLate"
                    | "MnGrandBow" | "MnGrandHold" | "MnGrandHum" | "MnGrandSilence"
                    | "MnGrandSolo" | "MnGrandDuet" | "MnGrandSky"
            ) =>
        {
            &games::GRANDSTAND
        }
        "MnStPaulFairQuizPavilion"
            if matches!(script, "MN_SPX_QUIZ_HOST" | "MN_SPX_QUIZWrong" | "MN_SPX_QUIZFull") =>
        {
            &games::PAVILION
        }
        "MnMinneapolisFoundryMuseum" if script.starts_with("MnMill") && script != "MnMillDone" => {
            &games::MILL_MODEL
        }
        "MnStPaulCivicMuseum" if script.starts_with("MnFlood") && script != "MnFloodDone" => {
            &games::FLOOD_CHART
        }
        _ => return None,
    })
}
