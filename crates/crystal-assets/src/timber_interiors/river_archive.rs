//! Original display dioramas on the Archive's exact static native cells.
use anyhow::{Context, Result};
use super::{Collection, Interior, northern_towns};

const MAP: &str = "MnStPaulRiverArchive";

fn expected(x: usize, y: usize) -> Option<(String, String, u16)> {
    for (prefix, sx, sy, width) in [
        ("SouthRiverFiles", 2, 2, 4),
        ("SouthBridgeFiles", 10, 2, 4),
        ("SouthFloodMap", 4, 6, 6),
        ("SouthBridgeModel", 2, 10, 4),
        ("SouthPortLedger", 10, 10, 4),
    ] {
        if (sx..sx + width).contains(&x) && (sy..sy + 2).contains(&y) {
            let name = format!("{prefix}_{}_{}", x - sx, y - sy);
            return Some((name.clone(), format!("archive_{name}"), 0x0a));
        }
    }
    if (3..13).contains(&x) && matches!(y, 4 | 5 | 8 | 9) {
        let phase = (x + 1) % 2;
        // Source starts at x3 with variant RiverWalk10.
        let name = format!("SouthRiverWalk{}{}", 1 - phase, y % 2);
        let band = if y >= 8 { 1 } else { 0 };
        return Some((name, format!("archive_walk_{band}_{}_{}", x - 3, y % 2), 0));
    }
    None
}

pub(super) fn apply(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    room: &mut Interior,
) -> Result<()> {
    if map != MAP || bank != "house" || width != 8 {
        return Ok(());
    }
    let plan = northern_towns::plan(MAP).context("native river archive")?;
    if plan.blocks()? != blocks || room.cells.len() != 16 * 14 {
        return Ok(());
    }
    let palette = art.palettes.get("northGallery").context("native archive palette")?;
    for (i, cell) in room.cells.iter_mut().enumerate() {
        let Some(cell) = cell else { continue };
        let Some((original, replacement, owner)) = expected(i % 16, i / 16) else { continue };
        // Exact original drawing, bank and full-grid owner. Do not paint over
        // another finish, and do not move any event/fixture or 3D model.
        let old = cell.classic();
        if old.name == original && old.block == owner && std::ptr::eq(old.palette, palette) {
            cell.set_finish(art, &replacement, palette).context("archive exhibit finish")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn river_archive_distinct_exhibits_preserve_native_case_and_walk_ownership() -> Result<()> {
        let art = super::super::drawings()?;
        let plan = northern_towns::plan(MAP).unwrap();
        let blocks = plan.blocks()?;
        let mut room = plan.project(art, "house", 8, &blocks)?.unwrap();
        let old = room.cells.clone();
        apply(art, MAP, "house", 8, &blocks, &mut room)?;
        let (mut cases, mut lane) = (0, 0);
        for (i, (before, after)) in old.iter().zip(&room.cells).enumerate() {
            let before = before.unwrap();
            let after = after.unwrap();
            assert_eq!(before.name, after.name);
            assert_eq!(before.block, after.block);
            assert!(before.glyphs() == after.glyphs());
            if after.has_finish() {
                let (name, target, owner) = expected(i % 16, i / 16).unwrap();
                assert_eq!(before.name, name);
                assert_eq!(before.block, owner);
                assert_eq!(after.classic().name, target);
                if owner == 0 { lane += 1 } else { cases += 1 }
            }
        }
        assert_eq!((cases, lane), (44, 40));
        assert_eq!(plan.signs.iter().map(|s| s.at).collect::<Vec<_>>(), [[3,3],[11,3],[5,7],[3,10],[11,10]]);
        assert_eq!(plan.residents.iter().map(|r| r.at).collect::<Vec<_>>(), [[8,4],[11,8]]);
        let mut wrong = blocks.clone();
        wrong[0] ^= 1;
        let mut untouched = Interior { sheet: None, cells: old };
        apply(art, MAP, "house", 8, &wrong, &mut untouched)?;
        assert!(untouched.cells.iter().flatten().all(|c| !c.has_finish()));
        Ok(())
    }
}
