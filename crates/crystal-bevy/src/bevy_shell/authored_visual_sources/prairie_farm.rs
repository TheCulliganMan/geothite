//! Route 2 combines cultivated fields, orchard trees and banks in one drawing.
//! Resolve their geometry once per sheet, including the block left after Cut.

use super::{Drawing, Sheet};
use crate::bevy_shell::route_geology::quadrant;

pub(super) const BANK: &str = "mn_prairie_kanto";

const TREE: [u8; 4] = [0x40, 0x41, 0x50, 0x51];
const SAPLING: [u8; 4] = [0x2d, 0x2e, 0x3d, 0x3e];
const TURF: [u8; 4] = [0x2c; 4];
const STUBBLE: [u8; 4] = [0x80, 0x80, 0x81, 0x80];
const WEST: [u8; 4] = [0x27, 0x2c, 0x27, 0x2c];

pub(super) fn drawing(
    block: u16,
    art: &[u8; 16],
    roles: &[String],
    native: &Sheet<'_>,
) -> Option<Drawing<'static>> {
    // The three south-facing banks have the same lip and tree positions
    // as the standard jump and its half-width end. Only the cap was repainted.
    if matches!(block, 0x82..=0x84) {
        let (base, expected) = if block == 0x84 {
            (0x42, ["HOP_DOWN", "WALL", "WALL", "WALL"])
        } else {
            (0x07, ["HOP_DOWN", "HOP_DOWN", "WALL", "WALL"])
        };
        let glyphs = *native.layout.get(usize::from(base))?;
        let mut painted = glyphs;
        for (i, glyph) in painted.iter_mut().enumerate() {
            if *glyph == 0x2c {
                *glyph = match (block, i) {
                    (0x82, _) => 0x11,
                    (_, 4) => 0x81,
                    _ => 0x80,
                };
            }
        }
        return (roles == expected && art == &painted).then_some(Drawing {
            tileset: "kanto",
            block: base,
            glyphs,
        });
    }

    // NW, NE, SW, SE. The dry wall's other half is tilled earth at grade,
    // so keep the farm's rubble mesh instead of the donor's tall cliff.
    let rubble = [0x27; 4];
    let soil = [0x11; 4];
    let (squares, expected) = match block {
        0x28 => ([rubble, soil, rubble, soil], ["WALL", "FLOOR", "WALL", "FLOOR"]),
        0x9f => ([STUBBLE, STUBBLE, STUBBLE, WEST], ["FLOOR", "FLOOR", "FLOOR", "WALL"]),
        0xa0 => ([STUBBLE, TREE, STUBBLE, STUBBLE], ["FLOOR", "WALL", "FLOOR", "FLOOR"]),
        0xa1 => ([STUBBLE, TREE, STUBBLE, TREE], ["FLOOR", "WALL", "FLOOR", "WALL"]),
        0xa2 => ([STUBBLE, WEST, TURF, STUBBLE], ["FLOOR", "WALL", "HOP_LEFT", "FLOOR"]),
        0xa3 => ([TREE, TREE, STUBBLE, TREE], ["WALL", "WALL", "FLOOR", "WALL"]),
        0xa4 => ([TURF, TREE, STUBBLE, TREE], ["HOP_LEFT", "WALL", "FLOOR", "WALL"]),
        0xa5 => ([STUBBLE, TREE, SAPLING, TREE], ["FLOOR", "WALL", "CUT_TREE", "WALL"]),
        _ => return None,
    };
    if roles != expected || squares.iter().enumerate().any(|(q, &s)| quadrant(art, q) != s) {
        return None;
    }
    Some(Drawing { tileset: BANK, block, glyphs: *art })
}

/// The terrace mesh supplies the west-facing drop from the live jump edge.
/// Its flat top needs plain turf, including the former painted face stripe.
pub(super) fn cell(block: u16, glyph: u8) -> (&'static str, u16, u8) {
    match glyph {
        0x27 | 0x2c => ("kanto", 0x0a, 0x2c),
        0x40 | 0x41 | 0x50 | 0x51 => ("kanto", 0x0f, glyph),
        0x2d | 0x2e | 0x3d | 0x3e => ("kanto", 0x60, glyph),
        0x80 | 0x81 if block == 0xa1 => (BANK, 0x80, glyph),
        _ => (BANK, block, glyph),
    }
}

#[cfg(test)]
mod tests {
    use super::{BANK, Sheet, drawing};

    #[test]
    fn cut_replaces_only_the_sapling_with_stubble() {
        let native = Sheet { layout: &[], pixels: &[], palettes: &[] };
        let mut art = [
            0x80, 0x80, 0x40, 0x41,
            0x81, 0x80, 0x50, 0x51,
            0x2d, 0x2e, 0x40, 0x41,
            0x3d, 0x3e, 0x50, 0x51,
        ];
        let mut roles = ["FLOOR", "WALL", "CUT_TREE", "WALL"].map(str::to_owned);
        let before = drawing(0xa5, &art, &roles, &native).expect("farm sapling");
        assert_eq!(before.cell(0, 2), ("kanto", 0x60, 0x2d));
        roles[2] = "FLOOR".into();
        assert!(drawing(0xa5, &art, &roles, &native).is_none());
        assert!(drawing(0xa1, &art, &roles, &native).is_none());
        art[8..10].copy_from_slice(&[0x80, 0x80]);
        art[12..14].copy_from_slice(&[0x81, 0x80]);
        let after = drawing(0xa1, &art, &roles, &native).expect("harvested corner");
        assert_eq!(after.cell(0, 2), (BANK, 0x80, 0x80));
        for y in 0..4 {
            for x in 2..4 {
                assert_eq!(before.cell(x, y), after.cell(x, y));
                assert_eq!(after.cell(x, y).0, "kanto");
            }
        }
    }
}
