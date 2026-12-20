//! The battle printer owns narration, page turns and the flashing continuation
//! mark. Only its paper and the two replacement choices are painted here.
use bevy::prelude::{Assets, Commands, Image};
use crystal_runtime::{RuntimeBattleKind, RuntimeBattleSnapshot};

use super::super::northstar_window;
use super::{BattlePanels, CORAL, EDGE, GOLD, LAKE, NIGHT, PAPER, Panel, SKY, SLATE, SUN};

pub(in crate::bevy_shell) fn spawn_narration(
    commands: &mut Commands,
    battle: &RuntimeBattleSnapshot,
    panels: &mut BattlePanels,
    images: &mut Assets<Image>,
) {
    let caption = match &battle.kind {
        RuntimeBattleKind::Trainer { trainer_name, .. } => format!("VS {trainer_name}"),
        _ => format!("WILD {}", battle.enemy_pokemon.nickname),
    };
    // Keep the paper resident while the Shift choices or party replace it.
    commands.spawn((
        narration(&caption).sprite(images, &mut panels.narration, 0., 96., 3.5),
        super::BattleCommandMarker,
    ));
}

fn captioned_paper(title: &str, right: usize) -> Panel {
    let mut panel = northstar_window::paper(right, 13);
    super::ball(&mut panel, 6, 4, CORAL);
    let label = title.to_uppercase().chars().take(16).collect::<String>();
    panel.label(16, 4, &label, PAPER);
    panel
}

fn narration(caption: &str) -> Panel {
    let mut panel = captioned_paper(caption, 156);
    // A North Star over silhouetted firs echoes the command menu shoreline.
    for (x, h) in [(117, 4), (122, 7), (127, 5), (143, 5), (148, 9), (153, 6)] {
        for dy in 0..h {
            let half = dy / 3;
            panel.rect(x - half, 13 - h + dy, 2 * half + 1, 1, SLATE);
        }
    }
    for (x, y) in [(116, 5), (128, 6), (142, 4), (154, 5)] {
        panel.rect(x, y, 1, 1, SKY);
    }
    northstar_window::star(&mut panel, 135, 7, GOLD);
    panel
}

pub(in crate::bevy_shell) fn spawn_prompt(
    commands: &mut Commands,
    entries: &[String],
    incoming: Option<&str>,
    panels: &mut BattlePanels,
    images: &mut Assets<Image>,
) {
    super::bottom(commands, prompt(entries, incoming), panels, images);
}

fn prompt(entries: &[String], incoming: Option<&str>) -> Panel {
    // The Shift message has already announced this opponent. Keep its name
    // visible while the player considers switching their active partner.
    let mut panel = match incoming {
        Some(name) => captioned_paper(&format!("NEXT {name}"), 117),
        None => captioned_paper("YOUR PARTY", 117),
    };
    let (lines, choices) = entries.split_at(entries.len().saturating_sub(2));
    let top = if lines.len() == 1 { 25 } else { 19 };
    for (i, line) in lines.iter().enumerate() {
        let text = line.replace("<PKMN>", "POKÉMON").to_uppercase();
        panel.label(7, top + i * 12, &text, NIGHT);
    }
    for (i, choice) in choices.iter().enumerate() {
        let y = 4 + i * 21;
        let selected = choice.starts_with('>');
        let (face, rim, ink) = if selected {
            (GOLD, SUN, NIGHT)
        } else {
            (LAKE, SLATE, PAPER)
        };
        panel.rect(121, y, 33, 19, face);
        panel.rect(119, y + 2, 37, 15, face);
        panel.rect(120, y + 1, 35, 17, face);
        panel.rect(121, y, 33, 1, rim);
        panel.rect(121, y + 18, 33, 1, EDGE);
        if selected {
            panel.label(123, y + 6, ">", ink);
        }
        panel.label(131, y + 6, choice.trim_start_matches(['>', ' ']), ink);
    }
    panel
}

#[cfg(test)]
mod tests {
    use super::{GOLD, LAKE, NIGHT, PAPER, Panel, narration, prompt};

    fn pixel(panel: &Panel, x: usize, y: usize) -> &[u8] {
        let i = (y * panel.width + x) * 4;
        &panel.pixels[i..i + 3]
    }

    #[test]
    fn caption_and_scenery_clear_both_printer_lines() {
        let panel = narration("WILD LONGERNAME");
        for top in [16, 32] {
            for y in top..top + 8 {
                for x in 8..152 {
                    assert_eq!(pixel(&panel, x, y), PAPER);
                }
            }
        }
    }

    #[test]
    fn replacement_choices_follow_the_cursor_and_expand_the_species_token() {
        let faint = prompt(
            &["Use next <PKMN>?".into(), ">YES".into(), " NO".into()],
            None,
        );
        let shift = prompt(
            &[
                "Will ABCDEFGHIJKLM".into(),
                "change <PKMN>?".into(),
                " YES".into(),
                ">NO".into(),
            ],
            Some("LONGERNAME"),
        );
        for (panel, first, second) in [(&faint, GOLD, LAKE), (&shift, LAKE, GOLD)] {
            assert_eq!(pixel(panel, 122, 6), first);
            assert_eq!(pixel(panel, 122, 27), second);
        }
        // The accent at the top of É distinguishes POKÉMON from the raw token.
        assert_eq!(pixel(&faint, 7 + 12 * 6 + 3, 25), NIGHT);
        assert_eq!(pixel(&shift, 7 + 10 * 6 + 3, 31), NIGHT);
    }
}
