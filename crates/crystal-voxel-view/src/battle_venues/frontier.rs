//! The five waterfront exhibitions. The Lighthouse uses the working
//! lighthouse and sailboats on the existing shore. The other competitions
//! dress the fieldhouse in the colors and fixtures of their entry cards.
use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};
use crystal_render_api::VisualFrontierVenue;

use super::super::triangle;
use super::SurfaceMeshData;

type Paint = [f32; 4];
const BRASS: Paint = [0.89, 0.52, 0.15, 1.];
const CEDAR: Paint = [0.34, 0.135, 0.061, 1.];
const SPRUCE: Paint = [0.022, 0.15, 0.13, 1.];
const NAVY: Paint = [0.032, 0.06, 0.12, 1.];
const CREAM: Paint = [0.94, 0.85, 0.65, 1.];
const CORAL: Paint = [0.82, 0.105, 0.075, 1.];
const LAMP: Paint = [2.25, 1.34, 0.46, 1.];
const MINT: Paint = [0.33, 2.0, 1.54, 1.];
const LILAC: Paint = [0.59, 0.43, 1.37, 1.];

struct Court<'a> {
    mesh: &'a mut SurfaceMeshData,
    rotation: Quat,
}

impl Court<'_> {
    fn beam(&mut self, center: [f32; 3], size: [f32; 3], angle: f32, paint: Paint) {
        let center = self.rotation * Vec3::from_array(center);
        let q = self.rotation * Quat::from_rotation_z(angle);
        let axes = [q * Vec3::X, q * Vec3::Y, q * Vec3::Z];
        let half = std::array::from_fn::<_, 3, _>(|i| axes[i] * size[i] * 0.5);
        for i in 0..3 {
            for sign in [-1., 1.] {
                let p = center + half[i] * sign;
                let a = half[(i + 1) % 3] * sign;
                let b = half[(i + 2) % 3];
                triangle(self.mesh, p - a - b, p + a - b, p + a + b, paint);
                triangle(self.mesh, p - a - b, p + a + b, p - a + b, paint);
            }
        }
    }

    fn block(&mut self, at: [f32; 3], size: [f32; 3], paint: Paint) {
        self.beam(at, size, 0., paint);
    }

    fn lodge(&mut self) {
        // A double-height stone hearth, brass mantel and visible log courses.
        for n in 0..19 {
            let wood = if n % 2 == 0 {
                CEDAR
            } else {
                [0.26, 0.09, 0.04, 1.]
            };
            self.block([0., 0.23 + n as f32 * 0.4, -7.6], [20., 0.39, 0.32], wood);
        }
        for x in [-7., -3.6, 3.6, 7.] {
            self.block([x, 3.5, -7.31], [0.28, 7., 0.36], SPRUCE);
            self.block([x, 2.85, -7.05], [0.42, 0.81, 0.25], LAMP);
            for y in [2.4, 3.3] {
                self.block([x, y, -7.05], [0.56, 0.11, 0.4], BRASS);
            }
        }
        for i in 0..12 {
            for j in -2..=2 {
                let value = 0.17 + ((i * 7 + j + 4) % 5) as f32 * 0.021;
                self.block(
                    [j as f32 * 0.79, 0.3 + i as f32 * 0.58, -7.14],
                    [0.78, 0.565, 0.54],
                    [value, value * 0.9, value * 0.78, 1.],
                );
            }
        }
        self.block([0., 1.1, -6.85], [2.8, 2.1, 0.12], NAVY);
        self.block([0., 2.34, -6.79], [4.6, 0.21, 0.52], BRASS);
        for i in -5..=5 {
            let h = 0.41 + 0.67 * (i as f32 * 2.7).cos().abs();
            self.beam(
                [i as f32 * 0.2, h * 0.5 + 0.23, -6.7],
                [0.17, h, 0.15],
                0.24 * (i as f32).sin(),
                if i % 2 == 0 { LAMP } else { CORAL },
            );
        }
        self.dial(3.96, 1.13, BRASS);
    }

    fn dial(&mut self, y: f32, radius: f32, color: Paint) {
        for i in 0..32 {
            let a = TAU * i as f32 / 32.;
            self.beam(
                [radius * a.cos(), y + radius * a.sin(), -6.59],
                [0.09, radius * 0.18, 0.11],
                a,
                color,
            );
        }
        for i in 0..4 {
            self.beam(
                [0., y, -6.46],
                [0.09, radius * if i % 2 == 0 { 1.62 } else { 0.97 }, 0.09],
                TAU * i as f32 / 8.,
                color,
            );
        }
    }

    fn lab(&mut self) {
        self.block([0., 3.4, -7.4], [20., 7., 0.25], NAVY);
        for i in -13..=13 {
            let x = i as f32 * 0.7;
            self.block([x, 3.3, -7.18], [0.035, 6.6, 0.05], [0.14, 0.23, 0.38, 1.]);
            let signal = (x * 1.73).sin() * 0.45 + (x * 0.8).cos() * 0.38;
            self.block([x, 1.03 + signal, -7.08], [0.49, 0.08, 0.06], MINT);
        }
        self.dial(3.1, 2.0, LILAC);
        self.dial(3.1, 1.48, MINT);
        for x in [-6., -4., 4., 6.] {
            self.block([x, 2.45, -6.9], [1.52, 4.8, 0.52], [0.15, 0.18, 0.33, 1.]);
            self.block([x, 2.7, -6.6], [1.34, 3.65, 0.13], NAVY);
            for row in 0..9 {
                self.block(
                    [x, 1.18 + row as f32 * 0.37, -6.47],
                    [1.05, 0.075, 0.11],
                    if row % 4 == 0 { MINT } else { LILAC },
                );
            }
        }
    }

    fn stands(&mut self, grandstand: bool) {
        for tier in 0..6 {
            let y = 0.31 + tier as f32 * 0.46;
            let z = -6.5 - tier as f32 * 0.65;
            self.block(
                [0., y, z],
                [21., 0.46, 0.68],
                if grandstand { CEDAR } else { NAVY },
            );
            for i in -11..=11 {
                if i % 6 == 0 {
                    continue;
                }
                let paint = if grandstand {
                    if (tier + i) % 3 == 0 { BRASS } else { CORAL }
                } else if tier % 2 == 0 {
                    SPRUCE
                } else {
                    [0.06, 0.32, 0.31, 1.]
                };
                self.block(
                    [i as f32 * 0.88, y + 0.42, z - 0.19],
                    [0.73, 0.46, 0.18],
                    paint,
                );
            }
        }
        for x in [-8., -4., 0., 4., 8.] {
            self.block([x, 2.6, -9.9], [0.12, 5.2, 0.12], BRASS);
            self.block([x, 4.75, -9.8], [1.26, 0.55, 0.1], CORAL);
        }
        if grandstand {
            for i in -13..=13 {
                let x = i as f32 * 0.78;
                self.block(
                    [x, 5.7 - x.abs() * 0.12, -8.6],
                    [0.8, 0.26, 3.5],
                    if i % 2 == 0 { CREAM } else { CORAL },
                );
                self.block([x, 5.45 - x.abs() * 0.12, -6.9], [0.24, 0.19, 0.18], LAMP);
            }
        }
    }
}

pub(in crate::battle_view) fn append(
    mesh: &mut SurfaceMeshData,
    venue: VisualFrontierVenue,
    doubles: bool,
) {
    let rotation = if doubles {
        Quat::IDENTITY
    } else {
        Quat::from_rotation_y(7.8_f32.atan2(11.6))
    };
    let mut court = Court { mesh, rotation };
    match venue {
        VisualFrontierVenue::Lodge => court.lodge(),
        VisualFrontierVenue::Lab => court.lab(),
        VisualFrontierVenue::Arena => court.stands(false),
        VisualFrontierVenue::Grandstand => court.stands(true),
        VisualFrontierVenue::Lighthouse => {}
    }
}
