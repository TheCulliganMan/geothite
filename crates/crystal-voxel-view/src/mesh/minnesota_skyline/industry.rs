//! Rail signals, grain and ore handling, survey instruments and the airworks.

use bevy::prelude::Vec3;

use super::roof::{BRASS, COPPER, CREAM, IRON, LAKE, LAMP, Paint, Roof, SNOW, TIMBER, VERMILION};

impl Roof<'_> {
    // A trussed iron frame shared by the rail station and the two feeder
    // banks at the Current gym. The red, blue and yellow lamps are fixed.
    fn gantry(&mut self, span: f32, height: f32, color: Paint) {
        for x in [-span, span] {
            for z in [-0.31, 0.31] {
                self.block(
                    [x, height / 2. - 0.21, z],
                    [0.16, height + 0.52, 0.17],
                    color,
                );
            }
            self.block([x, 0.07, 0.], [0.67, 0.61, 1.12], IRON);
            self.block([x, height - 0.58, 0.], [0.38, 0.23, 1.01], IRON);
        }
        for y in [height, height - 0.62] {
            self.block([0., y, 0.], [2. * span + 0.72, 0.13, 0.43], color);
        }
        for i in 0..8 {
            let x = span * (i as f32 / 4. - 1.);
            let [a, b] = if i % 2 == 0 {
                [height - 0.62, height]
            } else {
                [height, height - 0.62]
            };
            self.beam(
                Vec3::new(x, a, 0.),
                Vec3::new(x + span / 4., b, 0.),
                0.095,
                IRON,
            );
        }
    }

    pub(super) fn signals(&mut self) {
        self.gantry(2.64, 2.13, COPPER);
        for x in [-1.69, 0., 1.69] {
            self.block([x, 1.32, 0.], [0.68, 0.77, 0.49], IRON);
            self.block([x, 1.44, 0.31], [0.39, 0.41, 0.24], LAMP);
            self.block([x, 1.72, 0.28], [0.71, 0.12, 0.73], SNOW);
        }
        for x in [-2.64, 2.64] {
            self.block([x, 2.25, 0.], [0.24, 0.44, 0.27], BRASS);
        }
    }

    pub(super) fn winged_wheel(&mut self) {
        // A stepped wing on each side of the St Cloud station wheel picks
        // up the wind motif on the other side of town.
        let hub = Vec3::new(0., 1.32, 0.);
        self.block([0., 0.06, 0.], [2.39, 0.89, 0.84], IRON);
        self.rim(hub, 1.22, 0.21, BRASS);
        for i in 0..8 {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            self.beam(hub, hub + Vec3::new(1.11 * c, 1.11 * s, 0.), 0.14, COPPER);
        }
        self.block(hub.to_array(), [0.59, 0.59, 0.54], LAMP);
        for side in [-1., 1.] {
            for i in 0..3 {
                let y = 0.92 + i as f32 * 0.31;
                self.beam(
                    Vec3::new(side, y, 0.),
                    Vec3::new(side * (2.21 + i as f32 * 0.42), y + 0.54, 0.),
                    0.24,
                    if i == 2 { BRASS } else { SNOW },
                );
            }
        }
    }

    pub(super) fn semaphore(&mut self) {
        // Leave the station's own crest and clock on the forward roof pitch.
        for (side, tilt) in [(-1., 0.74), (1., 0.)] {
            let x = 2.39 * side;
            self.block([x, -0.02, 0.], [0.66, 0.75, 0.75], IRON);
            self.block([x, 1.16, 0.], [0.20, 2.39, 0.22], CREAM);
            self.block([x, 2.32, 0.], [0.39, 0.24, 0.41], IRON);
            let a = Vec3::new(x, 1.78, 0.21);
            let direction = Vec3::new(-side, tilt, 0.);
            for (from, to, color) in [
                (0., 0.82, VERMILION),
                (0.82, 1.07, SNOW),
                (1.07, 1.49, VERMILION),
            ] {
                self.beam(a + direction * from, a + direction * to, 0.34, color);
            }
            self.block([x, 1.78, 0.34], [0.62, 0.66, 0.33], IRON);
            self.block([x, 1.78, 0.53], [0.34, 0.36, 0.11], LAMP);
            for y in [0.47, 0.76, 1.05, 1.34] {
                self.block([x, y, 0.], [0.45, 0.09, 0.29], TIMBER);
            }
        }
    }

    pub(super) fn switchyard(&mut self) {
        self.gantry(3.04, 2.72, IRON);
        for x in [-3.04, -1.64, 1.64, 3.04] {
            self.block([x, 3.29, 0.], [0.2, 1.25, 0.2], TIMBER);
            for i in 0..3 {
                self.course(
                    x,
                    [2.76 + i as f32 * 0.27, 0.41],
                    [2.93 + i as f32 * 0.27, 0.25],
                    LAKE,
                );
            }
            self.block([x, 3.76, 0.], [0.28, 0.35, 0.3], LAMP);
        }
        self.block([0., 3.02, 0.], [2.47, 0.097, 0.35], IRON);
        self.block([0., 2.41, 0.38], [1.86, 1.76, 0.3], LAKE);
        for (a, b) in [
            ([0.38, 3.06], [-0.41, 2.37]),
            ([-0.41, 2.37], [0.38, 2.46]),
            ([0.38, 2.46], [-0.34, 1.81]),
        ] {
            self.beam(
                Vec3::new(a[0], a[1], 0.62),
                Vec3::new(b[0], b[1], 0.62),
                0.2,
                BRASS,
            );
        }
    }

    pub(super) fn foundry(&mut self) {
        for (x, h) in [(-3.88, 3.44), (-2.33, 4.26)] {
            self.course(x, [-0.48, 0.71], [h, 0.44], VERMILION);
            for y in [0.86, 2.03, h - 0.63] {
                let r = 0.78 - 0.27 * y / h;
                self.course(x, [y, r], [y + 0.13, r], IRON);
            }
            self.course(x, [h - 0.16, 0.55], [h + 0.13, 0.55], CREAM);
            self.course(x, [h + 0.13, 0.55], [h + 0.13, 0.4], IRON);
            self.course(x, [h + 0.13, 0.4], [h - 0.27, 0.4], IRON);
            self.block([x, h - 0.32, 0.], [0.82, 0.14, 0.82], IRON);
        }
        for x in [0., 2.16, 4.32] {
            // Sawtooth monitors: sloping slate on one face and a clerestory
            // on the other. A solid row of brick ties them to the mill roof.
            self.block([x, 0.09, 0.], [2.16, 0.89, 2.07], VERMILION);
            self.block([x, 0.67, 0.], [2.13, 0.34, 1.98], LAMP);
            self.block([x + 0.94, 1.1, 0.], [0.19, 1.11, 1.97], CREAM);
            self.face(
                [
                    Vec3::new(x - 1.07, 0.79, 1.07),
                    Vec3::new(x + 1.06, 1.69, 1.07),
                    Vec3::new(x + 1.06, 1.69, -1.07),
                    Vec3::new(x - 1.07, 0.79, -1.07),
                ],
                IRON,
            );
            for z in [-1., 1.] {
                let mut pane = [
                    Vec3::new(x - 0.99, 0.75, z),
                    Vec3::new(x + 0.96, 0.75, z),
                    Vec3::new(x + 0.96, 1.62, z),
                    Vec3::new(x - 0.99, 0.82, z),
                ];
                if z < 0. {
                    pane.reverse();
                }
                self.face(pane, COPPER);
                self.beam(
                    Vec3::new(x - 1.05, 0.79, z),
                    Vec3::new(x + 1.07, 1.69, z),
                    0.12,
                    IRON,
                );
            }
        }
    }

    pub(super) fn ore_crane(&mut self) {
        self.course(-1.43, [-0.48, 1.07], [0.89, 0.85], IRON);
        self.block([-1.43, 0.9, 0.], [3.72, 0.41, 2.21], BRASS);
        self.block([-2.12, 1.47, 0.], [1.26, 0.83, 1.78], LAKE);
        self.block([-2.12, 1.54, 0.91], [0.94, 0.48, 0.09], LAMP);
        self.block([-2.12, 1.96, 0.], [1.55, 0.17, 1.93], IRON);
        for z in [-0.61, 0.61] {
            let a = Vec3::new(-1.03, 1., z);
            let b = Vec3::new(3.97, 3.63, z);
            let pivot = Vec3::new(-1.17, 3.31, z);
            self.beam(a, pivot, 0.19, BRASS);
            self.beam(pivot, b, 0.075, IRON);
            self.beam(a, b, 0.23, BRASS);
            self.beam(pivot, Vec3::new(-3., 0.97, z), 0.11, IRON);
        }
        for i in 0..=5 {
            self.block(
                [i as f32 - 1.03, 1. + i as f32 * 0.526, 0.],
                [0.18, 0.18, 1.37],
                BRASS,
            );
        }
        self.block([-1.17, 3.29, 0.], [0.46, 0.35, 1.48], IRON);
        self.block([3.94, 2.49, 0.], [0.074, 2.34, 0.074], IRON);
        self.block([3.94, 1.22, 0.], [0.91, 0.52, 0.86], VERMILION);
        self.block([3.94, 1.48, 0.], [1.01, 0.13, 0.95], IRON);
    }

    pub(super) fn lookout(&mut self) {
        for side in [-1., 1.] {
            for z in [-0.76, 0.76] {
                let base = Vec3::new(side * 1.27, -0.67, z);
                self.beam(base, Vec3::new(side * 0.96, 2.38, z), 0.2, TIMBER);
                self.beam(
                    Vec3::new(side * 1.14, 0.28, z),
                    Vec3::new(-side, 2.16, z),
                    0.11,
                    IRON,
                );
            }
        }
        self.block([0., 2.28, 0.], [3.36, 0.31, 2.59], TIMBER);
        self.block([0., 2.68, 0.], [2.64, 0.62, 2.01], VERMILION);
        self.block([0., 3.19, 0.], [2.56, 0.68, 1.98], LAMP);
        for x in [-1.26, -0.44, 0.44, 1.26] {
            for z in [-0.99, 0.99] {
                self.block([x, 3.21, z], [0.12, 0.81, 0.12], TIMBER);
            }
        }
        self.block([0., 3.6, 0.], [3.16, 0.24, 2.51], IRON);
        self.course(0., [3.68, 1.53], [4.49, 0.15], COPPER);
        self.block([0., 4.54, 0.], [0.33, 0.31, 0.33], BRASS);
    }

    pub(super) fn telescope(&mut self) {
        self.course(0., [-0.77, 1.07], [0.64, 0.86], IRON);
        self.course(0., [0.64, 0.97], [0.88, 0.97], BRASS);
        self.course(0., [0.88, 0.97], [0.88, 0.045], IRON);
        self.block([0., 0.86, 0.], [0.15, 0.12, 0.15], BRASS);
        for z in [-0.53, 0.53] {
            self.block([0., 1.39, z], [0.41, 1.11, 0.19], COPPER);
        }
        let center = Vec3::new(0., 1.9, 0.);
        let ray = Vec3::new(-0.86, 0.51, 0.);
        for (a, b, width, color) in [
            (-1.67, -1.17, 0.35, IRON),
            (-1.17, -0.77, 0.58, BRASS),
            (-0.77, 1.54, 0.95, LAKE),
            (1.54, 1.78, 1.13, BRASS),
            (1.78, 2.11, 1.02, IRON),
            (2.11, 2.17, 0.8, SNOW),
        ] {
            self.beam(center + ray * a, center + ray * b, width, color);
        }
        self.block([0., 1.88, 0.], [0.38, 0.38, 1.4], BRASS);
    }

    pub(super) fn wind_sock(&mut self) {
        self.block([-2.21, -0.07, 0.], [0.94, 1.09, 0.86], LAKE);
        self.block([-2.21, 1.77, 0.], [0.14, 3.27, 0.14], IRON);
        self.block([-2.21, 3.37, 0.], [0.26, 0.28, 0.26], LAMP);
        for y in [2.22, 3.4] {
            self.beam(
                Vec3::new(-2.21, 2.8, 0.),
                Vec3::new(-1.52, y, 0.),
                0.076,
                TIMBER,
            );
        }
        for i in 0..5 {
            let point = |j: usize, k: usize| {
                let u = j as f32;
                let (s, c) = (std::f32::consts::TAU * (k % 8) as f32 / 8.).sin_cos();
                let r = 0.59 - u * 0.068;
                Vec3::new(-1.52 + u * 0.93, 2.81 - 0.033 * u * u + s * r, c * r)
            };
            for j in 0..8 {
                let face = [
                    point(i, j),
                    point(i + 1, j),
                    point(i + 1, j + 1),
                    point(i, j + 1),
                ];
                let color = if i % 2 == 0 { VERMILION } else { SNOW };
                self.face(face, color);
                self.face([face[3], face[2], face[1], face[0]], color);
            }
        }
    }
}
