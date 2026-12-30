//! The closed brick storehouse on the Duluth waterfront. All nine blocks
//! are walls, including the cap above the rounded window course.

use super::{Drawing, K, Warehouse, shop};

pub(super) const DRAWING: Drawing = shop(
    Warehouse,
    &[K(0x20), K(0x0d), K(0x21)],
    &[K(0x37), K(0x7d), K(0x7e)],
)
.floors(&[K(0x68), K(0x7f), K(0x69)]);

// Require both end stones and every panel of the unbroken foundation.
// A changed entrance on a later sheet must never be bricked over.
pub(super) fn closed(glyphs: impl Fn(usize) -> [u16; 4]) -> bool {
    glyphs(0) == [0x0f, 0x4b, 0x1d, 0x1a]
        && (2..10)
            .step_by(2)
            .all(|x| glyphs(x) == [0x4b, 0x4b, 0x1a, 0x1a])
        && glyphs(10) == [0x4b, 0x1f, 0x1a, 0x3c]
}


#[cfg(test)]
mod tests {
    use crystal_render_api::VisualWorldFrame;

    use super::super::{audit, tests::render};
    use crate::mesh::{CellCoverageKind, GridGeometry, tests as fixture};

    const WIDTH: usize = 34;
    const HEIGHT: usize = 74;

    fn warehouse() -> VisualWorldFrame {
        let mut sources = vec![fixture::source_with_tile(1, 0, 0, 6); WIDTH * HEIGHT];
        let blocks = [[0x20, 0x0d, 0x21], [0x68, 0x7f, 0x69], [0x37, 0x7d, 0x7e]];
        for y in 0..12 {
            for x in 0..12 {
                let glyph = match (y, x) {
                    (10, 0) => 0x0f,
                    (10, 11) => 0x1f,
                    (10, _) => 0x4b,
                    (11, 0) => 0x1d,
                    (11, 11) => 0x3c,
                    (11, _) => 0x1a,
                    _ => 0x32,
                };
                let mut source = fixture::source_with_tile(
                    blocks[y / 4][x / 4],
                    (x % 4) as u8,
                    (y % 4) as u8,
                    glyph,
                );
                source.tileset_id = "kanto".into();
                sources[(60 + y) * WIDTH + 20 + x] = source;
            }
        }
        let mut frame = fixture::frame(WIDTH as u32, HEIGHT as u32, sources);
        frame.map_id = "MnDuluth".into();
        frame
    }

    #[test]
    fn warehouse_owns_its_entire_cap_and_leaves_the_pavement_free() {
        let frame = warehouse();
        let grid = GridGeometry {
            width: WIDTH,
            height: HEIGHT,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let mut coverage = vec![CellCoverageKind::Flat; cells.len()];
        audit("MnDuluth", &cells, &grid, &mut coverage);
        let (mesh, claimed) = render(&frame, &vec![false; cells.len()]);
        for (i, &owned) in claimed.iter().enumerate() {
            let inside = (20..32).contains(&(i % WIDTH)) && (60..72).contains(&(i / WIDTH));
            assert_eq!(inside, owned);
            assert_eq!(inside, coverage[i] == CellCoverageKind::Building);
        }
        assert!(mesh.rigid_paint.is_empty() && mesh.cutaway_links.is_empty());
        assert_eq!(mesh.rigid_buildings.len(), 1);
        let (west, _, north, _) = grid.bounds(20, 60);
        let (_, east, _, south) = grid.bounds(31, 71);
        for &[x, y, z] in mesh.solid.positions.iter().chain(&mesh.textured.positions) {
            assert!((west..=east).contains(&x) && (north..=south).contains(&z) && y >= 0.);
        }
    }

    #[test]
    fn a_shifted_site_broken_course_or_open_door_never_gets_a_closed_wall() {
        let mut frame = warehouse();
        let reserved = vec![false; frame.tiles.len()];
        frame.grid_origin.x = 2;
        assert!(!render(&frame, &reserved).1.contains(&true));
        frame.grid_origin.x = 0;
        for row in [60, 64, 68] {
            let i = row * WIDTH + 21;
            frame.tiles[i].source.subtile_column = 0;
            assert!(!render(&frame, &reserved).1.contains(&true));
            frame.tiles[i].source.subtile_column = 1;
        }
        for (i, glyph) in [0x0b, 0x0c, 0x1b, 0x1c].into_iter().enumerate() {
            frame.tiles[(70 + i / 2) * WIDTH + 26 + i % 2]
                .source
                .tile_index = glyph;
        }
        assert!(!render(&frame, &reserved).1.contains(&true));
    }
}
