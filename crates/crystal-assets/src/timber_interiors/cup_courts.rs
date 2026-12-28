use super::{Collection, Interior};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct CellPlan {
    x: usize,
    y: usize,
    tile: String,
    source: usize,
    block: u16,
    footing: String,
}
#[derive(Deserialize)]
struct Plan {
    map: String,
    bank: String,
    blocks: Vec<u16>,
    layout: Vec<u8>,
    cells: Vec<CellPlan>,
}
fn plans() -> Result<&'static [Plan]> {
    static PLANS: LazyLock<Result<Vec<Plan>>> = LazyLock::new(|| {
        serde_json::from_str(include_str!(
            "../../../../planning/minnesota/revisions/1227-cup-courts/plans.json"
        ))
        .context("authored Champion Cup plans")
    });
    PLANS
        .as_ref()
        .map(Vec::as_slice)
        .map_err(|e| anyhow::anyhow!("{e:#}"))
}

// Actual Cup rooms use separate stable generated banks near their native
// 256-glyph capacity. This classic-only overlay authenticates BOTH the
// complete original metatile table and native map block grid. It never
// regenerates a bank, remaps a metatile, or adds a gameplay tile.
pub(super) fn project(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    layout: &[u8],
    base: &mut Option<Interior>,
) -> Result<()> {
    let Some(p) = plans()?.iter().find(|p| {
        p.map == map && p.bank == bank && width == 14 && p.blocks == blocks && p.layout == layout
    }) else {
        return Ok(());
    };
    let room = base.get_or_insert_with(|| Interior {
        sheet: None,
        cells: vec![None; 560],
    });
    ensure!(room.cells.len() == 560, "native Cup court size");
    for c in &p.cells {
        ensure!(
            c.x < 28
                && c.y < 20
                && c.source < 256
                && matches!(c.footing.as_str(), "FLOOR" | "COUNTER")
                && blocks[c.y / 2 * 14 + c.x / 2] == c.block,
            "Cup source owner"
        );
        let slot = &mut room.cells[c.y * 28 + c.x];
        if let Some(cell) = slot {
            // Preserve other reviewed source art if a later projection owns
            // this cell. Current Cup source has no prior timber projection.
            if cell.block != c.block {
                continue;
            }
            cell.set_classic(art, &c.tile, "cupCourtNative")
                .context("Cup court finish")?;
        } else {
            *slot = Some(
                art.classic_cell(&c.tile, c.block, "cupCourtNative")
                    .context("Cup court exact cell")?,
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn champion_cup_court_finishes_keep_exact_generated_native_bank_and_footing() -> Result<()> {
        let art = super::super::drawings()?;
        assert_eq!(plans()?.len(), 2);
        for (p, kind, want) in plans()?
            .iter()
            .zip([1, 2])
            .zip([114, 118])
            .map(|((a, b), c)| (a, b, c))
        {
            let (blocks, layout, def) = crate::champion_second_act::court_native_preimage(kind)?;
            assert_eq!(blocks, p.blocks);
            assert_eq!(layout, p.layout);
            assert_eq!(p.cells.len(), want);
            let mut actual = None;
            project(art, &p.map, &p.bank, 14, &blocks, &layout, &mut actual)?;
            let r = actual.context("actual source bank")?;
            assert_eq!(r.cells.iter().flatten().count(), want);
            for c in &p.cells {
                let q = c.y % 2 * 2 + c.x % 2;
                assert_eq!(def.collision[&format!("{:02x}", c.block)][q], c.footing);
                assert!(
                    !(matches!(c.y, 0 | 19) && matches!(c.x, 13 | 14)),
                    "actual trigger threshold is untouched"
                );
                let cell = r.cells[c.y * 28 + c.x].unwrap();
                assert!(cell.classic_only());
                assert_eq!(cell.block, c.block);
            }
            let mut changed = layout.clone();
            changed[0] ^= 1;
            let mut rejected = None;
            project(art, &p.map, &p.bank, 14, &blocks, &changed, &mut rejected)?;
            assert!(rejected.is_none());
            let mut changed = blocks.clone();
            changed[0] ^= 1;
            project(art, &p.map, &p.bank, 14, &changed, &layout, &mut rejected)?;
            assert!(rejected.is_none());
        }
        Ok(())
    }
}
