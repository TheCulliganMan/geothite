//! The Star Garden and Lemonade Lookout occupy the blocked parts of two
//! ordinary Fair furniture drawings. A source unit is half a walking square.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use super::{CREAM, IRON, Lot, Paint, append_solid_quad};

const BLUE: Paint = [0.024, 0.135, 0.53];
const GOLD: Paint = [0.99, 0.52, 0.035];
const SUN: Paint = [1., 0.86, 0.31];
const LAKE: Paint = [0.039, 0.56, 0.78];
const FOAM: Paint = [0.58, 0.94, 1.];

fn spoke(i: usize, n: usize) -> Vec3 {
    let (x, z) = (TAU * (i % n) as f32 / n as f32).sin_cos();
    Vec3::new(x, 0., z)
}

impl Lot<'_> {
    fn face(&mut self, points: [Vec3; 4], paint: Paint) {
        let [a, b, c, _] = points;
        let normal = (b - a).cross(c - a).normalize();
        let root = Vec3::new(self.x, 0., self.z);
        append_solid_quad(
            self.surface,
            points.map(|p| (root + p * self.unit).to_array()),
            normal.to_array(),
            [paint[0], paint[1], paint[2], 1.],
        );
    }

    fn band(&mut self, center: Vec3, [y, r]: [f32; 2], [top, outer]: [f32; 2], paint: Paint) {
        for i in 0..16 {
            let a = spoke(i, 16);
            let b = spoke(i + 1, 16);
            self.face(
                [
                    center + a * r + Vec3::Y * y,
                    center + b * r + Vec3::Y * y,
                    center + b * outer + Vec3::Y * top,
                    center + a * outer + Vec3::Y * top,
                ],
                paint,
            );
        }
    }

    pub(super) fn star_fountain(&mut self, snowy: bool) {
        let center = Vec3::new(1., 0., 1.);
        for (low, high, paint) in [
            ([0., 0.84], [0.13, 0.92], IRON),
            ([0.13, 0.92], [0.18, 0.91], GOLD),
            ([0.18, 0.91], [0.49, 0.95], BLUE),
            ([0.49, 0.95], [0.53, 0.98], CREAM),
            ([0.53, 0.98], [0.61, 0.98], GOLD),
            ([0.61, 0.98], [0.63, 0.82], SUN),
            ([0.63, 0.82], [0.52, 0.80], BLUE),
            (
                [0.55, 0.81],
                [0.55, 0.16],
                if snowy { [0.49, 0.76, 0.89] } else { LAKE },
            ),
            ([0.54, 0.33], [0.96, 0.21], BLUE),
            ([0.96, 0.21], [1.05, 0.30], GOLD),
            ([1.05, 0.30], [1.15, 0.22], SUN),
            ([1.15, 0.22], [1.64, 0.077], GOLD),
        ] {
            self.band(center, low, high, paint);
        }

        // Six parabolic jets start below the sculpture and return to the pool.
        for jet in 0..if snowy { 0 } else { 6 } {
            let dir = spoke(jet, 6);
            let across = Vec3::Y.cross(dir);
            let point = |j: usize, k: usize| {
                let t = j as f32 / 7.;
                let p =
                    center + dir * (0.18 + t * 0.53) + Vec3::Y * (1.06 + 0.86 * t - 1.38 * t * t);
                let corner = spoke(k, 4);
                p + (across * corner.x + Vec3::Y * corner.z) * 0.047
            };
            for i in 0..7 {
                for k in 0..4 {
                    self.face(
                        [
                            point(i, k),
                            point(i + 1, k),
                            point(i + 1, k + 1),
                            point(i, k + 1),
                        ],
                        if k == 0 || k == 3 { FOAM } else { LAKE },
                    );
                }
            }
            let splash = center + dir * 0.71 + Vec3::Y * 0.57;
            self.block(splash.to_array(), [0.13, 0.067, 0.13], FOAM);
        }

        // The four compass points are longer than their diagonal neighbors.
        // Two beveled faces meet at a common edge and enclose a blue jewel.
        let heart = center + Vec3::Y * 1.78;
        let ray = |i| {
            let d = spoke(i, 16);
            Vec3::new(d.x, d.z, 0.)
        };
        let edge = |i| {
            heart
                + ray(i)
                    * match i % 4 {
                        0 => 0.72,
                        2 => 0.48,
                        _ => 0.245,
                    }
        };
        for side in [-1., 1.] {
            let bevel = |i| heart + ray(i) * 0.11 + Vec3::Z * (side * 0.14);
            for i in 0..16 {
                let mut facet = [edge(i), bevel(i), bevel(i + 1), edge(i + 1)];
                if side < 0. {
                    facet.reverse();
                }
                let first = self.surface.positions.len();
                self.face(facet, if i % 2 == 0 { GOLD } else { SUN });
                self.surface.uvs[first..].fill([0., crate::city_lights::UV_BASE + 2.]);
            }
        }
        self.block(heart.to_array(), [0.22, 0.22, 0.31], BLUE);
        self.block(heart.to_array(), [0.105, 0.105, 0.33], FOAM);
    }

    pub(super) fn lemonade(&mut self) {
        let base = Vec3::new(2.81, 0.87, 1.18);
        for (low, high, paint) in [
            ([0., 0.19], [0.06, 0.19], FOAM),
            ([0.06, 0.19], [0.46, 0.23], GOLD),
            ([0.46, 0.23], [0.55, 0.24], SUN),
            ([0.55, 0.24], [0.61, 0.26], FOAM),
            ([0.61, 0.26], [0.61, 0.02], SUN),
        ] {
            self.band(base, low, high, paint);
        }
        self.block(
            [2.81, 1.66, 1.18],
            [0.059, 0.43, 0.059],
            [0.85, 0.041, 0.045],
        );
        self.block(
            [2.73, 1.845, 1.18],
            [0.19, 0.059, 0.059],
            [0.85, 0.041, 0.045],
        );
        self.block([3., 1.52, 1.19], [0.24, 0.24, 0.085], GOLD);
        self.block([3., 1.52, 1.19], [0.17, 0.17, 0.10], SUN);
    }
}
