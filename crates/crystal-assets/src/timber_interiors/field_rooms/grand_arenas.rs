//! Exact room-specific floorplan finish, including live scripted switch and door
//! states. A different native block always defers to the pack's own art.
use anyhow::{Context, Result, ensure};

use super::super::{Collection, Interior};

pub(super) fn furnish(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    interior: &mut Option<Interior>,
) -> Result<bool> {
    let Some(plan) = crate::grand_arenas::plans()?.iter().find(|plan| {
        plan.id == map
            && plan.bank == bank
            && usize::from(plan.width) == width
            && plan.blocks.len() == blocks.len()
    }) else {
        return Ok(false);
    };
    let cols = width * 2;
    // Only the exact authored grid or a supported gate/signal callback is valid.
    if blocks
        .iter()
        .zip(&plan.blocks)
        .enumerate()
        .any(|(i, (&live, &authored))| {
            let cell = (i / width * 2) * cols + (i % width * 2);
            live != authored
                && !plan
                    .dynamic
                    .get(&cell)
                    .is_some_and(|rows| rows.contains_key(&live))
        })
    {
        return Ok(false);
    }
    let room = interior.get_or_insert_with(|| Interior {
        sheet: None,
        cells: vec![None; blocks.len() * 4],
    });
    ensure!(
        room.cells.len() == plan.cells.len(),
        "grand arena artwork extent {}",
        plan.id
    );
    for (i, cell) in room.cells.iter_mut().enumerate() {
        let (x, y) = (i % cols, i / cols);
        let block = blocks[y / 2 * width + x / 2];
        let tile = plan
            .dynamic
            .get(&i)
            .and_then(|drawings| drawings.get(&block))
            .unwrap_or(&plan.cells[i]);
        if tile == "native" {
            // Preserve the installed scenic/native drawing and all original
            // animation. This is essential to the lakes and greenhouse beds.
            continue;
        }
        let (tile, palette) = tile
            .split_once('|')
            .unwrap_or((tile.as_str(), plan.theme.as_str()));
        if let Some(base) = cell {
            base.set_classic(art, tile, palette)
                .with_context(|| format!("grand arena finish {} {x},{y}", plan.id))?;
        } else {
            *cell = Some(
                art.classic_cell(tile, block, palette)
                    .with_context(|| format!("grand arena tile {} {x},{y}", plan.id))?,
            );
        }
    }
    Ok(true)
}
