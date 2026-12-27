// Level inlays for the Minnesota fairgrounds. Each pattern partitions one
// 32-pixel square. No overlapping decal planes, extra height or collision.

use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_solid_quad};

type Pigment = [f32; 3];
type Point = [f32; 2];

const NAVY: Pigment = [0.044, 0.093, 0.161];
const SLATE: Pigment = [0.095, 0.198, 0.263];
const BRASS: Pigment = [0.79, 0.417, 0.086];
const HONEY: Pigment = [1., 0.656, 0.105];
const SUN: Pigment = [1., 0.854, 0.366];
const CREAM: Pigment = [0.921, 0.793, 0.557];
const GRASS: Pigment = [0.211, 0.413, 0.135];

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    for (i, tile) in cells.iter().enumerate() {
        let source = &tile.source;
        if !matches!(source.metatile_id, 0x8e..=0x99)
            || source.subtile_column != 0
            || source.subtile_row != 0
            || source.tileset_id.as_ref() != "mn_state_fair_native"
            || frame.scenery_map_at(tile.column, tile.row) != "MnStateFairgrounds"
        {
            continue;
        }
        let x = i % grid.width;
        let z = i / grid.width;
        if x + 4 > grid.width || z + 4 > grid.height {
            continue;
        }
        let indices = (0..4).flat_map(|r| (0..4).map(move |c| i + r * grid.width + c));
        if indices.clone().any(|j| {
            let cell = cells[j];
            let s = &cell.source;
            claimed[j]
                || reserved[j]
                || mesh.authored_cells[j].is_some()
                || s.tileset_id != source.tileset_id
                || s.metatile_id != source.metatile_id
                || usize::from(s.subtile_column) != j % grid.width - x
                || usize::from(s.subtile_row) != j / grid.width - z
                || frame.scenery_map_at(cell.column, cell.row) != "MnStateFairgrounds"
        }) {
            continue;
        }
        let (west, _, north, _) = grid.bounds(x, z);
        let [ox, oz] = frame
            .scenery_grid_origin_at(tile.column, tile.row)
            .to_array();
        let u = (ox + tile.column as i32).div_euclid(4);
        let v = (oz + tile.row as i32).div_euclid(4);
        let seed = (u.rem_euclid(173) * 31 + v.rem_euclid(173) * 19).rem_euclid(173) as usize;
        let start = mesh.solid.positions.len();
        let mut square = Square {
            out: &mut mesh.solid,
            west,
            north,
            dx: grid.tile_width / 8.,
            dz: grid.tile_height / 8.,
        };
        match source.metatile_id {
            0x8e => square.bond(seed, [0.66, 0.261, 0.189], 4),
            0x8f => square.dairy(),
            0x90 => square.planks(seed),
            0x91 => square.checks(),
            0x92 => square.bond(seed, [0.383, 0.482, 0.528], 3),
            0x93 => square.star(),
            id @ 0x94..=0x97 => square.chevron(id - 0x94),
            0x98 => square.gravel(seed),
            0x99 => square.meadow(seed),
            _ => continue,
        }
        // Authored pavements bypass the ordinary town palette. Carry the
        // same real ground season to their mosaic, wood and painted stones.
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            "MnStateFairgrounds",
            [
                (ox + tile.column as i32) as f32 + 2.,
                (oz + tile.row as i32) as f32 + 2.,
            ],
        );
        winter_colors(&mut mesh.solid, start, snow, source.metatile_id == 0x99);
        for j in indices {
            claimed[j] = true;
            mesh.authored_cells[j] = Some("northstar/fair-paving");
        }
    }
}

/// Snow on full native floor patterns, not an extra coplanar decal. Keep a
/// subdued trace of warm bricks and festival motifs under the walked snow.
pub(super) fn winter_colors(mesh: &mut SurfaceMeshData, start: usize, snow: f32, grass: bool) {
    let alpha = snow * if grass { 0.92 } else { 0.79 };
    if alpha <= 0. {
        return;
    }
    let winter = [0.79, 0.87, 0.94];
    for color in &mut mesh.colors[start..] {
        for i in 0..3 {
            color[i] += (winter[i] - color[i]) * alpha;
        }
    }
}

struct Square<'a> {
    out: &'a mut SurfaceMeshData,
    west: f32,
    north: f32,
    dx: f32,
    dz: f32,
}

impl Square<'_> {
    fn face(&mut self, corners: [Point; 4], [r, g, b]: Pigment) {
        let positions =
            corners.map(|[x, z]| [self.west + x * self.dx, 0., self.north + z * self.dz]);
        append_solid_quad(self.out, positions, [0., 1., 0.], [r, g, b, 1.]);
    }

    fn strip(&mut self, x: f32, z: f32, e: f32, s: f32, ink: Pigment) {
        self.face([[x, z], [x, s], [e, s], [e, z]], ink);
    }

    fn bond(&mut self, seed: usize, base: Pigment, rows: usize) {
        let mortar = base.map(|c| c * 0.63);
        for row in 0..rows {
            let z = (32 * row) as f32 / rows as f32;
            let s = (32 * (row + 1)) as f32 / rows as f32;
            self.strip(0., z, 32., z + 0.48, mortar);
            let mut x = 0.0f32;
            let mut e = if row % 2 == 0 { 16.0f32 } else { 8.0f32 };
            let mut n = seed + row;
            while x < 32. {
                if x > 0. || row % 2 == 0 {
                    self.strip(x, z + 0.48, x + 0.5, s, mortar);
                    x += 0.5;
                }
                let tone = [0.94, 0.99, 1.08, 0.89, 1.03][n % 5];
                self.strip(x, z + 0.48, e, s, base.map(|c| c * tone));
                x = e;
                e = (e + 16.).min(32.);
                n += 2;
            }
        }
    }

    fn planks(&mut self, seed: usize) {
        for row in 0..5 {
            let z = (row * 32) as f32 / 5.;
            let s = ((row + 1) * 32) as f32 / 5.;
            let joint = ((seed + row * 11) % 24 + 4) as f32;
            let tone = [0.94, 1., 1.07, 1.02, 0.9][(seed + row) % 5];
            let oak = [0.775 * tone, 0.473 * tone, 0.162 * tone];
            self.strip(0., z, 32., z + 0.43, [0.351, 0.18, 0.055]);
            self.strip(0., z + 0.43, 32., z + 0.91, [0.9, 0.61, 0.268]);
            self.strip(0., z + 0.91, joint, s, oak);
            self.strip(joint, z + 0.91, joint + 0.4, s, [0.477, 0.272, 0.11]);
            self.strip(joint + 0.4, z + 0.91, 32., s, oak.map(|c| c * 0.93));
        }
    }

    fn checks(&mut self) {
        for row in 0..4 {
            for col in 0..4 {
                let z = (row * 8) as f32;
                let x = (col * 8) as f32;
                let hue = if (row + col) % 2 == 0 {
                    [0.72, 0.128, 0.091]
                } else {
                    CREAM
                };
                self.strip(x, z, x + 8., z + 7.57, hue);
                self.strip(x, z + 7.57, x + 8., z + 8., hue.map(|v| v * 0.74));
            }
        }
    }

    fn dairy(&mut self) {
        for x in [8., 24.] {
            for z in [8., 24.] {
                let corners = [
                    [x - 8., z - 8.],
                    [x + 8., z - 8.],
                    [x + 8., z + 8.],
                    [x - 8., z + 8.],
                ];
                let tips = [[x, z - 8.], [x + 8., z], [x, z + 8.], [x - 8., z]];
                self.face([tips[0], tips[3], tips[2], tips[1]], CREAM);
                for i in 0..4 {
                    let c = corners[i];
                    let tone = if i < 2 {
                        [0.058, 0.427, 0.417]
                    } else {
                        [0.068, 0.47, 0.452]
                    };
                    self.face([c, tips[(i + 3) % 4], tips[i], c], tone);
                }
            }
        }
    }

    fn star(&mut self) {
        // Faceted eight-point compass rose with longer cardinal points.
        let point = |i: usize, r: f32| {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_8).sin_cos();
            [16. + r * c, 16. + r * s]
        };
        let star = |i| point(i, [13., 4., 8., 4.][i % 4]);
        let edge = |i| {
            let [x, z] = point(i, 1.);
            let k = 16. / (x - 16.).abs().max((z - 16.).abs());
            [16. + (x - 16.) * k, 16. + (z - 16.) * k]
        };
        for i in 0..16 {
            let j = (i + 1) % 16;
            let mid = [16., 16.];
            self.face(
                [mid, star(j), star(i), mid],
                if i % 2 == 0 { HONEY } else { SUN },
            );
            self.face([star(i), star(j), point(j, 14.), point(i, 14.)], NAVY);
            self.face(
                [point(i, 14.), point(j, 14.), point(j, 15.), point(i, 15.)],
                BRASS,
            );
            self.face([point(i, 15.), point(j, 15.), edge(j), edge(i)], SLATE);
        }
    }

    fn chevron(&mut self, quarter_turns: u16) {
        let rotate = |[mut x, mut z]: Point| {
            for _ in 0..quarter_turns {
                [x, z] = [32. - z, x];
            }
            [x, z]
        };
        // Split each half into trapezoids to keep the painted arrow flush.
        for (a, b, za, zb, gold) in [(5., 16., 15., 4., SUN), (16., 27., 4., 15., HONEY)] {
            for (near, far, color) in [
                ([0., 0.], [za, zb], NAVY),
                ([za, zb], [za + 9., zb + 9.], gold),
                ([za + 9., zb + 9.], [32., 32.], NAVY),
            ] {
                self.face(
                    [[a, near[0]], [a, far[0]], [b, far[1]], [b, near[1]]].map(rotate),
                    color,
                );
            }
        }
        for (a, b) in [(0., 5.), (27., 32.)] {
            self.face([[a, 0.], [a, 32.], [b, 32.], [b, 0.]].map(rotate), NAVY);
        }
    }

    fn gravel(&mut self, seed: usize) {
        for row in 0..3 {
            let z = (row * 32) as f32 / 3.;
            let s = ((row + 1) * 32) as f32 / 3.;
            let x = ((seed + 11 * row) % 26 + 2) as f32;
            let y = z + ((seed * 3 + row) % 7 + 1) as f32;
            let sand = [0.817, 0.65, 0.401];
            self.strip(0., z, 32., y, sand);
            self.strip(0., y, x, y + 0.9, sand);
            self.strip(x, y, x + 2.3, y + 0.9, [0.653, 0.468, 0.287]);
            self.strip(x + 2.3, y, 32., y + 0.9, sand);
            self.strip(0., y + 0.9, 32., s, sand);
        }
    }

    fn meadow(&mut self, seed: usize) {
        for row in 0..2 {
            let z = (row * 16) as f32;
            let x = 3. + ((seed + 13 * row) % 21) as f32;
            let y = z + 3. + ((seed * 3 + row * 5) % 8) as f32;
            let petal = if (seed + row).is_multiple_of(2) {
                CREAM
            } else {
                [0.949, 0.277, 0.169]
            };
            self.strip(0., z, 32., y - 2., GRASS);
            self.strip(0., y - 2., x - 2., y + 2., GRASS);
            self.strip(x + 2., y - 2., 32., y + 2., GRASS);
            self.strip(0., y + 2., 32., z + 16., GRASS);
            for i in -1..=1 {
                for j in -1..=1 {
                    let color = match (i, j) {
                        (0, 0) => HONEY,
                        (0, _) | (_, 0) => petal,
                        _ => GRASS,
                    };
                    let span = |d: i32| [-2., -0.7, 0.7, 2.][(d + 1) as usize];
                    self.strip(
                        x + span(i),
                        y + span(j),
                        x + span(i + 1),
                        y + span(j + 1),
                        color,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{GridGeometry, TerrainMeshData, append};
    use crate::mesh::tests::{frame, source_with_tile};

    #[test]
    fn fair_paving_covers_one_level_block_and_honors_reservations() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for block in [0x71, 0x85, 0x87, 0x8d, 0x9a]
            .into_iter()
            .chain(0x8e..=0x99)
        {
            let mut view = frame(
                4,
                4,
                (0..16)
                    .map(|i| {
                        let mut source = source_with_tile(block, i % 4, i / 4, 0x3c);
                        source.tileset_id = "mn_state_fair_native".into();
                        source
                    })
                    .collect(),
            );
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 16],
                ..Default::default()
            };
            let mut claimed = [false; 16];
            let mut reserved = [false; 16];
            let cells = view.tiles.iter().collect::<Vec<_>>();
            append(&mut mesh, &view, &cells, &grid, &mut claimed, &reserved);
            assert!(
                mesh.solid.positions.is_empty(),
                "foreign owner, block {block:x}"
            );

            view.map_id = "MnStateFairgrounds".into();
            reserved[4] = true;
            append(&mut mesh, &view, &cells, &grid, &mut claimed, &reserved);
            assert!(
                mesh.solid.positions.is_empty(),
                "reserved cell, block {block:x}"
            );
            reserved[4] = false;
            append(&mut mesh, &view, &cells, &grid, &mut claimed, &reserved);
            if !(0x8e..=0x99).contains(&block) {
                assert!(mesh.solid.positions.is_empty(), "existing block {block:x}");
                continue;
            }
            assert!(claimed.iter().all(|&cell| cell));
            for &[x, y, z] in &mesh.solid.positions {
                assert_eq!(y, 0.);
                assert!((-0.001..=32.001).contains(&x) && (-0.001..=32.001).contains(&z));
            }
            let mut area = 0.;
            for tri in mesh.solid.indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(|index| mesh.solid.positions[index as usize]);
                let twice = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
                assert!(twice >= -0.001, "inverted face in block {block:x}");
                area += twice * 0.5;
            }
            assert!(
                (area - 1024.).abs() < 0.01,
                "block {block:x} has area {area}"
            );
        }
    }
    #[test]
    fn custom_fair_mosaics_and_wood_get_authoritative_winter_without_new_faces() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for block in [0x8e, 0x90, 0x93, 0x99] {
            let mut view = frame(
                4,
                4,
                (0..16)
                    .map(|i| {
                        let mut s = source_with_tile(block, i % 4, i / 4, 0x3c);
                        s.tileset_id = "mn_state_fair_native".into();
                        s
                    })
                    .collect(),
            );
            view.map_id = "MnStateFairgrounds".into();
            let mut render = |winter| {
                view.snow_ground = Some(winter);
                let cells = view.tiles.iter().collect::<Vec<_>>();
                let mut mesh = TerrainMeshData {
                    authored_cells: vec![None; 16],
                    ..Default::default()
                };
                let mut claimed = [false; 16];
                append(&mut mesh, &view, &cells, &grid, &mut claimed, &[false; 16]);
                assert!(claimed.into_iter().all(|c| c));
                mesh
            };
            let summer = render(false);
            let winter = render(true);
            assert_eq!(summer.solid.positions, winter.solid.positions);
            assert_eq!(summer.solid.indices, winter.solid.indices);
            assert_ne!(summer.solid.colors, winter.solid.colors);
            assert!(winter.solid.colors.iter().all(|c| c[2] > 0.73));
        }
    }
}
