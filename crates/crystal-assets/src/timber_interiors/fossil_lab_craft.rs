//! Rochester's actual fossil-revival lab, not a generic test bench.
//! Exact immutable widened room preimage, only classic art is replaced.
use super::{Collection, Interior};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Plan {
    map: String,
    bank: String,
    width: usize,
    height: usize,
    blocks: Vec<u16>,
    draw: Vec<Option<String>>,
}
static PLANS: LazyLock<Vec<Plan>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/1228-fossil-lab-craft/plans.json"
    ))
    .expect("exact Rochester fossil lab finish")
});

pub(super) fn apply(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    room: &mut Interior,
) -> Result<()> {
    let Some(p) = PLANS
        .iter()
        .find(|p| p.map == map && p.bank == bank && p.width == width && p.blocks == blocks)
    else {
        return Ok(());
    };
    if room.cells.len() != p.width * p.height * 4 {
        return Ok(());
    }
    for (i, drawing) in p.draw.iter().enumerate() {
        let Some(drawing) = drawing else { continue };
        let (tile, palette) = drawing.split_once('|').context("fossil lab finish pair")?;
        if let Some(cell) = &mut room.cells[i] {
            cell.set_classic(art, tile, palette)
                .context("fossil lab finish")?;
        } else {
            let (x, y) = (i % (width * 2), i / (width * 2));
            room.cells[i] = Some(
                art.classic_cell(tile, blocks[y / 2 * width + x / 2], palette)
                    .context("fossil lab underlying source")?,
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_fossil_lab_preimage_and_fixture_roles() {
        assert_eq!(PLANS.len(), 1);
        let p = &PLANS[0];
        let native = crate::quality_interiors::plan(&p.map).unwrap();
        assert_eq!(p.map, "MnRochesterFossilLab");
        assert_eq!(p.bank, native.bank);
        assert_eq!(p.width, usize::from(native.width));
        assert_eq!(p.height, usize::from(native.height));
        assert_eq!(p.blocks, native.blocks);
        assert_eq!((p.width, p.height), (9, 5));
        let mut furniture = 0;
        let mut inlay = 0;
        for (i, drawing) in p.draw.iter().enumerate() {
            let Some(drawing) = drawing else { continue };
            let (x, y) = (i % 18, i / 18);
            // Neither scientist nor assistant nor the entrance warp is owned.
            assert!(!matches!((x, y), (3, 4) | (7, 6) | (4, 9) | (5, 9)));
            let block = p.blocks[y / 2 * 9 + x / 2];
            if drawing.starts_with("fossilCraft_entry_") || drawing.starts_with("fossilCraft_lab_")
            {
                assert!(matches!(block, 1 | 0x46 | 0x47 | 0x4d | 0x50 | 0x51));
                inlay += 1;
            } else {
                assert!(matches!(block, 0 | 4));
                furniture += 1;
            }
        }
        assert_eq!((furniture, inlay), (24, 26));
    }
}
