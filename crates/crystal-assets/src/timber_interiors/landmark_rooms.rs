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
    fn split_rock_lantern_deck_repaints_only_its_exact_native_footprints() -> anyhow::Result<()> {
        const NAME: &str = "MnR11SplitRockLighthouseLantern";
        const RAW: [u16; 56] = [
            0x3e,0x3e,0x29,0x29,0x29,0x29,0x3e,0x3e,
            0x3e,0x09,0x27,0x27,0x27,0x27,0x3e,0x3e,
            0x3e,0x27,0x27,0x3e,0x3e,0x27,0x27,0x3e,
            0x3e,0x27,0x27,0x3e,0x3e,0x27,0x27,0x3e,
            0x3e,0x27,0x27,0x27,0x27,0x27,0x3e,0x3e,
            0x3e,0x3e,0x27,0x27,0x27,0x27,0x3e,0x3e,
            0x3e,0x3e,0x3e,0x3e,0x3e,0x3e,0x3e,0x3e,
        ];
        let p=plan(NAME).expect("exact old tower geometry");
        assert_eq!((p.width,p.height,p.bank.as_str()),(8,7,"lighthouse"));
        assert_eq!(p.blocks.as_slice(),&RAW);
        let keep=[
            ((2,2),"lmLighthouseSplitf089fed4a981|lmSplitRockKeepersDesign"),
            ((3,2),"lmHistoricMasonry1|lmHistoricStone"),
            ((2,3),"lmLighthouseSplit0371224bd486|lmSplitRockKeepersDesign"),
            ((3,3),"lmLighthouseSplitb76e2a00949f|lmSplitRockKeepersDesign"),
            ((12,8),"lmLighthouseSplite029eb6fd009|lmSplitRockKeepersDesign"),
            ((13,8),"lmLighthouseSplit27ba02440aad|lmSplitRockKeepersDesign"),
            ((12,9),"fieldSuperiorC|fieldLodge"),
            ((13,9),"fieldSuperiorD|fieldLodge"),
        ];
        let mut deck=std::collections::BTreeSet::new();
        for (i,drawing) in p.draw.iter().enumerate() {
            let at=(i%16,i/16);
            let finish=drawing.as_deref().expect("whole lantern deck authored");
            if let Some((_,expected))=keep.iter().find(|(pos,_)|*pos==at) {
                assert_eq!(finish,*expected,"original stairs/telescope at {at:?}");
            } else {
                assert!(finish.starts_with("lmSplitRockDeck") && finish.ends_with("|lmSplitRockLanternDeck"));
                deck.insert(finish);
            }
        }
        assert!(deck.len()>=180,"whole-room art should not collapse to stock repeating tiles");
        for (x,y) in [(2,10),(3,11),(12,2),(13,3),(12,10),(13,11),(7,7)] {
            assert_eq!(RAW[y/2*8+x/2],0x3e,"physical fixture stays inside blocked footprint");
        }
        let projected=resolve(NAME,"lighthouse",8,&RAW,&[])?.expect("actual native projection");
        assert_eq!(projected.cells.len(),224);
        assert!(projected.cells.iter().all(Option::is_some));
        let mut altered=RAW;
        altered[1]=0x27;
        assert!(super::project(crate::timber_interiors::drawings()?,NAME,"lighthouse",8,&altered)?.is_none(),"unreviewed source must not receive the deck");
        Ok(())
    }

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
