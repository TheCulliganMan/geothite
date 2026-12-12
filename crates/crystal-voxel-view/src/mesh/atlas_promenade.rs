//! The five floor panels east of the Grand Marais light become a timber
//! walk. The other painted shore panels carry low grass and shore flowers.
//! All rendering is relative to the existing support surface.

use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, atlas_art, modeled_interiors};

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    if frame.map_id.as_ref() != "MnGrandMarais" {
        return;
    }
    // The Mothlight sheet paints the same floor as native $8a..$8d and
    // $ba..$bd. Geometry projection can replace individual glyphs with
    // donors while retaining the original texture. Address these parcels
    // using Grand Marais's own movement grid, independent of tile family.
    for [x, z] in [
        [16, 28],
        [18, 28],
        [20, 28],
        [22, 28],
        [24, 28],
        [14, 12],
        [20, 12],
        [18, 14],
        [20, 14],
        [6, 20],
        [18, 24],
        [20, 24],
        [22, 24],
        [24, 24],
        [20, 26],
        [22, 26],
        [26, 30],
        [28, 30],
        [30, 30],
        [32, 30],
    ] {
        let Ok(col) = usize::try_from(2 * x - frame.grid_origin.x) else {
            continue;
        };
        let Ok(row) = usize::try_from(2 * z - frame.grid_origin.y) else {
            continue;
        };
        if col + 4 > grid.width || row + 4 > grid.height {
            continue;
        }
        let start = row * grid.width + col;
        let indices = (0..16).map(|j| start + j / 4 * grid.width + j % 4);
        if indices.clone().any(|i| {
            let tile = cells[i];
            frame.source_map_at(tile.column, tile.row) != "MnGrandMarais"
                || crate::cave_water::live_outdoor_water(tile, "MnGrandMarais")
                || matches!(tile.source.metatile_id, 0x35 | 0x76 | 0x79 | 0x7a)
        }) {
            continue;
        }
        // The surface may use a shallow relief mask. Sit the sill above
        // the highest support sample without moving the player's footing.
        let base = indices
            .filter_map(|i| mesh.footing_heights.get(i).copied())
            .filter(|height| height.is_finite())
            .reduce(f32::max)
            .unwrap_or_default();
        let (west, _, north, _) = grid.bounds(col, row);
        let panel = Panel {
            west,
            north,
            base,
            u: grid.tile_width,
            v: grid.tile_height,
        };
        if z == 28 {
            panel.deck(&mut mesh.solid, x);
        } else {
            panel.green(&mut mesh.solid, x, z);
        }
    }
}

struct Panel {
    west: f32,
    north: f32,
    base: f32,
    u: f32,
    v: f32,
}

impl Panel {
    fn point(&self, x: f32, y: f32, z: f32) -> [f32; 3] {
        [
            self.west + x * self.u,
            self.base + y * self.v,
            self.north + z * self.v,
        ]
    }

    fn timber(
        &self,
        surface: &mut SurfaceMeshData,
        [x, end, y, top, z, back]: [f32; 6],
        tint: [f32; 3],
    ) {
        let [w, lo, n] = self.point(x, y, z);
        let [e, hi, s] = self.point(end, top, back);
        modeled_interiors::architecture_box(surface, [w, e, lo, hi, n, s], tint);
    }

    fn deck(&self, surface: &mut SurfaceMeshData, x: i32) {
        // Six separate cedar planks per 32 px panel. The dark beam below
        // closes every joint so the illustrated nails never show through.
        let beam = [0.203, 0.097, 0.052];
        let iron = [0.15, 0.112, 0.077];
        self.timber(surface, [0., 4., 0., 0.046, 0., 4.], beam);
        for i in 0..6 {
            let a = i as f32 * (4. / 6.) + 0.014;
            let b = (i + 1) as f32 * (4. / 6.) - 0.014;
            let tone = [1., 0.93, 1.07, 0.98, 0.86, 1.04, 0.96][(i + x as usize) % 7];
            let tint = [0.48 * tone, 0.221 * tone, 0.098 * tone];
            self.timber(surface, [a, b, 0.044, 0.092, 0.11, 3.89], tint);
            for z in [0.34, 3.66] {
                let mid = (a + b) * 0.5;
                self.timber(
                    surface,
                    [mid - 0.038, mid + 0.038, 0.091, 0.102, z - 0.038, z + 0.038],
                    iron,
                );
            }
        }
        for z in [0., 3.9] {
            self.timber(
                surface,
                [0., 4., 0.044, 0.092, z, z + 0.1],
                [0.351, 0.172, 0.093],
            );
        }
        // Tie the rope to the lake side only. The path into town and the
        // whole north edge remain open. Leave gaps at both landing ends.
        if matches!(x, 18 | 20 | 22) {
            atlas_art::append(
                surface,
                "fence",
                self.point(2., 0.074, 3.99),
                [2. * self.u, 1.7 * self.v, 1.7 * self.v],
                0.,
            );
        }
    }

    fn green(&self, surface: &mut SurfaceMeshData, x: i32, z: i32) {
        // Shared world coordinates give adjacent lawns the same edge tint.
        let corners = [[0., 0.], [0., 4.], [4., 4.], [4., 0.]];
        let tones = corners.map(|[a, b]| {
            let t = ((x as f32 * 2. + a) * 0.34 + (z as f32 * 2. + b) * 0.59).sin();
            [0.205 + t * 0.013, 0.38 + t * 0.019, 0.159 + t * 0.01, 1.]
        });
        super::append_quad_colors(
            surface,
            corners.map(|[a, b]| self.point(a, 0.045, b)),
            [0., 1., 0.],
            [[0.; 2]; 4],
            tones,
        );
        // Low wildflowers hug the outside corners of the sea wall.
        if matches!((x, z), (6, 20) | (18, 24) | (22, 24) | (26, 30) | (30, 30)) {
            let side = if z == 30 { 3.55 } else { 0.46 };
            for (a, size) in [(0.57, 0.85), (1.39, 0.64), (3.34, 0.75)] {
                atlas_art::append(
                    surface,
                    "flowers",
                    self.point(a, 0.056, side),
                    [size * self.u, size * self.v, size * self.v],
                    0.,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests as fixture;
    use bevy::prelude::{IVec2, UVec2};

    // Actual hosted shore, movement squares x=14..33 and y=24..31. The
    // lighthouse sits above the unmodified landing at (15, 29).
    fn harbor() -> VisualWorldFrame {
        let rows = [
            [0xb1, 0xb2, 0x8a, 0x8b, 0x02, 0xb3, 0xad, 0x02, 0x05, 0x05],
            [0xb5, 0xb6, 0x01, 0x02, 0x8b, 0xb7, 0xb8, 0x02, 0x02, 0x3c],
            [0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xba, 0xb8, 0x02, 0x02, 0x02],
            [0xa3, 0xbf, 0xc0, 0xc1, 0xa3, 0x55, 0x8a, 0x8c, 0x8d, 0x8b],
        ];
        let mut sources = Vec::new();
        for z in 0..16 {
            for x in 0..40 {
                let block = rows[z / 4][x / 4];
                let glyph = match block {
                    0xb9..=0xbd => [0x47, 0x46, 0x46, 0x45][z % 4],
                    0x8a => {
                        [6, 6, 6, 6, 6, 6, 6, 6, 0xd8, 0xd9, 6, 6, 0xdb, 6, 6, 6][z % 4 * 4 + x % 4]
                    }
                    _ => 6,
                };
                let mut s = fixture::source_with_tile(block, (x % 4) as u8, (z % 4) as u8, glyph);
                s.tileset_id = "mn_marais_shore".into();
                sources.push(s);
            }
        }
        let mut frame = fixture::frame(40, 16, sources);
        frame.map_id = "MnGrandMarais".into();
        frame.grid_origin = IVec2::new(28, 48);
        frame.source_map_size_core_tiles = Some(UVec2::new(40, 38));
        frame
    }

    fn render(frame: &VisualWorldFrame) -> TerrainMeshData {
        let g = GridGeometry {
            width: 40,
            height: 16,
            origin_x: -160.,
            origin_z: -64.,
            tile_width: 8.,
            tile_height: 8.,
        };
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.; 640],
            ..Default::default()
        };
        mesh.footing_heights[9 * 40 + 10] = 0.02;
        let original = mesh.footing_heights.clone();
        append(
            &mut mesh,
            frame,
            &frame.tiles.iter().collect::<Vec<_>>(),
            &g,
        );
        assert_eq!(mesh.footing_heights, original);
        mesh
    }

    #[test]
    fn native_and_repacked_landing_have_identical_boards_and_ropes() {
        let mut frame = harbor();
        let result = render(&frame);
        let points = &result.solid.positions;
        // Each of five panels spans 32 world units along the seawall.
        for n in 0..5 {
            let middle = -112. + 32. * n as f32;
            assert!(
                points
                    .iter()
                    .any(|&[x, y, z]| (x - middle).abs() < 16. && y > 0.7 && z > 0. && z < 32.)
            );
            if (1..=3).contains(&n) {
                assert!(
                    points
                        .iter()
                        .any(|&[x, y, z]| (x - middle).abs() < 16. && y > 6. && z > 30.)
                );
            }
        }
        assert!(
            points
                .iter()
                .any(|&[x, y, z]| x == -96. && y > 0.3 && z == -64.)
        );
        for tile in &mut frame.tiles {
            if (0xba..=0xbd).contains(&tile.source.metatile_id) {
                tile.source.metatile_id = 0x8a + (tile.source.metatile_id - 0xba);
                if tile.column % 2 == 0 {
                    tile.source = fixture::source_with_tile(1, 0, 0, 6);
                }
            }
        }
        assert_eq!(render(&frame).solid.positions, *points);
        frame.map_id = "MnWinona".into();
        assert!(render(&frame).solid.positions.is_empty());
    }
}
