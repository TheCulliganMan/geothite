//! Player-facing original pixel plan for the department store, lighthouses
//! and trail checkpoints. Exact raw geometry is shared with the runtime
//! installer; a different or older block layout keeps its native art.
use anyhow::{Context, Result, ensure};

use super::{Collection, Interior};

/// Whether a map has an authored landmark room. The renderer uses this
/// registry for DUNGEON-tagged heritage interiors, so added tower levels
/// cannot be silently omitted by a separate name allowlist.
pub fn has_landmark_plan(map: &str) -> bool {
    crate::landmark_rooms::plan(map).is_some()
}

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

#[cfg(test)]
mod tests {
    use super::has_landmark_plan;
    use crate::{landmark_rooms::plan, timber_interiors::resolve};

    #[test]
    fn all_six_lighthouse_levels_are_registered_and_project_native_art() -> anyhow::Result<()> {
        for name in [
            "MnGrandMaraisLighthouse",
            "MnGrandMaraisLighthouseQuarters",
            "MnGrandMaraisLighthouseLantern",
            "MnR11SplitRockLighthouse",
            "MnR11SplitRockLighthouseQuarters",
            "MnR11SplitRockLighthouseLantern",
        ] {
            assert!(
                has_landmark_plan(name),
                "missing landmark renderer registration {name}"
            );
            let p = plan(name).expect("native tower plan");
            let room = resolve(name, &p.bank, usize::from(p.width), &p.blocks, &[])?
                .expect("projected lighthouse visuals");
            assert_eq!(room.cells.len(), p.blocks.len() * 4);
            assert!(
                room.cells.iter().filter(|cell| cell.is_some()).count() > room.cells.len() / 2,
                "blank stock room {name}"
            );
        }
        assert!(!has_landmark_plan("MnUnrelatedDungeon"));
        Ok(())
    }
}
