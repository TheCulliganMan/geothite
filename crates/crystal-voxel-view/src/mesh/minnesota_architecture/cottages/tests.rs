//! Native two-course drawings in map coordinates, including the strip of
//! lawn above the Canoe Post. Coverage must match actual render ownership.

use bevy::prelude::Vec2;

use super::super::{audit, tests::render};
use crate::mesh::{CellCoverageKind, GridGeometry, tests as fixture};

#[test]
fn lake_and_porch_houses_require_their_full_native_address_and_door() {
    let porch = [0x18, 0x19, 0x16, 0x1e];
    for (owner, x, y, blocks) in [
        ("MnBrainerd", 23, 15, porch),
        ("MnDetroitLakes", 33, 27, porch),
        ("MnDetroitLakes", 41, 27, [0x2c, 0x2d, 0x2e, 0x2f]),
        ("MnDetroitLakes", 25, 3, [0x08, 0x09, 0x16, 0x1e]),
        ("MnRochester", 7, 7, porch),
        ("MnRochester", 7, 17, porch),
    ] {
        let left = 2 * x - 2;
        let top = 2 * y - 6;
        let (width, height) = (left + 8, top + 8);
        let count = width * height;
        let canoe = blocks[0] == 0x2c;
        let lawn = if canoe { 2 } else { 0 };
        let mut sources = vec![fixture::source_with_tile(1, 0, 0, 6); count];
        let mut footprint = vec![false; count];
        for row in 0..8 {
            for col in 0..8 {
                let i = (top + row) * width + left + col;
                let block = blocks[row / 4 * 2 + col / 4];
                let glyph = if row >= 6 && (2..4).contains(&col) {
                    let first = if canoe { 0x27 } else { 0x37 };
                    first + ((row - 6) * 2 + col - 2) as u16
                } else {
                    6
                };
                let mut tile =
                    fixture::source_with_tile(block, (col % 4) as u8, (row % 4) as u8, glyph);
                if owner == "MnRochester" {
                    tile.tileset_id = "johto_modern".into();
                }
                sources[i] = tile;
                footprint[i] = row >= lawn;
            }
        }
        let mut frame = fixture::frame(width as u32, height as u32, sources);
        frame.map_id = owner.into();
        let grid = GridGeometry {
            width,
            height,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let mut coverage = vec![CellCoverageKind::Flat; count];
        audit(owner, &cells, &grid, &mut coverage);
        let mut reserved = vec![false; count];
        for row in top..top + lawn {
            reserved[row * width + left..row * width + left + 8].fill(true);
        }
        let (mesh, claimed) = render(&frame, &reserved);
        assert_eq!(claimed, footprint, "{owner} ({x},{y})");
        assert!(coverage.iter().zip(claimed).all(|(&kind, cell)| kind
            == if cell {
                CellCoverageKind::Building
            } else {
                CellCoverageKind::Flat
            }));
        let door = Vec2::new((2 * x + 1) as f32, (2 * y + 1) as f32) * 8. - Vec2::splat(32.);
        assert_eq!(mesh.rigid_paint[0].doorway, door);
        assert_eq!(mesh.rigid_buildings[0].doorway, door);

        // Detroit Lakes and Rochester reuse these drawings outside the
        // listed addresses. Even an intact sheet there is not a residence.
        if matches!(owner, "MnDetroitLakes" | "MnRochester") {
            frame.grid_origin.x = 2;
            assert!(!render(&frame, &reserved).1.contains(&true));
            frame.grid_origin.x = 0;
        }
        frame.map_id = "MnWinona".into();
        assert!(!render(&frame, &reserved).1.contains(&true));
        frame.map_id = owner.into();
        frame.tiles[(height - 1) * width + left + 2]
            .source
            .tile_index = 6;
        assert!(!render(&frame, &reserved).1.contains(&true));
    }
}
