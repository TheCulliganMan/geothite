//! Moorhead's original red heart tower and pair of cream barrel roofs.
//! The native 88/89/8a/8b repaint projects to Modern 18/19/1a/1b;
//! preserve the 64-cell parcel and actual paired 17,7 clinic doorway.
use super::*;
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMoorhead"
        && door == [17, 7]
        && (s.width, s.height, s.door, s.roof_rows) == (8, 8, 2, 4)
        && s.style == Clinic
        && !s.double
        && !s.west_sign
}
// Source state before local weather recolor: the host reconstructs these
// canonical phases from the genuine repaint's same collision and parent.
const BLOCKS: [u16; 4] = [0x18, 0x19, 0x1a, 0x1b];
const GLYPHS: [[u16; 16]; 4] = [
    [
        16, 17, 17, 17, 13, 14, 14, 14, 13, 14, 14, 14, 10, 11, 11, 11,
    ],
    [
        17, 17, 17, 18, 14, 14, 14, 15, 14, 14, 14, 15, 11, 11, 11, 12,
    ],
    [26, 7, 7, 7, 26, 7, 7, 7, 26, 7, 55, 56, 1, 2, 57, 58],
    [7, 7, 7, 28, 7, 7, 7, 28, 8, 9, 7, 28, 23, 23, 2, 22],
];
fn native_cell(s: &VisualTileSource, x: usize, y: usize) -> bool {
    if x >= 8 || y >= 8 {
        return false;
    }
    let b = (y / 4) * 2 + x / 4;
    s.tileset_id.as_ref() == "johto_modern"
        && s.metatile_id == BLOCKS[b]
        && usize::from(s.subtile_column) == x % 4
        && usize::from(s.subtile_row) == y % 4
        && s.tile_index == GLYPHS[b][(y % 4) * 4 + x % 4]
}
pub(super) fn preimage(
    owner: &str,
    door: [i32; 2],
    s: Facade,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> bool {
    if owner != "MnMoorhead" || door != [17, 7] {
        return true;
    }
    applies(owner, door, s)
        && (0..8).all(|y| {
            (0..8).all(|x| {
                cells
                    .get((s.top + y) * g.width + s.left + x)
                    .is_some_and(|c| native_cell(&c.source, x, y))
            })
        })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_moorhead_clinic_parcel() {
        let s = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style: Clinic,
        };
        assert!(applies("MnMoorhead", [17, 7], s));
        assert!(!applies("MnMoorhead", [25, 11], s));
        assert!(!applies("MnMankato", [17, 7], s));
        let sources = (0..64)
            .map(|i| {
                let (x, y) = (i % 8, i / 8);
                let b = y / 4 * 2 + x / 4;
                let mut t = super::super::super::tests::source_with_tile(
                    BLOCKS[b],
                    (x % 4) as u8,
                    (y % 4) as u8,
                    GLYPHS[b][y % 4 * 4 + x % 4],
                );
                t.tileset_id = "johto_modern".into();
                t
            })
            .collect();
        let mut frame = super::super::super::tests::frame(8, 8, sources);
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        assert!(preimage(
            "MnMoorhead",
            [17, 7],
            s,
            &frame.tiles.iter().collect::<Vec<_>>(),
            &g
        ));
        frame.tiles[63].source.tile_index ^= 1;
        assert!(!preimage(
            "MnMoorhead",
            [17, 7],
            s,
            &frame.tiles.iter().collect::<Vec<_>>(),
            &g
        ));
        // The common clinic suite checks the seasonal layers and the two roof rolls.
    }
}
