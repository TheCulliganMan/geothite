//! North Shore dining groups, a sloping painted frieze and quilted cedar beds.

use std::f32::consts::TAU;

use crystal_render_api::VisualTileSource;

use super::{BRASS, CEDAR, CREAM, HONEY, INDIGO, Joinery, Part, TEAL, WALNUT, Wood};

pub(super) fn hall(cell: &VisualTileSource) -> Option<Part> {
    // The top half is the aisle to both bookcases, including the cake clue.
    if matches!(cell.metatile_id, 0x51 | 0x43) {
        return (cell.subtile_column == 0 && cell.subtile_row == 2).then_some(Part::Shelf);
    }
    if cell.subtile_column != 0 || cell.subtile_row != 0 {
        return None;
    }
    Some(match cell.metatile_id {
        0x42 | 0x63 => Part::Dining,
        0x46..=0x48 | 0x53..=0x57 => Part::Mural(2),
        0x49..=0x4b | 0x58..=0x5c => Part::Mural(1),
        0x4c..=0x4e | 0x5d..=0x61 => Part::Mural(0),
        _ => return None,
    })
}
pub(super) fn loft(cell: &VisualTileSource) -> Option<Part> {
    if cell.subtile_column != 0 || cell.subtile_row != 0 {
        return None;
    }
    Some(match cell.metatile_id {
        0x43 | 0x46 | 0x48 => Part::Bed,
        0x41 => Part::Window,
        _ => return None,
    })
}

impl Joinery<'_> {
    fn turned(&mut self, [x, y, z]: [f32; 3], radius: f32, h: f32, paint: Wood) {
        let point = |i: usize, b: f32| {
            let (s, c) = (TAU * i as f32 / 24.).sin_cos();
            [x + radius * s, y + b, z + radius * c]
        };
        for i in 0..24 {
            self.face(
                [point(i, 0.), point(i + 1, 0.), point(i + 1, h), point(i, h)],
                paint,
            );
            self.face(
                [[x, y + h, z], point(i, h), point(i + 1, h), [x, y + h, z]],
                paint,
            );
        }
    }

    fn chair(&mut self, x: f32, z: f32, dx: f32, dz: f32) {
        for a in [-0.58, 0.58] {
            for b in [-0.56, 0.56] {
                self.timber([x + a, 0.44, z + b], [0.14, 0.87, 0.14], CEDAR);
            }
            self.timber(
                [x + dx * 0.68 + a * dz, 1.36, z + dz * 0.68 + a * dx],
                [0.13, 1.35, 0.13],
                HONEY,
            );
        }
        self.timber([x, 0.84, z], [1.48, 0.21, 1.46], HONEY);
        self.timber([x, 1., z], [1.27, 0.15, 1.22], INDIGO);
        let width = 0.15 + dz.abs() * 1.27;
        let depth = 0.15 + dx.abs() * 1.27;
        for h in [1.52, 1.95] {
            self.timber(
                [x + dx * 0.68, h, z + dz * 0.68],
                [width, 0.15, depth],
                CEDAR,
            );
        }
        self.timber(
            [x + dx * 0.68, 1.99, z + dz * 0.68],
            [width + 0.035, 0.07, depth + 0.035],
            BRASS,
        );
    }

    pub(super) fn dining(&mut self, clue: bool, flower: bool) {
        self.floor(8, 8);
        for [x, z, dx, dz] in [
            [3., 1., 0., -1.],
            [7., 3., 1., 0.],
            [5., 7., 0., 1.],
            [1., 5., -1., 0.],
        ] {
            self.chair(x, z, dx, dz);
        }
        self.turned([4., 0.04, 4.], 1.32, 0.19, WALNUT);
        self.turned([4., 0.23, 4.], 0.52, 0.99, CEDAR);
        self.turned([4., 1.05, 4.], 1.93, 0.49, INDIGO);
        self.turned([4., 1.54, 4.], 1.97, 0.057, HONEY);
        self.turned([4., 1.597, 4.], 2., 0.22, [0.03, 0.095, 0.348]);
        for i in 0..4 {
            let (s, c) = (TAU * (i as f32 + 0.5) / 4.).sin_cos();
            let (x, z) = (4. + 1.38 * s, 4. + 1.38 * c);
            self.turned([x, 1.82, z], 0.426, 0.066, CREAM);
            self.turned([x, 1.888, z], 0.305, 0.026, [0.852, 0.866, 1.]);
            self.turned([x + 0.54 * c, 1.82, z - 0.54 * s], 0.145, 0.31, BRASS);
            if clue && i == 2 {
                for (a, b) in [(0., 0.1), (-0.15, 0.02), (0.11, -0.11)] {
                    self.turned([x + a, 1.916, z + b], 0.093, 0.031, [0.92, 0.015, 0.12]);
                }
            }
        }
        self.turned([4., 1.82, 4.], 0.42, 0.17, HONEY);
        self.turned([4., 1.99, 4.], 0.32, 0.23, CREAM);
        if flower {
            self.turned([4., 2.22, 4.], 0.111, 0.56, TEAL);
            for [x, y, z] in [[3.86, 2.55, 4.], [4.14, 2.69, 4.1], [4., 2.84, 3.86]] {
                self.turned([x, y, z], 0.156, 0.23, [0.985, 0.062, 0.094]);
            }
        } else {
            self.turned([4., 2.22, 4.], 0.115, 0.36, CREAM);
            self.turned([4., 2.58, 4.], 0.07, 0.145, [1., 0.365, 0.01]);
        }
    }

    pub(super) fn mural(&mut self, course: u16, block: u16) {
        let row = f32::from(course);
        let low = row * 2.9;
        let high = low + 2.9;
        let south = 4. + row * 2.85;
        let north = south - 1.15;
        self.panel(
            [0., 0., 4., 4.],
            [
                [0., high, north],
                [0., low, south],
                [4., low, south],
                [4., high, north],
            ],
        );
        if course == 2 {
            self.timber([2., high, north], [4., 0.42, 0.55], WALNUT);
            self.timber([2., high, north + 0.3], [4., 0.09, 0.08], BRASS);
        }
        if matches!(block, 0x49..=0x4b) {
            self.timber([2., low, south + 0.2], [4., 0.3, 0.72], CEDAR);
            self.timber([2., low + 0.21, south + 0.2], [4., 0.12, 0.8], HONEY);
        }
        if course == 0 {
            self.timber([2., 0.13, 4.04], [4., 0.25, 0.33], WALNUT);
            if (0x4c..=0x4e).contains(&block) {
                self.timber([2., 0.145, 4.28], [4., 0.29, 0.68], [0.34, 0.24, 0.205]);
                if block != 0x4d {
                    let x = if block == 0x4c { 0.57 } else { 3.43 };
                    for i in 0..5 {
                        let tint = if i % 2 == 0 {
                            [0.43, 0.29, 0.212]
                        } else {
                            [0.26, 0.2, 0.151]
                        };
                        self.timber([x, 0.32 + i as f32 * 0.56, 3.69], [1., 0.52, 0.93], tint);
                    }
                } else {
                    for i in 0..7 {
                        let x = 0.43 + 0.52 * i as f32;
                        self.timber([x, 0.465, 4.18], [0.46, 0.31, 0.71], WALNUT);
                        self.timber([x, 0.465, 4.54], [0.27, 0.18, 0.04], [1., 0.165, 0.016]);
                    }
                }
            }
        }
    }

    pub(super) fn shelf(&mut self) {
        self.timber([2., 0.91, 0.86], [4., 1.82, 1.59], WALNUT);
        self.panel(
            [0., 0., 4., 2.],
            [
                [0., 1.89, 1.66],
                [0., 0., 1.66],
                [4., 0., 1.66],
                [4., 1.89, 1.66],
            ],
        );
        self.timber([2., 1.92, 0.91], [4., 0.16, 1.82], HONEY);
    }

    pub(super) fn bed(&mut self) {
        self.floor(4, 8);
        self.timber([2., 1.21, 0.55], [3.74, 2.42, 0.43], CEDAR);
        self.timber([2., 0.77, 4.], [3.78, 0.42, 7.15], WALNUT);
        self.timber([2., 1.11, 4.], [3.44, 0.37, 6.94], CREAM);
        self.timber([2., 1.48, 1.56], [2.65, 0.42, 1.06], [1., 0.848, 0.685]);
        self.mat([0.23, 2.15, 3.77, 7.41], 1.338, [0.29, 2., 3.71, 6.53]);
        for x in [0.24, 3.76] {
            for z in [0.42, 7.53] {
                let h = if z < 1. { 2.62 } else { 1.68 };
                self.timber([x, h / 2., z], [0.26, h, 0.28], CEDAR);
                self.timber([x, h, z], [0.34, 0.16, 0.36], BRASS);
            }
        }
        self.timber([2., 1.11, 7.54], [3.47, 0.85, 0.25], CEDAR);
        self.timber([2., 1.52, 7.54], [3.57, 0.117, 0.29], HONEY);
    }

    pub(super) fn window(&mut self) {
        self.timber([2., 1.97, 2.], [4., 3.94, 3.95], WALNUT);
        self.panel(
            [0., 0., 4., 4.],
            [
                [0., 4., 3.99],
                [0., 0., 3.99],
                [4., 0., 3.99],
                [4., 4., 3.99],
            ],
        );
        self.timber([2., 0.48, 4.1], [3.15, 0.18, 0.47], HONEY);
    }
}
