//! The Cedar Approach frontage, in glyphs from the northwest corner of the
//! matched 32 × 16 drawing. The crest and the door have different centerlines.

use bevy::prelude::{Quat, Vec2, Vec3};

use super::{BRASS, CEDAR, CREAM, HONEY, Joinery, TEAL, WALNUT, Wood};
use crate::city_lights;
use crate::mesh::housewares::{self, Suite};
use crate::mesh::{
    self, GridGeometry, SurfaceMeshData, TerrainMeshData, minnesota_skyline, northstar,
};

const SPRUCE: Wood = [0.018, 0.101, 0.084];
const COPPER: Wood = [0.052, 0.332, 0.256];
const RED: Wood = [0.47, 0.058, 0.026];
const BASALT: Wood = [0.11, 0.11, 0.14];
const STONE: Wood = [0.42, 0.34, 0.30];
const GLASS: Wood = [1., 0.65, 0.19];
const RIDGE: f32 = 11.4;
const EAVE: f32 = 8.2;
const WALL: f32 = 14.35;

struct Lodge<'a> {
    frame: Joinery<'a>,
    painted: &'a mut SurfaceMeshData,
    owner: usize,
}

/// The caller already checked every source cell, committed the footprint
/// and laid the approach paving that remains visible during the cutaway.
pub(in crate::mesh) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    [x, z]: [usize; 2],
    paintings: &mut northstar::Paintings,
) {
    let owner = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut lodge = Lodge {
        frame: Joinery {
            mesh,
            grid: *grid,
            underlay: None,
            x,
            z,
        },
        painted: &mut paintings.surface,
        owner,
    };
    lodge.walls();
    lodge.roof();
    lodge.veranda();
    lodge.chimney();

    let crest = lodge.frame.point([16., RIDGE + 0.25, 7.5]);
    minnesota_skyline::append(
        &mut mesh.solid,
        "MnMaraisCedarApproach",
        [30, 9],
        crest,
        grid.tile_height,
    );
    // The southwest quadrant of 0xa4 owns the warp. Keep its exact center
    // for both the painted surfaces and every piece of physical joinery.
    let (door_x, _, door_z, _) = grid.bounds(x + 17, z + 15);
    paintings.link_reveal(mesh, owner, paint, Vec2::new(door_x, door_z));
    mesh::mark_authored_rect(mesh, grid, [x, z, 32, 16], "northstar/street-front");
}

impl Lodge<'_> {
    // Painted facades live on the street reveal sheet, separate from the
    // always-visible ground texture that the indoor Joinery::panel uses.
    fn paint(&mut self, source: [[f32; 2]; 4], points: [[f32; 3]; 4]) {
        let points = points.map(|p| self.frame.point(p));
        let [a, b, c, _] = points.map(Vec3::from_array);
        let normal = (b - a).cross(c - a).normalize();
        let grid = self.frame.grid;
        let uv = source.map(|[u, v]| {
            [
                (self.frame.x as f32 + u) / grid.width as f32,
                (self.frame.z as f32 + v) / grid.height as f32,
            ]
        });
        mesh::append_quad(self.painted, points, normal.to_array(), uv, [1.; 4]);
    }

    fn glass(&mut self, center: [f32; 3], size: [f32; 3]) {
        let first = self.frame.mesh.solid.positions.len();
        self.frame.timber(center, size, GLASS);
        let surface = &mut self.frame.mesh.solid;
        city_lights::mark_window(surface, first..surface.positions.len(), self.owner, false);
    }

    fn walls(&mut self) {
        self.frame.timber([16., 4., 7.65], [31.2, 8., 13.2], CEDAR);
        // Separate the entrance from the two wings. The crest stays on the
        // plane above the porch while the small door returns into its recess.
        for (left, right, top, bottom, depth) in [
            (0., 12., 6.75, 16., WALL),
            (20., 32., 6.75, 16., WALL),
            (12., 20., 6.75, 12., 15.08),
            (12., 16., 12., 16., 15.08),
            (16., 18., 12., 16., WALL),
            (18., 20., 12., 16., 15.08),
        ] {
            let height = |v: f32| (16. - v) * (EAVE / 9.25);
            self.paint(
                [[left, top], [left, bottom], [right, bottom], [right, top]],
                [
                    [left, height(top), depth],
                    [left, height(bottom), depth],
                    [right, height(bottom), depth],
                    [right, height(top), depth],
                ],
            );
        }
        for x in [0.28, 31.72] {
            self.frame.timber([x, 4., 7.63], [0.44, 8., 13.4], WALNUT);
            // A second bank of leaded windows faces each side path.
            let outward = if x < 16. { -1. } else { 1. };
            for z in [2.6, 5.6, 8.6, 11.6] {
                for y in [2.2, 5.85] {
                    self.frame.timber([x, y, z], [0.47, 2.62, 1.86], RED);
                    self.glass([x + outward * 0.24, y, z], [0.02, 2.28, 1.54]);
                    let mullion = x + outward * 0.26;
                    self.frame
                        .timber([mullion, y, z], [0.03, 2.38, 0.10], WALNUT);
                    self.frame
                        .timber([mullion, y + 0.5, z], [0.03, 0.10, 1.56], WALNUT);
                }
            }
        }
    }

    fn roof(&mut self) {
        // The rear slope uses the unbroken cedar shakes between the painted
        // dormers. The south-facing roof is broken into real cross gables.
        for column in 0..16 {
            let x = 2. * column as f32;
            self.paint(
                [[2., 0.], [2., 6.5], [0., 6.5], [0., 0.]],
                [
                    [x + 2., RIDGE, 7.5],
                    [x + 2., EAVE, 0.],
                    [x, EAVE, 0.],
                    [x, RIDGE, 7.5],
                ],
            );
            self.paint(
                [[0., 0.], [0., 6.5], [2., 6.5], [2., 0.]],
                [
                    [x, RIDGE, 7.5],
                    [x, EAVE, 15.65],
                    [x + 2., EAVE, 15.65],
                    [x + 2., RIDGE, 7.5],
                ],
            );
        }
        self.frame
            .timber([16., RIDGE, 7.5], [32., 0.36, 0.54], COPPER);
        for x in [0., 32.] {
            let mut end = [
                [x, EAVE - 0.22, 0.],
                [x, RIDGE, 7.42],
                [x, RIDGE, 7.58],
                [x, EAVE - 0.22, 15.65],
            ];
            if x == 0. {
                end.reverse()
            }
            self.frame.face(end, SPRUCE);
        }
        for z in [0.2, 15.46] {
            self.frame.timber([16., 8., z], [32., 0.40, 0.38], WALNUT);
            self.frame.timber([16., 8.16, z], [32., 0.12, 0.40], COPPER);
        }
        for x in [4., 10., 22., 28.] {
            self.gable(x, false);
        }
        self.gable(16., true);
    }

    fn gable(&mut self, x: f32, entrance: bool) {
        let (half, peak, shoulder, front, apex, hem) = if entrance {
            (4., 12.35, EAVE, 15.9, 1.75, 7.0)
        } else {
            (1.81, 11.65, 10.07, 14.05, 2.18, 3.45)
        };
        // Use a narrow ridge flat so both triangles of every quad have
        // nonzero area and can receive the material's normal lighting.
        let left = x - half;
        let right = x + half;
        let inset = front - 0.16;
        let gable = [
            [x - 0.09, peak, inset],
            [left, shoulder, inset],
            [right, shoulder, inset],
            [x + 0.09, peak, inset],
        ];
        self.paint(
            [
                [x - 0.09, apex],
                [left, hem],
                [right, hem],
                [x + 0.09, apex],
            ],
            gable,
        );
        let mut back = gable.map(|[u, v, _]| [u, v, 7.6]);
        back.reverse();
        self.frame.face(back, SPRUCE);
        if !entrance {
            let sill = 8.81;
            self.frame
                .timber([x, 9.35, 11.85], [half * 2., 1.44, 4.], WALNUT);
            self.paint(
                [[left, hem], [left, 5.55], [right, 5.55], [right, hem]],
                [
                    [left, shoulder, inset],
                    [left, sill, inset],
                    [right, sill, inset],
                    [right, shoulder, inset],
                ],
            );
            self.frame
                .timber([x, sill, inset], [half * 2., 0.16, 0.36], RED);
            self.frame
                .timber([x, 9.51, inset + 0.04], [0.10, 1.44, 0.13], HONEY);
        }
        for (a, b, ya, yb) in [(left, x, shoulder, peak), (x, right, peak, shoulder)] {
            self.frame.face(
                [[a, ya, 7.6], [a, ya, front], [b, yb, front], [b, yb, 7.6]],
                SPRUCE,
            );
            for (z, color, depth) in [(front, COPPER, 0.15), (front - 0.07, HONEY, 0.26)] {
                self.frame.face(
                    [
                        [a, ya, z],
                        [a, ya - depth, z],
                        [b, yb - depth, z],
                        [b, yb, z],
                    ],
                    color,
                );
            }
            // Standing seams run down the actual roof pitch.
            let mut z = 8.1;
            while z < front {
                self.frame.face(
                    [
                        [a, ya + 0.02, z],
                        [a, ya + 0.02, z + 0.06],
                        [b, yb + 0.02, z + 0.06],
                        [b, yb + 0.02, z],
                    ],
                    TEAL,
                );
                z += 0.91;
            }
        }
        self.frame.timber(
            [x, peak, (front + 7.6) * 0.5],
            [0.22, 0.18, front - 7.6],
            COPPER,
        );
    }

    fn veranda(&mut self) {
        for (left, right) in [(0., 12.), (20., 32.)] {
            let mid = (left + right) / 2.;
            self.frame
                .timber([mid, 0.32, 14.44], [12., 0.64, 0.45], BASALT);
            self.frame
                .timber([mid, 3.92, 14.58], [12., 0.22, 0.58], HONEY);
            for bay in 0..=3 {
                let x = (left + 4. * bay as f32).clamp(0.34, 31.66);
                self.frame.timber([x, 4., 14.58], [0.28, 7.96, 0.5], WALNUT);
                self.frame
                    .timber([x, 0.59, 14.66], [0.63, 1.18, 0.68], STONE);
                if bay == 1 || bay == 2 {
                    self.sconce(x, 5.29, 15.03);
                }
            }
            for x in [mid - 4., mid, mid + 4.] {
                for y in [0.92, 4.43] {
                    self.frame.timber([x, y, 14.54], [2.43, 0.15, 0.46], RED);
                }
            }
        }
        for beam in 0..32 {
            self.frame.timber(
                [beam as f32 + 0.5, 7.79, 14.91],
                [0.18, 0.29, 1.88],
                if beam % 2 == 0 { CEDAR } else { HONEY },
            );
        }

        // The enamel crest is centered on the raised bay, one glyph
        // west of the actual door.
        let emblem = Vec3::from_array(self.frame.point([16., 5.83, 15.215]));
        Suite::Marquetry.attach(
            &mut self.frame.mesh.solid, "Door", emblem,
            housewares::unit(&self.frame.grid), Quat::IDENTITY,
        );
        for x in [12.23, 19.77] {
            self.frame.timber([x, 4., 14.94], [0.48, 8., 1.36], WALNUT);
            self.frame.timber([x, 4., 15.61], [0.19, 7.92, 0.14], HONEY);
            self.frame
                .timber([x, 0.67, 15.1], [0.78, 1.34, 1.48], STONE);
        }
        self.frame
            .timber([16., 7.17, 15.22], [7.6, 0.19, 0.43], CEDAR);
        self.frame
            .timber([16., 4.39, 15.31], [7.68, 0.24, 0.65], WALNUT);
        self.frame
            .timber([16., 4.51, 15.45], [7.68, 0.09, 0.55], BRASS);
        for x in [15.95, 18.05] {
            self.frame.timber([x, 1.84, 14.84], [0.16, 3.68, 1.02], RED);
            self.frame.timber([x, 1.8, 15.34], [0.12, 3.6, 0.1], CREAM);
        }
        self.frame
            .timber([17., 3.56, 14.93], [2.38, 0.18, 1.28], WALNUT);
        self.frame
            .timber([17., 0.08, 15.16], [2.36, 0.16, 1.62], STONE);
        for x in [13.43, 18.94] {
            self.sconce(x, 2.89, 15.49);
        }
    }

    fn sconce(&mut self, x: f32, y: f32, z: f32) {
        self.frame
            .timber([x, y, z - 0.17], [0.38, 1.24, 0.39], WALNUT);
        self.glass([x, y, z], [0.58, 0.77, 0.59]);
        for height in [y - 0.43, y + 0.43] {
            self.frame.timber([x, height, z], [0.72, 0.13, 0.68], BRASS);
        }
        self.frame
            .timber([x, y + 0.57, z], [0.42, 0.18, 0.43], TEAL);
    }

    fn chimney(&mut self) {
        // Mortar stays visible through the staggered joints. The split
        // clay flues sit above the cap, clear of the ridge lantern.
        let x = 7.2;
        let z = 6.;
        let stones = [
            STONE,
            [0.26, 0.22, 0.18],
            [0.39, 0.28, 0.22],
            [0.22, 0.22, 0.23],
        ];
        self.frame.timber([x, 12.1, z], [2.32, 4.9, 1.58], BASALT);
        for course in 0..9 {
            let y = 10.39 + 0.49 * course as f32;
            let split = if course % 2 == 0 { 0.43 } else { -0.31 };
            for (i, (l, r)) in [(-1.21, split), (split, 1.21)].into_iter().enumerate() {
                self.frame.timber(
                    [x + (l + r) / 2., y, z],
                    [r - l - 0.05, 0.445, 1.72],
                    stones[(course + i) % 4],
                );
            }
        }
        self.frame.timber([x, 14.65, z], [2.75, 0.28, 2.1], STONE);
        for flue in [x - 0.56, x + 0.56] {
            self.frame.timber([flue, 15., z], [0.76, 0.62, 0.94], RED);
            self.frame
                .timber([flue, 15.23, z], [0.91, 0.24, 1.11], BASALT);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec2;

    use crate::city_lights;
    use crate::mesh::{GridGeometry, TerrainMeshData, northstar};

    #[test]
    fn cedar_approach_keeps_the_mural_and_door_on_one_cutaway() {
        let grid = GridGeometry {
            width: 40,
            height: 24,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -24.,
            origin_z: -16.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; grid.width * grid.height],
            ..Default::default()
        };
        let mut paintings = northstar::Paintings::default();
        super::append(&mut mesh, &grid, [3, 2], &mut paintings);
        paintings.finish(&mut mesh);

        let threshold = Vec2::new(17. * 8., 15. * 8.);
        assert_eq!(mesh.rigid_buildings[0].doorway, threshold);
        assert_eq!(mesh.rigid_paint[0].doorway, threshold);
        assert_eq!(
            mesh.rigid_paint[0].vertices,
            0..mesh.textured.positions.len()
        );
        assert_eq!(
            mesh.rigid_buildings[0].vertices,
            0..mesh.solid.positions.len()
        );
        assert_eq!(mesh.authored_cells.iter().flatten().count(), 32 * 16);
        assert!(!city_lights::collect(&mesh.solid).is_empty());
        for surface in [&mesh.solid, &mesh.textured] {
            assert!(surface.normals.iter().flatten().all(|n| n.is_finite()));
            for &[x, y, z] in &surface.positions {
                assert!(
                    (0.0..=256.).contains(&x) && y >= 0. && (0.0..=128.).contains(&z),
                    "outside the lodge at ({x}, {y}, {z})"
                );
            }
        }
        // Keep the whole transom on one panel, above the door.
        assert!(mesh.textured.uvs.chunks_exact(4).any(|uv| uv
            == [
                [15. / 40., 8.75 / 24.],
                [15. / 40., 14. / 24.],
                [23. / 40., 14. / 24.],
                [23. / 40., 8.75 / 24.],
            ]));
    }
}
