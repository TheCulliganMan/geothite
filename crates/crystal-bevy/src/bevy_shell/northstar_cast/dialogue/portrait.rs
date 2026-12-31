//! Conversation portraits use the same color revision as the battle intro.
//! Only the small framed copy receives page-specific expression pixels.

mod faces;
mod ivy;
mod voss;

use crystal_runtime::RuntimeShellSnapshot;

use super::Reaction;
use crate::bevy_shell::battle_panel::{CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{
    minnesota_battle_backdrop, northstar_journal, northstar_window,
    visible_pokegear_player_landmark,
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

#[cfg(feature = "voxel-view")]
pub(super) fn backdrop(
    snapshot: &RuntimeShellSnapshot,
    name: &str,
    reaction: Reaction,
) -> Panel {
    let mut p = card_frame(snapshot, reaction);
    corner_accents(&mut p);
    joined_nameplate(p, name, reaction, false)
}

pub(super) fn card(
    snapshot: &RuntimeShellSnapshot,
    name: &str,
    reaction: Reaction,
    pixels: &[u8],
) -> Panel {
    let mut p = card_frame(snapshot, reaction);
    faces::paint(&mut p, name, reaction, pixels);
    corner_accents(&mut p);
    joined_nameplate(p, name, reaction, false)
}

/// The ordinary trainer card uses the exact original battle silhouette,
/// with a deliberately reviewed head-and-shoulders window for each art stem.
pub(super) fn trainer_card(
    snapshot: &RuntimeShellSnapshot,
    asset: &str,
    name: &str,
    reaction: Reaction,
    speaking: bool,
    pixels: &[u8],
) -> Panel {
    let mut p = card_frame(snapshot, reaction);
    let mut pose = pixels.to_vec();
    if speaking {
        articulate(asset, &mut pose);
    }
    let colors = pose.as_chunks::<4>().0;
    let focus = crystal_assets::trainer_talking::focus(asset);
    if let Some([x0, y0, w, h]) = focus {
        // Integer doubling only: retain the artist's palette, eye highlights,
        // hair/clothing, hat and glasses. Never recolor the battle pixels.
        for y in 0..h {
            for x in 0..w {
                let [r, g, b, a] = colors[(y + y0) * 56 + x + x0];
                if a != 0 {
                    p.rect(3 + x * 2, 3 + y * 2, 2, 2, [r, g, b]);
                }
            }
        }
    } else {
        // New art without a reviewed focal center still gets its native
        // complete 56x56 pose rather than an arbitrary guessed crop.
        for (index, &[r, g, b, a]) in colors.iter().enumerate() {
            if a != 0 {
                p.rect(3 + index % 56, 3 + index / 56, 1, 1, [r, g, b]);
            }
        }
    }
    corner_accents(&mut p);
    joined_nameplate(p, name, reaction, speaking)
}

// Make the plaque part of the same texture as the portrait, sharing its
// lower frame edge. The portrait area stays byte-for-byte untouched above
// row 60. The last two rows after the plaque and before the dialogue panel
// remain transparent field pixels at native resolution.
fn joined_nameplate(portrait: Panel, name: &str, reaction: Reaction, speaking: bool) -> Panel {
    let label: String = name.chars().take(20).collect();
    let text_width = label.chars().count().saturating_mul(6).saturating_sub(1);
    let width = (text_width + 12).max(62);
    let mut card = Panel::new(width, 74);
    for row in 0..62 {
        let src = row * 62 * 4;
        let dest = row * width * 4;
        card.pixels[dest..dest + 62 * 4].copy_from_slice(&portrait.pixels[src..src + 62 * 4]);
    }
    let trim = reaction_trim(reaction);
    let fill = [19, 34, 52];
    card.rect(0, 60, width, 14, NIGHT);
    card.rect(1, 60, width - 2, 13, trim);
    card.rect(2, 61, width - 4, 11, fill);
    // Subtle shared-frame sheen replaces the old three dashed activity marks.
    if speaking {
        card.rect(2, 60, width - 4, 1, trim.map(|c| c.saturating_add(26)));
    }
    card.label((width - text_width) / 2, 64, &label, PAPER);
    card
}

fn articulate(asset: &str, pixels: &mut [u8]) {
    let Some([x0, y0, w, h]) = crystal_assets::trainer_talking::mouth(asset) else {
        return;
    };
    let source = pixels.to_vec();
    let rgba = |x: usize, y: usize| &source[(y * 56 + x) * 4..][..4];
    let dark = |p: &[u8]| p[3] == 255 && p[0] < 80 && p[1] < 80 && p[2] < 100;
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let px = rgba(x, y);
            // Only animate light teeth or red lip detail enclosed by the
            // existing ink. A custom/revised face that fails this signature is
            // never altered. A complexion pixel cannot qualify as a tooth.
            let mouth = px[3] == 255
                && ((px[0] > 205 && px[1] > 205 && px[2] > 180)
                    || (px[0] > 120
                        && px[1] < 100
                        && px[2] < 125
                        && px[0] > px[1].saturating_add(45)));
            if !mouth {
                continue;
            }
            let neighbors = [
                rgba(x - 1, y),
                rgba(x + 1, y),
                rgba(x, y - 1),
                rgba(x, y + 1),
            ];
            if neighbors.iter().filter(|n| dark(n)).count() < 2 {
                continue;
            }
            if let Some(ink) = neighbors.into_iter().find(|n| dark(n)) {
                pixels[(y * 56 + x) * 4..][..4].copy_from_slice(ink);
            }
        }
    }
}

fn reaction_trim(reaction: Reaction) -> Ink {
    match reaction {
        Reaction::Listening => MINT,
        Reaction::Question => [195, 183, 255],
        Reaction::Emphasis => GOLD,
        Reaction::Warm => [255, 162, 137],
        Reaction::Concern => [135, 207, 244],
        Reaction::Resolve => CORAL,
    }
}
fn card_frame(snapshot: &RuntimeShellSnapshot, reaction: Reaction) -> Panel {
    let trim = reaction_trim(reaction);
    let mut p = Panel::new(62, 62);
    p.rect(0, 2, 62, 58, NIGHT);
    p.rect(2, 0, 58, 62, NIGHT);
    p.rect(1, 2, 60, 58, trim);
    p.rect(2, 1, 58, 60, trim);
    p.rect(2, 2, 58, 58, LAKE);
    setting(&mut p, snapshot);
    p
}

fn corner_accents(p: &mut Panel) {
    // Keep the corner accents away from the face and the dialogue printer.
    for x in [2, 57] {
        p.rect(x, 57, 3, 3, NIGHT);
        p.rect(x + 1, 58, 1, 1, GOLD);
    }
}

fn setting(p: &mut Panel, snapshot: &RuntimeShellSnapshot) {
    let map = snapshot.overworld.map_name.as_str();
    if map.ends_with("Gym") {
        // Look back into the same court the player sees in battle.
        let (hall, _) = minnesota_battle_backdrop::render(snapshot, None);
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
        _ => visible_pokegear_player_landmark(snapshot).map_or("", |place| place.constant.as_str()),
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
