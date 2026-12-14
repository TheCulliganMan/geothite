//! Match floorboards to the installed merchandise, inlays and checkout.

use super::{Cell, Collection, Overhang};

// A movement cell is a 2×2 group of glyphs inside a 4×4 metatile. A split
// can put the same plain floor beside an exit, stair, shelf or enamel corner.
fn quadrant(layout: &[u8], block: u16, x: usize, y: usize) -> Option<[u8; 4]> {
    let start = usize::from(block) * 16 + (y % 2) * 8 + (x % 2) * 2;
    let group = layout.get(start..start + 6)?;
    Some([group[0], group[1], group[4], group[5]])
}

pub(super) fn furnish(
    art: &'static Collection,
    width: usize,
    blocks: &[u16],
    layout: &[u8],
    cells: &mut [Option<Cell>],
    side_counter: bool,
) -> Option<()> {
    let stride = width * 2;
    // The department and general-store sheets use different floor addresses.
    // An unused address can be entirely zeroes, like the outside of a room.
    let floor = quadrant(layout, if side_counter { 0x2b } else { 0x04 }, 0, 0)?;
    if floor == [0; 4] {
        return None;
    }
    let mut rail = 0..0;
    let mut back_aisle = None;
    if side_counter {
        // Duluth's stores have an extra border. Check the entire column.
        let till = blocks.iter().position(|&block| block == 0x22)?;
        let wall = till.checked_sub(width)?;
        if !matches!(blocks[wall], 0x43 | 0x27) || *blocks.get(till + width)? != 0x29 {
            return None;
        }
        back_aisle = Some(till / width * 2);
        let col = till % width * 2;
        let start = till / width * 2 * stride + col;
        // A freestanding planter leaves the clerk's southern passage clear.
        let end = if col >= 2 && cells[start + 2 * stride - 1].is_some() {
            rail = start + stride - 2..start + stride;
            "storeBell"
        } else {
            "storeFern"
        };
        for (index, name, block) in [
            (start - stride, "storeLedger", blocks[wall]),
            (start, "storeTill", 0x22),
            (start + stride, "storeCounter", 0x22),
            (start + stride * 2, end, 0x29),
        ] {
            cells[index] = Some(art.cell(name, block, "generalStore")?);
        }
    }

    // Work upward so only fixtures cast shadows. Alternate the joints in
    // world space to make the boards continue across the metatile seams.
    for index in (0..cells.len()).rev() {
        let (x, y) = (index % stride, index / stride);
        let block = blocks[y / 2 * width + x / 2];
        if cells[index].is_some() || quadrant(layout, block, x, y)? != floor {
            continue;
        }
        let under_shelf = y >= 2
            && y.is_multiple_of(2)
            && (cells[index - 2 * stride].is_some() || back_aisle == Some(y));
        let name = match (under_shelf, (x + y) % 2) {
            (true, 0) => "storeOakShade",
            (true, _) => "storeOakShadeEnd",
            (false, 0) => "storeOak",
            (false, _) => "storeOakEnd",
        };
        let mut cell = art.cell(name, block, "shopFloor")?;
        if rail.contains(&index) {
            cell.overhang = Some(Overhang::Counter(art.tiles.get("storeOakLedge")?));
        }
        cells[index] = Some(cell);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};

    use super::super::resolve;

    #[test]
    fn ely_checkout_wraps_in_front_of_the_clerk_on_both_sheets() -> Result<()> {
        let local = [
            0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x2b, 0x22, 0x2b, 0x48, 0x2b, 0x2b, 0x49, 0x29,
            0x4a, 0x4b, 0x4c, 0x4d, 0x2b, 0x2a, 0x2b, 0x2b, 0x2b, 0x4e,
        ];
        let original = [
            0x14, 0x27, 0x14, 0x13, 0x13, 0x13, 0x2b, 0x22, 0x2b, 0x2b, 0x2b, 0x2b, 0x15, 0x29,
            0x13, 0x13, 0x13, 0x28, 0x2b, 0x2a, 0x2b, 0x2b, 0x2b, 0x23,
        ];
        let mut layout = [0; 0x50 * 16];
        // An unsplit floor block and the floor side of each checkout block.
        for (id, quadrants) in [
            (0x2b, &[0, 2, 8, 10][..]),
            (0x22, &[2, 10]),
            (0x29, &[2, 8, 10]),
        ] {
            for &offset in quadrants {
                let start = id * 16 + offset;
                layout[start..start + 2].copy_from_slice(&[1, 2]);
                layout[start + 4..start + 6].copy_from_slice(&[3, 4]);
            }
        }
        let plan = |sheet, blocks: &[u16]| resolve("MnElyMart", sheet, 6, blocks, &layout);
        for (sheet, mut blocks) in [("mn_shop_elymart", local), ("mart", original)] {
            let room = plan(sheet, &blocks)?.context("Ely sales floor")?;
            let tile = |x: usize, y: usize| room.cells[y * 12 + x].map(|c| c.name);
            assert_eq!(tile(2, 1), Some("storeLedger"));
            assert_eq!(tile(2, 2), Some("storeTill"));
            assert_eq!(tile(2, 3), Some("storeCounter"));
            assert_eq!(tile(2, 4), Some("storeBell"));
            assert_eq!(tile(4, 4), Some("storePack"));
            assert_eq!(tile(4, 6), Some("storeOakShade"));
            assert_eq!(tile(6, 2), (sheet == "mart").then_some("storeOakShade"));
            for (x, y) in [(0, 0), (4, 5), (11, 5), (2, 7), (3, 7)] {
                assert_eq!(tile(x, y), None, "native art at {x},{y}");
            }
            for (i, cell) in room.cells.iter().enumerate() {
                assert_eq!(
                    cell.and_then(|c| c.overhang()).is_some(),
                    matches!(i, 36 | 37)
                );
            }
            blocks[13] = 0x2b;
            assert!(plan(sheet, &blocks)?.is_none(), "missing end of counter");
        }
        Ok(())
    }
}
