//! Blocked station plots carry the tracks on a continuous masonry arcade.
//! Each source block owns half a bay, including where terrain chunks meet.

use std::f32::consts::FRAC_PI_2;

use bevy::math::Vec3;
use crystal_render_api::glacier_line;

use super::{GIRDER, STONE, Section, SurfaceMeshData, cap, face};

type Color = [f32; 3];

const TRIM: Color = [0.77, 0.70, 0.54];
const SHADE: Color = [0.089, 0.125, 0.135];
const BRASS: Color = [0.96, 0.58, 0.15];

// Coordinates run from the pilaster to the keystone, up from the ground,
// and out from the track axis. Mirror each returning half and north face.
struct Bay {
    origin: Vec3,
    scale: Vec3,
    masonry: Color,
}

impl Bay {
    fn quad(&self, out: &mut SurfaceMeshData, corners: [[f32; 3]; 4], ink: Color, light: f32) {
        let mut vertices = corners.map(|p| self.origin + Vec3::from_array(p) * self.scale);
        if self.scale.x * self.scale.z < 0. {
            vertices.reverse();
        }
        face(out, vertices, ink, light);
    }

    fn panel(&self, out: &mut SurfaceMeshData, [x0, x1, y0, y1]: [f32; 4], z: f32, ink: Color) {
        self.quad(
            out,
            [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]],
            ink,
            1.,
        );
    }

    fn arch(&self, out: &mut SurfaceMeshData) {
        const SPRING: f32 = 5.05;
        const RECESS: f32 = 1.16;
        // Deep-set glazing behind an iron grille. The transom
        // and the arch share their spring line across the two half bays.
        self.panel(out, [0., 4., 1.12, SPRING], RECESS, [0.086, 0.21, 0.25]);
        self.panel(out, [0., 4., SPRING, 8.92], RECESS, [0.11, 0.29, 0.31]);
        self.panel(out, [0.98, 4., 1.12, 1.51], 1.22, GIRDER);
        self.panel(out, [0.98, 4., 3.86, 4.02], 1.22, SHADE);
        for x in [1.9, 2.9, 3.92] {
            self.panel(out, [x, x + 0.08, 1.51, SPRING], 1.21, SHADE);
        }
        self.panel(out, [0., 0.98, 1.12, SPRING], 1.42, self.masonry);
        self.quad(
            out,
            [
                [0.98, 1.12, 1.42],
                [0.98, 1.12, RECESS],
                [0.98, SPRING, RECESS],
                [0.98, SPRING, 1.42],
            ],
            STONE,
            0.57,
        );
        self.panel(out, [0., 0.98, 4.76, SPRING], 1.5, TRIM);
        self.panel(out, [0.98, 4., 4.86, SPRING], 1.22, GIRDER);
        let point = |i: usize, r: f32, z: f32| {
            let (s, c) = (FRAC_PI_2 * i as f32 / 6.).sin_cos();
            [if i == 6 { 4. } else { 4. - r * c }, SPRING + r * s, z]
        };
        // The fanlight ribs land on every other mortar joint. Mirror the
        // central half rib with its neighbor at the keystone.
        for i in [2, 4, 6] {
            let [ax, ay, z] = point(i, 3.02, 1.23);
            let [bx, by, _] = point(i, 0.48, z);
            let dx = (ay - SPRING) * 0.015;
            let dy = (4. - ax) * 0.015;
            let far = if i == 6 { 0. } else { 1. };
            self.quad(
                out,
                [
                    [bx - dx, by - dy, z],
                    [bx + dx * far, by + dy * far, z],
                    [ax + dx * far, ay + dy * far, z],
                    [ax - dx, ay - dy, z],
                ],
                GIRDER,
                1.,
            );
        }
        for i in 0..6 {
            let j = i + 1;
            self.quad(
                out,
                [
                    point(i, 0.18, 1.24),
                    point(j, 0.18, 1.24),
                    point(j, 0.51, 1.24),
                    point(i, 0.51, 1.24),
                ],
                BRASS,
                0.9,
            );
            let inner = |k, z| point(k, 3.02, z);
            let outer = |k, z| point(k, 3.62, z);
            let upper = |k| [outer(k, 1.36)[0], 8.92, 1.36];
            // Cut the spandrel to the outside profile of the voussoirs.
            self.quad(
                out,
                [outer(i, 1.36), outer(j, 1.36), upper(j), upper(i)],
                self.masonry,
                1.,
            );
            let tone = if i == 5 { BRASS } else { TRIM };
            self.quad(
                out,
                [
                    inner(i, 1.46),
                    inner(j, 1.46),
                    outer(j, 1.46),
                    outer(i, 1.46),
                ],
                tone,
                if i % 2 == 0 { 0.87 } else { 1. },
            );
            self.quad(
                out,
                [
                    inner(i, RECESS),
                    inner(j, RECESS),
                    inner(j, 1.46),
                    inner(i, 1.46),
                ],
                STONE,
                0.58,
            );
            self.quad(
                out,
                [
                    outer(i, 1.46),
                    outer(j, 1.46),
                    outer(j, 1.36),
                    outer(i, 1.36),
                ],
                TRIM,
                0.71,
            );
        }
        self.panel(out, [0., 0.38, SPRING, 8.92], 1.36, self.masonry);
    }
}

pub(super) fn append(out: &mut SurfaceMeshData, at: Section, [x, y, h]: [f32; 3], width: f32) {
    // The track resolver verifies a complete 4 x 4 drawing before assigning
    // any of its spans. Emit masonry once, at the west edge of that drawing.
    if x.fract() != 0. {
        return;
    }
    let first = !glacier_line::raised_platform([x - 0.5, y, h]);
    let last = !glacier_line::raised_platform([x + 1.5, y, h]);
    let forward = x as i32 % 2 == 0;
    let height = at.rise() - 0.38;
    let stone = if y < 1. {
        [0.51, 0.28, 0.17]
    } else {
        [0.42, 0.385, 0.34]
    };
    let east = Vec3::X * width * 4.;
    for side in [1., -1.] {
        let bay = Bay {
            origin: at.at(0., -at.rise()) + if forward { Vec3::ZERO } else { east },
            scale: Vec3::new(
                if forward { width } else { -width },
                at.up.y,
                side * at.across.z,
            ),
            masonry: stone,
        };
        for (lo, hi, ink) in [
            (-0.03, 0.71, STONE),
            (0.71, 0.94, TRIM),
            (0.94, 1.12, SHADE),
            (8.92, 9.15, SHADE),
            (9.15, 9.46, TRIM),
            (9.46, height, STONE),
        ] {
            bay.panel(out, [0., 4., lo, hi], 1.48, ink);
        }
        // Return both projecting courses to the recessed glass plane.
        for (level, a, b) in [(1.12, 1.48, 1.16), (8.92, 1.16, 1.48)] {
            bay.quad(
                out,
                [
                    [0., level, a],
                    [4., level, a],
                    [4., level, b],
                    [0., level, b],
                ],
                STONE,
                0.7,
            );
        }
        if last {
            // The last pier is integrated into the solid bridge abutment.
            bay.panel(out, [0., 4., 1.12, 8.92], 1.36, stone);
            for x in [0., 3.62] {
                bay.panel(out, [x, x + 0.38, 1.12, 8.92], 1.42, STONE);
            }
            for i in 0..8 {
                let bottom = 1.2 + i as f32 * 0.96;
                bay.panel(out, [0.44, 3.56, bottom, bottom + 0.88], 1.47, STONE);
            }
            bay.panel(out, [0.2, 3.8, 6.64, 6.99], 1.5, BRASS);
        } else {
            bay.arch(out);
        }
    }
    if first {
        cap(out, at, [-1.48, 1.48, -at.rise() - 0.03, 0.], STONE, false);
    }
    if last {
        let end = Section {
            center: at.center + east,
            ..at
        };
        cap(
            out,
            end,
            [-1.48, 1.48, -at.rise() - 0.03, -0.38],
            STONE,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::{IVec2, Vec3};
    use crystal_render_api::{VisualWorldFrame, glacier_line};

    use super::super::{GridGeometry, TerrainMeshData, append};

    #[test]
    fn lattice_ends_have_a_post_on_the_bridge_side_of_each_joint() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (station, approach) in [(0, false), (2, true), (2, false)] {
            let [west, east, row] = glacier_line::PLATFORMS[station];
            let (col, edge) = if approach {
                (west - 1, 32.)
            } else {
                (east, 0.)
            };
            let frame = VisualWorldFrame {
                map_id: "MnDetroitLakes".into(),
                grid_origin: IVec2::new(col, row) * 4,
                ..Default::default()
            };
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 16],
                ..Default::default()
            };
            append(&mut mesh, &frame, &grid);
            let rail = glacier_line::station_height(station) * 32.;
            for side in [-1., 1.] {
                let has_post = mesh.solid.positions.as_chunks::<4>().0.iter().any(|face| {
                    face.iter()
                        .all(|p| p[0] == edge && (p[2] - 12.) * side > 10.)
                        && face.iter().any(|p| p[1] < rail + 4.)
                        && face.iter().any(|p| p[1] > rail + 18.)
                });
                assert!(has_post, "unseated chord in column {col}, side {side}");
            }
        }
    }

    #[test]
    fn each_station_block_has_a_wall_without_a_truss_or_extra_footings() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (map, index) in [("MnDetroitLakes", 0), ("MnStCloud", 2)] {
            let origin = IVec2::from_array(glacier_line::map_origin(map).expect("station"));
            let [west, east, row] = glacier_line::PLATFORMS[index];
            let rail = glacier_line::station_height(index) * 32. + 1.12;
            for x in west..east {
                let frame = VisualWorldFrame {
                    map_id: map.into(),
                    grid_origin: (IVec2::new(x, row) - origin) * 4,
                    ..Default::default()
                };
                let mut mesh = TerrainMeshData {
                    authored_cells: vec![Some("northstar/glacier-rail"); 16],
                    footing_heights: vec![0.; 16],
                    ..Default::default()
                };
                append(&mut mesh, &frame, &grid);
                assert_eq!(mesh.footing_heights, [0.; 16]);
                assert!(
                    mesh.solid
                        .positions
                        .iter()
                        .all(|&[px, py, pz]| (0.0..=32.).contains(&px)
                            && (0.0..=24.).contains(&pz)
                            && py <= rail + 0.001)
                );
                assert!(
                    mesh.solid
                        .normals
                        .iter()
                        .all(|n| Vec3::from(*n).is_normalized())
                );
                for edge in [0., 32.] {
                    for side in [-1., 1.] {
                        assert!(
                            mesh.solid.positions.iter().any(|&[px, py, pz]| px == edge
                                && py <= 0.
                                && (pz - 12.) * side > 11.),
                            "unseated masonry in {map} at {x}"
                        );
                    }
                }
                assert!(mesh.solid.indices.len() / 3 < 650);
            }
        }
    }
}
