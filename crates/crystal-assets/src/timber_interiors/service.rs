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
    let Some(p) = crate::service_interiors::plan(map) else {
        return Ok(None);
    };
    if bank != p.bank || width != usize::from(p.width) || blocks.len() != p.blocks.len() {
        return Ok(None);
    }
    let expanded = p.width != p.old_width;
    if expanded && blocks != p.blocks {
        return Ok(None);
    }
    let prior = super::projection::resolve_prior(
        map,
        bank,
        usize::from(p.old_width),
        if expanded { &p.old } else { blocks },
        layout,
    )?;
    let old_width = usize::from(p.old_width) * 2;
    let cols = width * 2;
    let mut cells = vec![None; blocks.len() * 4];
    for (i, draw) in p.draw.iter().enumerate() {
        let (x, y) = (i % cols, i / cols);
        let idx = y / 2 * width + x / 2;
        let b = blocks[idx];
        // Preserve script-driven rail blocks and variants verbatim.
        if let Some(f) = draw
            && b == p.blocks[idx]
        {
            let mut pair = f.as_str();
            if let Some(rest) = pair.strip_prefix('@') {
                let (coord, fallback) = rest.split_once('|').context("service floor reference")?;
                pair = fallback;
                let (sx, sy) = coord.split_once(',').context("service floor position")?;
                let (sx, sy): (usize, usize) = (sx.parse()?, sy.parse()?);
                if let Some(prior) = &prior
                    && let Some(Some(c)) = prior.cells.get(sy * old_width + sx)
                {
                    let mut material = *c;
                    material.block = b;
                    cells[i] = Some(material);
                    continue;
                }
            }
            let (tile, palette) = pair.split_once('|').context("service finish pair")?;
            cells[i] = Some(
                art.classic_cell(tile, b, palette)
                    .with_context(|| format!("service finish {map}/{f}"))?,
            );
        } else if x < old_width
            && let Some(prior) = &prior
        {
            cells[i] = prior.cells[y * old_width + x];
        }
    }
    let mut room = Interior { sheet: None, cells };
    super::stoneworks_craft::apply(art, map, bank, width, blocks, &mut room)?;
    super::marais_field_craft::apply(art, map, bank, width, blocks, &mut room)?;
    Ok(Some(room))
}
