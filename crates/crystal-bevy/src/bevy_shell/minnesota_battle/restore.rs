//! The bag has already selected the item and partner. The only cursor here
//! is the controller's move slot, with B returning to party selection.
use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::models::{Pokemon, max_move_pp};
use crystal_core::systems::battle_items::{BattleItemError, apply_battle_pp_item_effect};
use crystal_runtime::{RuntimeItemCatalogSnapshot, RuntimeShellSnapshot};

use super::super::{battle_move_display_name, carried_item_quantity, source_type_display_name};
use super::{CORAL, EDGE, GOLD, LAKE, MINT, NIGHT, PAPER, Panel, SKY, SLATE, SUN};

const TOP: usize = 25;
const ROW: usize = 22;
const FOOT: usize = TOP + 4 * ROW;

pub(in crate::bevy_shell) fn render(
    snapshot: &RuntimeShellSnapshot,
    data: &GameDataSet,
    mon: &Pokemon,
    item: &RuntimeItemCatalogSnapshot,
    selected: usize,
    backdrop: Option<&[u8]>,
) -> Result<Panel> {
    let mut panel = super::plate(160, 144, MINT);
    // This modal occupies the entire LCD. Close the plate's cut corners so
    // the battle camera cannot show through at the edges.
    for pixel in panel.pixels.as_chunks_mut::<4>().0 {
        if pixel[3] == 0 {
            pixel[..3].copy_from_slice(&EDGE);
            pixel[3] = 255;
        }
    }
    // The normal party renderer supplies the animated icon at (8, 4).
    panel.rect(6, 4, 20, 16, PAPER);
    panel.rect(8, 3, 16, 18, PAPER);
    super::name(&mut panel, mon, 29, 91);
    super::status(&mut panel, mon, 99, 3);
    let level = format!("LV{}", mon.level);
    panel.label(155 - level.len() * 6, 4, &level, SKY);
    let title = item.name.replace('_', " ").to_uppercase();
    panel.label(29, 14, &title.chars().take(15).collect::<String>(), GOLD);
    if let Some(count) = carried_item_quantity(snapshot, &item.item_id) {
        let label = format!("×{count}");
        panel.label(155 - label.chars().count() * 6, 14, &label, PAPER);
    }

    // Early partners may know fewer than four moves. Keep the landscape
    // underneath instead of presenting empty rows as selectable moves.
    let lines = ROW * 4_usize.saturating_sub(mon.moves.len());
    let stride = 160 * 4;
    if let Some(scene) = backdrop.and_then(|rgba| rgba.get(..lines * stride)) {
        panel.pixels[(FOOT - lines) * stride..FOOT * stride].copy_from_slice(scene);
    }
    for (i, learned) in mon.moves.iter().take(4).enumerate() {
        let data = snapshot
            .moves
            .iter()
            .find(|m| m.move_id == learned.name)
            .context("Minnesota PP target is missing move metadata")?;
        row(
            &mut panel,
            i,
            selected == i,
            &battle_move_display_name(snapshot, &learned.name),
            source_type_display_name(&data.move_type)?,
            learned.current_pp,
            max_move_pp(data.pp, learned.pp_ups),
        );
    }
    panel.rect(4, FOOT + 1, 152, 1, MINT);
    preview(&mut panel, data, mon, item, selected)?;
    panel.label(7, 131, "^v MOVE", SKY);
    for (x, key, label, color) in [(62, "A", "USE", MINT), (105, "B", "PARTY", SKY)] {
        panel.rect(x, 130, 9, 9, color);
        panel.label(x + 2, 131, key, NIGHT);
        panel.label(x + 13, 131, label, PAPER);
    }
    Ok(panel)
}

fn preview(
    panel: &mut Panel,
    data: &GameDataSet,
    mon: &Pokemon,
    item: &RuntimeItemCatalogSnapshot,
    selected: usize,
) -> Result<()> {
    let payload = data.items.get(&item.item_id).context("missing PP item")?;
    let mut projected = mon.clone();
    // The same effect handles fixed and full restoration, PP Ups, and moves
    // that cannot accept a PP Up. Only the detached move set is changed.
    match apply_battle_pp_item_effect(&mut projected, payload, &data.moves, Some(selected), false) {
        Ok(_) => {
            let learned = &mon.moves[selected];
            let restored = &projected.moves[selected];
            let base = data.moves.get(&learned.name).context("missing move PP")?.pp;
            let maximum = max_move_pp(base, learned.pp_ups);
            let after = max_move_pp(base, restored.pp_ups);
            let label = if after > maximum {
                format!("MAX PP {maximum}→{after}")
            } else {
                let before = learned.current_pp;
                let end = restored.current_pp;
                let y = TOP + selected * ROW + 12;
                for x in fill(before, maximum)..fill(end, maximum) {
                    let ink = if x.is_multiple_of(2) { PAPER } else { SKY };
                    panel.rect(94 + x, y, 1, 5, ink);
                }
                format!("PP {before}→{end}  +{}", end.saturating_sub(before))
            };
            panel.label(7, 119, &label, MINT);
        }
        Err(BattleItemError::NoTargetChange { .. }) => panel.label(7, 119, "NO EFFECT", CORAL),
        Err(_) => panel.label(7, 119, "CHOOSE A MOVE", PAPER),
    }
    Ok(())
}

fn fill(current: u8, maximum: u8) -> usize {
    (usize::from(current.min(maximum)) * 58).div_ceil(usize::from(maximum.max(1)))
}

fn row(
    panel: &mut Panel,
    index: usize,
    selected: bool,
    name: &str,
    kind: &str,
    current: u8,
    maximum: u8,
) {
    let y = TOP + index * ROW;
    let (face, rim, text) = if selected {
        (GOLD, SUN, NIGHT)
    } else {
        (LAKE, SLATE, PAPER)
    };
    panel.rect(5, y, 150, 20, face);
    panel.rect(3, y + 2, 154, 16, face);
    panel.rect(5, y, 150, 1, rim);
    if selected {
        panel.label(6, y + 2, ">", text);
    }
    let title = name.to_uppercase().chars().take(16).collect::<String>();
    panel.label(14, y + 2, &title, text);
    let values = format!("{current}/{maximum}");
    panel.label(154 - values.len() * 6, y + 2, &values, text);
    panel.rect(13, y + 10, 61, 9, NIGHT);
    let tint = super::emblem(panel, 15, y + 11, kind);
    panel.label(25, y + 11, kind, tint);
    panel.label(78, y + 11, "PP", text);
    let rim = if current == 0 { CORAL } else { EDGE };
    panel.rect(93, y + 11, 60, 7, rim);
    panel.rect(94, y + 12, 58, 5, SLATE);
    panel.rect(94, y + 12, fill(current, maximum), 5, MINT);
    for x in [108, 123, 137] {
        panel.rect(x, y + 12, 1, 2, EDGE);
    }
}

#[cfg(test)]
mod tests {
    use super::{CORAL, FOOT, GOLD, LAKE, MINT, Panel, ROW, SLATE, TOP, row};

    #[test]
    fn four_move_targets_show_the_cursor_and_current_pp_inside_the_list() {
        let mut panel = Panel::new(160, 144);
        for (index, current) in [0, 1, 30, 61].into_iter().enumerate() {
            row(
                &mut panel,
                index,
                index == 2,
                "LONGEST MOVENAME",
                "FIGHTING",
                current,
                61,
            );
        }
        let pixel = |x: usize, y: usize| {
            let i = (y * panel.width + x) * 4;
            &panel.pixels[i..i + 3]
        };
        for i in 0..4 {
            assert_eq!(
                pixel(12, TOP + ROW * i + 4),
                if i == 2 { GOLD } else { LAKE }
            );
        }
        assert_eq!(pixel(93, TOP + 14), CORAL);
        assert_eq!(pixel(94, TOP + 14), SLATE);
        assert_eq!(pixel(94, TOP + ROW + 14), MINT);
        assert_eq!(pixel(95, TOP + ROW + 14), SLATE);
        assert_eq!(pixel(151, TOP + ROW * 3 + 14), MINT);
        assert!(panel.pixels[FOOT * 160 * 4..].iter().all(|&v| v == 0));
    }
}
