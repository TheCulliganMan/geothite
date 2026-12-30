//! Grandstand, league hall, conservatories and the fossil lab.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::super::minnesota_architecture::fair_wheel_motion;
use bevy::prelude::Vec3;

use super::roof::{BRASS, COPPER, CREAM, IRON, LAKE, LAMP, Paint, Roof, SNOW, TIMBER, VERMILION};

impl Roof<'_> {
    pub(super) fn midway(&mut self) {
        // The main gate is far west of the middle of the long grandstand.
        // Put the wheel toward that gate and carry pennants down the ridge.
        let hub = Vec3::new(-5.5, 3.05, 0.);
        let world_hub = self.ridge + hub * self.unit;
        self.block([-5.5, -0.09, 0.], [5.1, 0.69, 2.17], IRON);
        self.block([-5.5, 0.21, 0.], [5.21, 0.16, 2.26], CREAM);
        for side in [-1., 1.] {
            let center = hub + Vec3::Z * (0.87 * side);
            for x in [-1.95, 1.95] {
                self.beam(Vec3::new(hub.x + x, 0.22, center.z), center, 0.2, LAKE);
            }
            let rotating = self.mesh.positions.len();
            self.rim(hub + Vec3::Z * (0.27 * side), 2.29, 0.14, VERMILION);
            self.rim(center, 0.45, 0.17, BRASS);
            fair_wheel_motion::mark_range(self.mesh, rotating, world_hub, None);
        }
        self.block(hub.to_array(), [0.57, 0.57, 2.11], LAMP);
        // Each carriage hangs level from its own cross axle. Pigment and
        // lights follow the carriage, not the radial angle of the spokes.
        let colors = [LAKE, BRASS, COPPER, VERMILION];
        for i in 0..12 {
            let (s, c) = (i as f32 * TAU / 12.).sin_cos();
            let pin = hub + Vec3::new(2.21 * s, 2.21 * c, 0.);
            let color = colors[i % colors.len()];
            let rotating = self.mesh.positions.len();
            for z in [-0.27, 0.27] {
                let offset = Vec3::Z * z;
                self.beam(hub + offset, pin + offset, 0.073, SNOW);
            }
            fair_wheel_motion::mark_range(self.mesh, rotating, world_hub, None);
            let cabin = self.mesh.positions.len();
            self.block(pin.to_array(), [0.13, 0.13, 0.82], IRON);
            self.block([pin.x, pin.y - 0.08, 0.], [0.69, 0.13, 0.73], color);
            self.block([pin.x, pin.y - 0.28, 0.], [0.51, 0.31, 0.52], LAMP);
            self.block([pin.x, pin.y - 0.51, 0.], [0.68, 0.26, 0.71], color);
            let world_pin = self.ridge + pin * self.unit;
            fair_wheel_motion::mark_range(self.mesh, cabin, world_hub, Some(world_pin));
        }
        for (x, h, color) in [
            (0., 2.62, BRASS),
            (3.72, 3.08, COPPER),
            (7.44, 2.62, VERMILION),
        ] {
            self.pennant(x, h, color);
        }
    }

    // The long glass barrel is made of individual curved panels with raised
    // frames. Each end uses a separate fan of panes below the last arch.
    fn glasshouse(&mut self, x: f32, bays: usize, metal: Paint) {
        let width = bays as f32 * 1.14;
        let left = x - width * 0.5;
        let r = 1.27;
        let glass = [
            [0.13, 0.52, 0.57],
            [0.26, 0.71, 0.69],
            [0.36, 0.76, 0.78],
            [0.12, 0.42, 0.52],
        ];
        self.block([x, -0.21, 0.], [width + 0.27, 1.03, 2.76], metal);
        self.block([x, 0.35, 0.], [width + 0.41, 0.19, 2.91], CREAM);
        self.block([x, 0.87, 0.], [width, 0.99, 2.48], glass[0]);
        self.block([x, 1.29, 0.], [width + 0.18, 0.16, 2.71], metal);
        for i in 0..=bays {
            let station = left + i as f32 * 1.14;
            let point = |j: usize| {
                let (s, c) = (j as f32 * FRAC_PI_2 / 4.).sin_cos();
                Vec3::new(station, 1.31 + s * r, c * r)
            };
            for side in [-1., 1.] {
                self.block([station, 0.88, side * 1.25], [0.13, 1., 0.14], metal);
            }
            for j in 0..8 {
                let a = point(j);
                let b = point(j + 1);
                self.beam(a, b, 0.105, metal);
                if i < bays {
                    let step = Vec3::X * 1.14;
                    self.face([a, a + step, b + step, b], glass[(j + i % 2) % glass.len()]);
                }
                if i == 0 || i == bays {
                    let inner = Vec3::new(station, 1.31, 0.);
                    let mut panel = [a, b, inner + (b - inner) * 0.13, inner + (a - inner) * 0.13];
                    if i == bays {
                        panel.reverse();
                    }
                    self.face(panel, glass[(j + 1) % glass.len()]);
                    if j % 2 == 0 {
                        self.beam(inner, a, 0.085, metal);
                    }
                }
            }
            if i == 0 || i == bays {
                self.block([station, 1.32, 0.], [0.18, 0.41, 0.42], BRASS);
            }
        }
        self.block([x, 2.6, 0.], [width + 0.27, 0.15, 0.22], metal);
        for dx in [-0.35, 0.35] {
            self.block([x + dx * width, 2.75, 0.], [0.18, 0.48, 0.18], BRASS);
        }
    }

    pub(super) fn conservatory(&mut self) {
        self.glasshouse(0., 8, COPPER);
        for side in [-1., 1.] {
            let x = 5.28 * side;
            self.block([x, 0.03, 0.], [1.9, 1.34, 2.43], TIMBER);
            self.block([x, 0.89, 0.], [1.82, 0.74, 2.29], LAMP);
            self.block([x, 1.29, 0.], [2.08, 0.2, 2.62], COPPER);
            for z in [-1.13, 1.13] {
                for dx in [-0.78, 0., 0.78] {
                    self.block([x + dx, 0.94, z], [0.13, 0.61, 0.14], CREAM);
                }
            }
        }
    }

    pub(super) fn winter_garden(&mut self) {
        self.glasshouse(0., 5, TIMBER);
        // A pair of green copper spires repeat the stacked whorls of the
        // northwoods pines flanking the gym.
        for x in [-3.76, 3.76] {
            self.block([x, 0.31, 0.], [1.28, 1.48, 1.28], TIMBER);
            self.block([x, 1.15, 0.], [1.02, 0.42, 1.02], LAMP);
            for level in 0..3 {
                let h = 1.3 + 0.73 * level as f32;
                let radius = 1.18 - level as f32 * 0.23;
                self.course(x, [h, radius], [h + 0.13, radius * 0.95], SNOW);
                self.course(x, [h + 0.13, radius * 0.95], [h + 1.19, 0.06], COPPER);
            }
            self.block([x, 3.98, 0.], [0.24, 0.32, 0.24], BRASS);
        }
    }

    pub(super) fn union_depot(&mut self) {
        for x in [-6.25, 6.25] {
            self.glasshouse(x, 7, IRON);
        }
        self.block([0., 0.05, 0.], [4.22, 1.2, 2.72], VERMILION);
        self.block([0., 0.62, 0.], [4.5, 0.21, 2.92], CREAM);
        for x in [-1.54, 1.54] {
            self.block([x, 1.09, 0.], [0.82, 0.87, 1.33], VERMILION);
            self.block([x, 1.57, 0.], [0.97, 0.16, 1.51], COPPER);
        }
        self.clock(VERMILION, COPPER);
    }

    pub(super) fn league_cup(&mut self) {
        self.pennant(-5.39, 3.03, LAKE);
        self.pennant(3.46, 3.03, VERMILION);
        self.block([0., -0.13, 0.], [3.26, 0.82, 1.98], IRON);
        self.block([0., 0.32, 0.], [2.89, 0.19, 1.92], CREAM);
        self.block([0., 0.09, 1.01], [1.2, 0.34, 0.13], BRASS);
        for (a, b, color) in [
            ([0.39, 1.01], [0.62, 0.93], BRASS),
            ([0.62, 0.93], [0.77, 0.33], CREAM),
            ([0.77, 0.33], [1.47, 0.31], BRASS),
            ([1.47, 0.31], [1.72, 0.79], BRASS),
            ([1.72, 0.79], [2.26, 1.19], BRASS),
            ([2.26, 1.19], [3.24, 1.43], BRASS),
            ([3.24, 1.5], [3.49, 1.5], CREAM),
            ([3.49, 1.5], [3.49, 1.32], BRASS),
            ([3.49, 1.32], [2.67, 1.18], TIMBER),
            ([2.67, 1.18], [2.68, 0.04], TIMBER),
        ] {
            self.course(0., a, b, color);
        }
        for x in [-1.48, 1.48] {
            self.rim(Vec3::new(x, 2.55, 0.), 0.82, 0.23, BRASS);
        }
        self.block([0., 2.57, 1.26], [0.57, 0.66, 0.19], LAKE);
        self.block([0., 2.57, 1.39], [0.28, 0.33, 0.13], LAMP);
    }

    pub(super) fn fossil(&mut self) {
        // A spiral shell, divided into growing chambers, on a stone plinth.
        self.block([0., -0.08, 0.], [3.88, 0.98, 1.68], IRON);
        self.block([0., 0.45, 0.], [4.03, 0.18, 1.82], CREAM);
        let center = Vec3::new(0., 2.2, 0.);
        let point = |i: usize| {
            let t = i as f32 / 36.;
            let (s, c) = (1.48 + t * TAU * 1.65).sin_cos();
            center + Vec3::new(c, s, 0.) * (0.13 + 1.71 * t * t)
        };
        for i in 0..36 {
            let a = point(i);
            let b = point(i + 1);
            let size = 0.27 + 0.021 * i as f32;
            self.beam(
                a,
                b,
                size,
                if i % 2 == 0 {
                    CREAM
                } else {
                    [0.72, 0.47, 0.21]
                },
            );
            let edge = Vec3::Z * (size * 0.47);
            self.beam(a + edge, b + edge, 0.092, BRASS);
        }
        for x in [-0.75, 0.75] {
            self.block([x, 0.89, 0.], [0.23, 0.88, 0.28], COPPER);
        }
    }

    pub(super) fn mothosaic_lantern(&mut self) {
        // Mothlight Lodge's Mothosaic sign. Four folding tile panels frame
        // a thick amber lamp. The staggered blue panes trace the little lake.
        self.block([0., -0.19, 0.], [4.39, 0.93, 1.59], TIMBER);
        self.block([0., 0.33, 0.], [4.57, 0.23, 1.64], COPPER);
        self.course(0., [0.41, 0.73], [1.12, 0.46], BRASS);
        self.course(0., [1.12, 0.46], [2.79, 0.66], LAMP);
        self.course(0., [2.79, 0.75], [3.39, 0.05], COPPER);
        self.block([0., 3.43, 0.], [0.22, 0.31, 0.22], BRASS);
        for side in [-1., 1.] {
            let p = |x: f32, y, z| Vec3::new(x * side, y, z);
            self.beam(p(0.12, 2.94, 0.), p(1.09, 3.98, 0.), 0.095, BRASS);
            self.block([1.09 * side, 3.98, 0.], [0.2, 0.23, 0.2], LAMP);
            for (a, b, c, d) in [
                (p(0.37, 1.76, 0.), p(3.26, 2.39, -0.44), p(3.26, 3.68, -0.56), p(1.24, 3.08, -0.12)),
                (p(0.37, 1.09, 0.), p(2.18, 0.65, -0.54), p(2.71, 2.27, -0.39), p(0.37, 1.76, 0.)),
            ] {
                let at = |u, v| a.lerp(b, u).lerp(d.lerp(c, u), v);
                for j in 0..2 {
                    for i in 0..4 {
                        let (u, v) = (i as f32 * 0.25, j as f32 * 0.5);
                        let corners = [
                            at(u, v), at(u + 0.25, v), at(u + 0.25, v + 0.5), at(u, v + 0.5),
                        ];
                        let ink = match (i, j) {
                            (1, _) | (2, 0) => LAKE,
                            (0, 1) | (3, 0) => [0.49, 0.21, 0.49],
                            _ => COPPER,
                        };
                        self.face(corners, ink);
                        self.face([corners[3], corners[2], corners[1], corners[0]], ink);
                    }
                }
                for i in 0..=4 {
                    let u = i as f32 * 0.25;
                    self.beam(at(u, 0.), at(u, 1.), 0.075, BRASS);
                }
                for v in [0., 0.5, 1.] {
                    self.beam(at(0., v), at(1., v), 0.085, BRASS);
                }
            }
            self.block([2.66 * side, 2.79, -0.41], [0.46, 0.44, 0.22], LAMP);
        }
    }
}
