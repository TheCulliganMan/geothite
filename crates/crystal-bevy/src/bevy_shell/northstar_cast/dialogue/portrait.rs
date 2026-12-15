//! Conversation portraits use the same color revision as the battle intro.
//! Only the small framed copy receives page-specific expression pixels.

use super::Reaction;
use crate::bevy_shell::battle_panel::{CORAL, GOLD, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::northstar_window;

pub(super) const CAST: &[(&str, &str)] = &[
    ("JOSIE", "battle-trainer:mn_trail_photographer"),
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

pub(super) fn card(name: &str, reaction: Reaction, pixels: &[u8]) -> Panel {
    let (trim, sky, water) = match reaction {
        Reaction::Listening => (MINT, [64, 138, 145], [43, 102, 122]),
        Reaction::Question => ([188, 180, 255], [118, 108, 176], [71, 74, 130]),
        Reaction::Emphasis => (GOLD, [226, 137, 106], [121, 76, 104]),
    };
    let mut p = Panel::new(62, 62);
    p.rect(0, 2, 62, 58, NIGHT);
    p.rect(2, 0, 58, 62, NIGHT);
    p.rect(1, 2, 60, 58, trim);
    p.rect(2, 1, 58, 60, trim);
    p.rect(2, 2, 58, 58, LAKE);
    p.rect(3, 3, 56, 56, sky);
    p.rect(3, 40, 56, 19, water);
    for x in 3usize..59 {
        let h = x.abs_diff(31) / 3 + x % 4;
        p.rect(x, 39 - h, 1, h + 1, LAKE);
        if x % 4 == 0 {
            p.rect(x, 42 + x % 6, 3, 1, trim);
        }
    }
    for (x, y) in [(9, 11), (16, 23), (49, 26)] {
        northstar_window::star(&mut p, x, y, PAPER);
    }
    p.rect(12, 56, 38, 2, NIGHT);
    for (i, &[r, g, b, alpha]) in pixels.as_chunks::<4>().0.iter().enumerate() {
        if alpha != 0 {
            p.rect(3 + i % 56, 3 + i / 56, 1, 1, [r, g, b]);
        }
    }
    expression(&mut p, name, reaction, pixels);
    // Stay outside the head silhouette, even on the wide-brimmed hats.
    if reaction != Reaction::Listening {
        p.rect(49, 5, 8, 11, NIGHT);
        p.rect(48, 6, 10, 9, NIGHT);
        p.rect(49, 16, 2, 1, NIGHT);
        let mark = if reaction == Reaction::Question { "?" } else { "!" };
        p.label(50, 7, mark, trim);
    }
    p
}

fn expression(p: &mut Panel, name: &str, reaction: Reaction, pixels: &[u8]) {
    // Match local mouth and cheek colors before touching a face. An external
    // pack can supply a different drawing in the same 56-pixel slot.
    let (left, width, skin) = match name {
        "REED" => (29, 5, [255, 193, 141]),
        "JOSIE" => (27, 4, [255, 193, 141]),
        _ => return,
    };
    let color = |x: usize, y: usize| {
        let start = (56 * y + x) * 4;
        [pixels[start], pixels[start + 1], pixels[start + 2]]
    };
    let line = [19, 14, 43];
    if color(left - 1, 17) != skin || !(left..left + width).all(|x| color(x, 17) == line) {
        return;
    }
    match (name, reaction) {
        ("REED", Reaction::Emphasis) => {
            p.rect(32, 21, 5, 1, line);
            p.rect(33, 21, 3, 1, PAPER);
            p.rect(33, 22, 3, 1, line);
            p.rect(34, 22, 1, 1, CORAL);
        }
        ("REED", Reaction::Question) => {
            p.rect(32, 20, 2, 1, skin);
            p.rect(35, 21, 2, 1, line);
        }
        ("JOSIE", Reaction::Listening | Reaction::Question) => {
            p.rect(29, 20, 5, 3, skin);
            p.rect(30, 21, 3, 1, line);
            if reaction == Reaction::Question {
                p.rect(31, 20, 2, 1, line);
                p.rect(31, 21, 1, 1, CORAL);
            } else {
                p.rect(29, 20, 1, 1, line);
                p.rect(33, 20, 1, 1, line);
            }
        }
        _ => {}
    }
}
