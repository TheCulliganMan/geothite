//! Draw the entire new room while projecting the old room's fixtures and native
//! interaction graphics at their unchanged addresses; replace only authored
//! finishes, including the opened passage itself.
use super::{Collection, Interior};
use anyhow::{Context, Result};

pub(super) fn project(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    layout: &[u8],
) -> Result<Option<Interior>> {
    let Some(p) = crate::quality_interiors::plan(map) else {
        return Ok(None);
    };
    if bank != p.bank || width != usize::from(p.width) || blocks != p.blocks {
        return Ok(None);
    }
    // The old width cannot match this plan, so this recursion terminates at the
    // original furniture projection. Ladders, windows and service tiles survive.
    let prior = super::resolve(map, bank, usize::from(p.old_width), &p.old, layout)?;
    let old_width = usize::from(p.old_width) * 2;
    let old_height = usize::from(p.old_height) * 2;
    let cols = width * 2;
    let mut cells = vec![None; blocks.len() * 4];
    for (i, draw) in p.draw.iter().enumerate() {
        let (x, y) = (i % cols, i / cols);
        let b = blocks[y / 2 * width + x / 2];
        if let Some(f) = draw {
            let finish = if let Some(copy) = f.strip_prefix('@') {
                let (coord, finish) = copy.split_once('|').context("room tile copy")?;
                let (cx, cy) = coord
                    .split_once(',')
                    .context("room tile copy coordinates")?;
                let (cx, cy) = (cx.parse::<usize>()?, cy.parse::<usize>()?);
                if cx < old_width
                    && cy < old_height
                    && let Some(prior) = &prior
                    && let Some(mut cell) = prior.cells[cy * old_width + cx]
                {
                    cell.block = b;
                    cells[i] = Some(cell);
                    continue;
                }
                finish
            } else {
                f
            };
            let (tile, palette) = finish.split_once('|').context("room finish pair")?;
            cells[i] = Some(
                art.classic_cell(tile, b, palette)
                    .with_context(|| format!("room finish {map}/{f}"))?,
            );
        } else if x < old_width
            && y < old_height
            && let Some(prior) = &prior
        {
            cells[i] = prior.cells[y * old_width + x];
        }
    }
    let mut room = Interior { sheet: None, cells };
    super::mankato_campus_craft::apply(art, map, bank, width, blocks, &mut room)?;
    super::union_hall_craft::apply(art, map, bank, width, blocks, &mut room)?;
    Ok(Some(room))
}
