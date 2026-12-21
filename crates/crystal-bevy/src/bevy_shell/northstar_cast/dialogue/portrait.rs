//! Conversation portraits use the same color revision as the battle intro.
//! Only the small framed copy receives page-specific expression pixels.

mod faces;
mod ivy;
mod voss;

use crystal_runtime::RuntimeShellSnapshot;

use super::Reaction;
use crate::bevy_shell::battle_panel::{CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{
    minnesota_battle_backdrop, northstar_journal, northstar_window, visible_pokegear_player_landmark,
};

pub(super) const CAST: &[(&str, &str)] = &[
    ("IVY", "battle-trainer:mn_portrait_teacher"),
    ("VOSS", "battle-trainer:mn_portrait_ice_enforcer"),
    ("HALE", "battle-trainer:mn_portrait_executive_m"),
    ("FINN", "battle-trainer:mn_portrait_pokefan_m"),
    ("COURIER", "battle-trainer:mn_portrait_lode"),
    ("FOREMAN", "battle-trainer:mn_portrait_lode"),
    ("ELLIS", "battle-trainer:mn_portrait_fisher"),
    ("GALE", "battle-trainer:mn_portrait_scientist"),
    ("JO", "battle-trainer:mn_portrait_teacher"),
    ("MINA", "battle-trainer:mn_portrait_pokefan_f"),
    ("SERA", "battle-trainer:mn_portrait_pokefan_f"),
    ("NELL", "battle-trainer:mn_portrait_pokefan_f"),
    ("IVER", "battle-trainer:mn_portrait_hiker"),
    ("COUSIN", "battle-trainer:mn_portrait_schoolboy"),
    ("JOSIE", "battle-trainer:mn_trail_photographer"),
    ("OFFICER", "battle-trainer:mn_portrait_officer"),
    ("REED", "battle-trainer:mn_rival_reed"),
    ("VAREL", "battle-trainer:mn_leader_varel"),
    ("TORVEN", "battle-trainer:mn_leader_torven"),
    ("AVRIN", "battle-trainer:mn_leader_avrin"),
    ("BRANNIC", "battle-trainer:mn_leader_brannic"),
    ("SAVEN", "battle-trainer:mn_leader_saven"),
    ("SIVREN", "battle-trainer:mn_leader_sivren"),
    ("ORLIS", "battle-trainer:mn_leader_orlis"),
    ("NOREK", "battle-trainer:mn_leader_norek"),
    ("FERN", "battle-trainer:mn_elite_fern"),
    ("FLINT", "battle-trainer:mn_elite_flint"),
    ("VEIL", "battle-trainer:mn_elite_veil"),
    ("HALDEN", "battle-trainer:mn_elite_halden"),
    ("CASEY", "battle-trainer:mn_portrait_champion"),
];

pub(super) fn card(
    snapshot: &RuntimeShellSnapshot,
    name: &str,
    reaction: Reaction,
    pixels: &[u8],
) -> Panel {
    let trim = match reaction {
        Reaction::Listening => MINT,
        Reaction::Question => [195, 183, 255],
        Reaction::Emphasis => GOLD,
        Reaction::Warm => [255, 162, 137],
        Reaction::Concern => [135, 207, 244],
        Reaction::Resolve => CORAL,
    };
    let mut p = Panel::new(62, 62);
    p.rect(0, 2, 62, 58, NIGHT);
    p.rect(2, 0, 58, 62, NIGHT);
    p.rect(1, 2, 60, 58, trim);
    p.rect(2, 1, 58, 60, trim);
    p.rect(2, 2, 58, 58, LAKE);
    setting(&mut p, snapshot);
    faces::paint(&mut p, name, reaction, pixels);
    // Keep the corner accents away from the face and the dialogue printer.
    for x in [2, 57] {
        p.rect(x, 57, 3, 3, NIGHT);
        p.rect(x + 1, 58, 1, 1, GOLD);
    }
    p
}

fn setting(p: &mut Panel, snapshot: &RuntimeShellSnapshot) {
    let map = snapshot.overworld.map_name.as_str();
    if map.ends_with("Gym") {
        // Look back into the same court the player sees in battle.
        let (hall, _) = minnesota_battle_backdrop::render(snapshot);
        for row in 0..56 {
            let start = (160 * row + 52) * 4;
            let dest = (62 * (row + 3) + 3) * 4;
            p.pixels[dest..dest + 224].copy_from_slice(&hall.pixels[start..start + 224]);
        }
        return;
    }
    let landmark = match map {
        "MnLeagueRoom1" => "PRAIRIE_FARM",
        "MnLeagueRoom2" => "IRON_RANGE",
        "MnLeagueRoom3" => "BORDER_PINES",
        "MnLeagueRoom4" | "MnRyansHouse" => "NORTH_SHORE",
        "MnLeagueChampion" => "WINONA",
        _ => visible_pokegear_player_landmark(snapshot)
            .map_or("", |place| place.constant.as_str()),
    };
    let scene = northstar_journal::panorama(landmark);
    for row in 0_usize..56 {
        let start = (160 * row.saturating_sub(15) + scene.focus.0 - 28) * 4;
        let dest = (62 * (row + 3) + 3) * 4;
        p.pixels[dest..dest + 224].copy_from_slice(&scene.pixels[start..start + 224]);
    }
    if map.starts_with("MnLeague") {
        // Gilt windows with the member's home landscape behind them.
        for x in [3, 54] {
            p.rect(x, 3, 5, 56, NIGHT);
            p.rect(x + 1, 3, 1, 56, GOLD);
            p.rect(x + 3, 3, 1, 56, [164, 87, 60]);
        }
        for i in 0..10 {
            p.rect(3, 3 + i, 15 - i, 1, NIGHT);
            p.rect(44 + i, 3 + i, 15 - i, 1, NIGHT);
            p.rect(17 - i, 3 + i, 1, 1, GOLD);
            p.rect(44 + i, 3 + i, 1, 1, GOLD);
        }
        for x in [8, 53] {
            northstar_window::star(p, x, 7, GOLD);
        }
    } else if map.contains("Intake") || map.contains("Drill") {
        pipes(p);
    } else {
        for (x, y) in [(8, 9), (51, 14)] {
            northstar_window::star(p, x, y, PAPER);
        }
    }
}

fn pipes(p: &mut Panel) {
    let steel: Ink = [101, 143, 155];
    p.rect(3, 3, 56, 56, [44, 73, 90]);
    for x in [5, 19, 48] {
        p.rect(x, 3, 9, 56, NIGHT);
        p.rect(x + 1, 3, 6, 56, steel);
        p.rect(x + 2, 3, 2, 56, [173, 204, 191]);
        for y in [9, 23, 44] {
            p.rect(x - 1, y, 11, 5, NIGHT);
            p.rect(x, y + 1, 9, 2, steel);
            p.rect(x + 2, y + 1, 1, 1, GOLD);
        }
    }
    for x in [4, 52] {
        p.rect(x, 16, 6, 8, NIGHT);
        p.rect(x + 1, 17, 4, 5, CORAL);
        p.rect(x + 2, 17, 1, 3, PAPER);
    }
    for x in 3..59 {
        for y in 0..5 {
            p.rect(x, 34 + y, 1, 1, if (x + y) % 8 < 4 { GOLD } else { NIGHT });
        }
    }
}
