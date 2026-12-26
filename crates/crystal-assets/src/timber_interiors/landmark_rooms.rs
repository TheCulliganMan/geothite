//! Player-facing original pixel plan for the department store, lighthouses
//! and trail checkpoints. Exact raw geometry is shared with the runtime
//! installer; a different or older block layout keeps its native art.
use anyhow::{Context, Result, ensure};

use super::{Collection, Interior};

pub(super) fn project(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
) -> Result<Option<Interior>> {
    let Some(plan) = crate::landmark_rooms::plan(map) else {
        return Ok(None);
    };
    if plan.bank != bank
        || usize::from(plan.width) != width
        || plan.blocks.len() != blocks.len()
        || !plan.blocks.iter().zip(blocks).all(|(&a, &b)| a == b)
    {
        return Ok(None);
    }
    ensure!(
        plan.draw.len() == blocks.len() * 4,
        "landmark art geometry {map}"
    );
    let cols = width * 2;
    let cells = plan
        .draw
        .iter()
        .enumerate()
        .map(|(i, finish)| {
            let Some(finish) = finish else {
                return Ok(None);
            };
            let (tile, palette) = finish.split_once('|').context("landmark art pair")?;
            let (x, y) = (i % cols, i / cols);
            let block = blocks[y / 2 * width + x / 2];
            Ok(Some(art.classic_cell(tile, block, palette).with_context(
                || format!("landmark art {map}/{tile}/{palette}"),
            )?))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Some(Interior { sheet: None, cells }))
}
