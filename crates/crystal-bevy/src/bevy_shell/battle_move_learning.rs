//! Full-screen level-up choices and their pack-authored result pages.
use anyhow::{Context, Result};
use bevy::prelude::{Assets, Commands, Image};
use crystal_assets::AssetRoot;
use crystal_core::models::{LearnedMove, Pokemon};
use crystal_runtime::{RuntimeMoveCatalogSnapshot, RuntimeShellSnapshot};

use super::battle_panel::{GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use super::{
    BattleCommandMarker, BevyRuntimeShell, RenderedTilesetArt, VisibleTmHmDecision,
    battle_level_up, battle_move_display_name, keepsakes_tactics, northstar_window,
    party_move_cursor_surface_id, pokemon_asset_id_for_dvs, source_type_display_name,
    strict_readonly_cursor_index, visible_move_pp_text, visible_pokemon_is_shiny,
    wrap_boot_text_for_box,
};

const SKY: Ink = [145, 208, 255];
const DEEP: Ink = [10, 20, 42];

#[cfg(all(feature = "standalone", not(feature = "voxel-view"), not(target_arch = "wasm32")))]
mod pointer;
#[cfg(all(feature = "standalone", not(feature = "voxel-view"), not(target_arch = "wasm32")))]
pub(super) use pointer::Pointer;

#[cfg(any(feature = "standalone", feature = "voxel-view", feature = "fullscreen-scaling"))]
pub(super) fn active(shell: &BevyRuntimeShell) -> bool {
    shell.move_learn_result.is_some()
        || (shell.shell.session().state().pending_move_learn.is_some()
            && shell.battle_messages.is_empty()
            && shell.special_boundary.is_none())
}

pub(super) fn spawn(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<()> {
    let learning = shell
        .move_learn_result
        .as_ref()
        .or(snapshot.pending_move_learn.as_ref())
        .context("the move screen needs a recipient")?;
    let mon = &snapshot
        .party
        .slots
        .iter()
        .find(|slot| slot.index == learning.party_index)
        .context("move recipient is missing from the party")?
        .pokemon;
    // The result still belongs to the learner whose portrait is on screen.
    // Its evolution may already be committed behind another recipient's turn.
    let mon = shell
        .battle_evolution_cancellations
        .iter()
        .find(|event| !event.accepted && event.party_index == learning.party_index)
        .and_then(|event| event.report.cancel_snapshot.as_deref())
        .filter(|before| before.species.id == learning.species_id)
        .unwrap_or(mon);
    let incoming = metadata(snapshot, &learning.learned_move)?;
    let name = battle_move_display_name(snapshot, &incoming.move_id);
    let result = shell
        .special_boundary
        .as_ref()
        .filter(|_| shell.move_learn_result.is_some());
    let title = match result {
        Some(page) if page.label == "LearnedMoveText" => "LEARNED!",
        Some(_) => "LEARNING",
        None if shell.move_learn_forget_menu_open => "FORGET WHICH?",
        None => "NEW MOVE",
    };
    let mut panel = Panel::new(160, 144);
    panel.rect(0, 0, 160, 144, NIGHT);
    battle_level_up::sunrise(&mut panel, 0);
    heading(&mut panel, title, mon, &name);
    attributes(&mut panel, incoming);
    if let Some(page) = result {
        // The authored line break keeps multiword move names together.
        let message = page.details.join("\n");
        dialogue(
            &mut panel,
            &message,
            None,
            shell.visible_special_text_pause_frames.is_none(),
        );
    } else if shell.move_learn_forget_menu_open {
        let selected = strict_readonly_cursor_index(
            &shell.party_move_cursor,
            &party_move_cursor_surface_id(learning.party_index),
            mon.moves.len() + 1,
        )
        .context("missing move selection")?;
        move_list(&mut panel, snapshot, &mon.moves, selected)?;
    } else if let Some(decision) = shell.move_learn_decision {
        let selected = strict_readonly_cursor_index(
            &shell.move_learn_decision_cursor,
            "move-learn:decision",
            2,
        )
        .context("missing move decision")?;
        let question = match decision {
            VisibleTmHmDecision::ForgetMove => format!("Forget an old move to learn {name}?"),
            VisibleTmHmDecision::StopLearning => format!("Stop learning {name}?"),
        };
        dialogue(&mut panel, &question, Some(selected), false);
    } else {
        dialogue(
            &mut panel,
            &format!(
                "{} wants to learn {name}, but already knows four moves.",
                mon.nickname
            ),
            None,
            true,
        );
    }
    commands.spawn((
        panel.sprite(images, &mut art.battle_panels.move_learning, 0., 0., 4.0),
        BattleCommandMarker,
    ));
    battle_level_up::spawn_portrait(
        commands,
        &pokemon_asset_id_for_dvs(&learning.species_id, mon.dvs),
        visible_pokemon_is_shiny(mon),
        art,
        root,
        images,
    );
    Ok(())
}

pub(super) fn metadata<'a>(
    snapshot: &'a RuntimeShellSnapshot,
    learned: &LearnedMove,
) -> Result<&'a RuntimeMoveCatalogSnapshot> {
    snapshot
        .moves
        .iter()
        .find(|data| data.move_id == learned.name)
        .with_context(|| format!("missing move data for {}", learned.name))
}

fn heading(panel: &mut Panel, title: &str, mon: &Pokemon, name: &str) {
    let center = 112;
    let left = center - title.len() * 3;
    panel.label(left, 5, title, GOLD);
    for x in [left - 6, 2 * center - left + 5] {
        northstar_window::star(panel, x, 8, GOLD);
    }
    let nickname = mon.nickname.to_uppercase();
    let length = nickname.chars().count();
    if length <= 13 {
        panel.title(center - length * 7 / 2, 19, &nickname, PAPER);
    } else {
        panel.label(
            center - length.min(15) * 3,
            19,
            &nickname.chars().take(15).collect::<String>(),
            PAPER,
        );
    }
    panel.rect(68, 32, 88, 1, LAKE);
    panel.rect(106, 32, 12, 1, MINT);
    let name = name.to_uppercase();
    let length = name.chars().count();
    if length <= 13 {
        panel.title(center - length * 7 / 2, 43, &name, MINT);
    } else {
        let lines = wrap_boot_text_for_box(&name, 15, 2);
        for (i, line) in lines.iter().enumerate() {
            let y = if lines.len() == 1 { 43 } else { 38 + i * 11 };
            panel.label(center - line.chars().count() * 3, y, line, MINT);
        }
    }
}

fn type_symbol(panel: &mut Panel, data: &RuntimeMoveCatalogSnapshot, x: usize, y: usize) -> Ink {
    let name = source_type_display_name(&data.move_type).unwrap_or("???");
    let (color, icon) = keepsakes_tactics::type_icon(name);
    for (line, bits) in icon.into_iter().enumerate() {
        for col in 0..7 {
            if bits & (64 >> col) != 0 {
                panel.rect(x + col, y + line, 1, 1, color);
            }
        }
    }
    color
}

fn attributes(panel: &mut Panel, data: &RuntimeMoveCatalogSnapshot) {
    let y = 65;
    panel.rect(0, y - 4, 160, 1, GOLD);
    panel.rect(0, y - 3, 160, 13, DEEP);
    let color = type_symbol(panel, data, 4, y);
    panel.label(
        14,
        y,
        source_type_display_name(&data.move_type).unwrap_or("???"),
        color,
    );
    panel.label(68, y, "PWR", SKY);
    panel.label(91, y, &power(data), PAPER);
    panel.label(122, y, "PP", SKY);
    panel.label(140, y, &format!("{:>2}", data.pp), PAPER);
}

pub(super) fn power(data: &RuntimeMoveCatalogSnapshot) -> String {
    if data.power <= 1 {
        " --".into()
    } else {
        format!("{:>3}", data.power)
    }
}

fn dialogue(panel: &mut Panel, message: &str, answer: Option<usize>, advance: bool) {
    let mut paper = northstar_window::paper(if answer.is_some() { 116 } else { 156 }, 6);
    let lines = wrap_boot_text_for_box(
        &message.to_uppercase(),
        if answer.is_some() { 17 } else { 23 },
        4,
    );
    let top = 21 - (lines.len().saturating_sub(1) * 9 / 2);
    for (i, line) in lines.iter().enumerate() {
        paper.label(10, top + 9 * i, line, NIGHT);
    }
    if let Some(selected) = answer {
        for (i, label) in ["YES", "NO"].iter().enumerate() {
            let y = 4 + 21 * i;
            let (face, text) = if selected == i {
                (GOLD, NIGHT)
            } else {
                (LAKE, PAPER)
            };
            paper.rect(121, y, 34, 19, face);
            paper.rect(119, y + 2, 38, 15, face);
            if selected == i {
                paper.label(123, y + 6, ">", NIGHT);
            }
            paper.title(132, y + 6, label, text);
        }
    }
    for (source, target) in paper
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .zip(panel.pixels[77 * 160 * 4..].as_chunks_mut::<4>().0)
    {
        if source[3] != 0 {
            *target = *source;
        }
    }
    if advance || answer.is_some() {
        panel.rect(0, 128, 160, 16, DEEP);
        let x = if advance { 48 } else { 19 };
        button(panel, x, "A", if advance { "CONTINUE" } else { "CHOOSE" });
        if answer.is_some() {
            button(panel, 91, "B", "BACK");
        }
    } else {
        for x in [68, 80, 92] {
            northstar_window::star(panel, x, 135, GOLD);
        }
    }
}

fn button(panel: &mut Panel, x: usize, key: &str, action: &str) {
    panel.rect(x, 132, 11, 8, GOLD);
    panel.rect(x + 1, 131, 9, 10, GOLD);
    panel.label(x + 3, 132, key, NIGHT);
    panel.label(x + 15, 132, action, PAPER);
}

/// The party editor and the forget prompt share the same move rows. Only
/// the editor can have a move picked up while the cursor points elsewhere.
pub(super) fn move_rows(
    panel: &mut Panel,
    snapshot: &RuntimeShellSnapshot,
    moves: &[LearnedMove],
    selected: usize,
    origin: Option<usize>,
    top: usize,
) -> Result<()> {
    for (index, learned) in moves.iter().enumerate() {
        let data = metadata(snapshot, learned)?;
        let y = top + 13 * index;
        let (fill, ink) = if selected == index {
            (GOLD, NIGHT)
        } else if origin == Some(index) {
            (MINT, NIGHT)
        } else {
            (LAKE, PAPER)
        };
        panel.rect(3, y, 154, 11, fill);
        panel.rect(2, y + 1, 156, 9, fill);
        if index == selected {
            panel.label(3, y + 2, ">", NIGHT);
        }
        panel.rect(10, y + 1, 9, 9, DEEP);
        type_symbol(panel, data, 11, y + 2);
        let name = battle_move_display_name(snapshot, &learned.name).to_uppercase();
        let pp = visible_move_pp_text(snapshot, learned);
        let pp = if name.chars().count() > 14 {
            pp.trim_start_matches("PP ")
        } else {
            &pp
        };
        panel.label(21, y + 2, &name.chars().take(17).collect::<String>(), ink);
        panel.label(155 - pp.len() * 6, y + 2, pp, ink);
    }
    Ok(())
}

fn move_list(
    panel: &mut Panel,
    snapshot: &RuntimeShellSnapshot,
    moves: &[LearnedMove],
    selected: usize,
) -> Result<()> {
    move_rows(panel, snapshot, moves, selected, None, 77)?;
    if let Some(learned) = moves.get(selected) {
        let data = metadata(snapshot, learned)?;
        panel.label(6, 133, "CANCEL", SKY);
        panel.label(
            57,
            133,
            source_type_display_name(&data.move_type).unwrap_or("???"),
            MINT,
        );
        panel.label(112, 133, &format!("PWR {}", power(data)), PAPER);
    } else {
        panel.rect(2, 129, 156, 13, GOLD);
        panel.label(4, 132, "> CANCEL", NIGHT);
    }
    Ok(())
}
