//! Tapered red pine with three notches cut across the bark.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};

use super::{Clearing, radial};
use crate::scenery_finish::{ATLAS_PAINT_UV, material_uv};

const BARK: Vec3 = Vec3::new(0.081, 0.028, 0.013);
const COPPER: Vec3 = Vec3::new(0.31, 0.117, 0.045);
const SAP: Vec3 = Vec3::new(0.73, 0.392, 0.13);
const HONEY: Vec3 = Vec3::new(0.93, 0.717, 0.37);

impl Clearing<'_> {
    // Root flares rise unevenly into the bark. The standing clues
    // occupy one half of a metatile, each with an eight-pixel radius.
    fn roots(&mut self, foot: Vec3, radius: f32, surface: [f32; 2]) {
        let damp = Vec3::new(0.044, 0.036, 0.018);
        let moss = Vec3::new(0.115, 0.157, 0.039)
            .lerp(Vec3::new(0.74, 0.83, 0.91), self.snow);
        for (i, angle) in [0.64, 1.89, 2.57, 3.82, 4.75, 5.67].into_iter().enumerate() {
            let out = radial(angle);
            let side = Vec3::Y.cross(out);
            let lean = 0.48 * (angle * 3.1).sin();
            let high = foot + Vec3::Y * (6.1 + 1.15 * angle.cos()) + out * (radius * 0.74);
            let bend = foot + out * 7.18 + side * lean + Vec3::Y * (2.55 + 0.52 * angle.sin());
            let tip = foot + out * 7.87 + side * lean;
            let top = if i % 3 == 1 { moss } else { COPPER * 0.83 };
            for sign in [-1., 1.] {
                let flank = side * sign;
                let shoulder = high - Vec3::Y * 2.8 + out * 0.67 + flank * 1.52;
                let root = foot + out * 6.63 + flank * 1.43;
                self.face(
                    [high, shoulder, root, bend],
                    flank + out,
                    [BARK, BARK, damp, top],
                    surface,
                );
                self.face([bend, root, tip, tip], out + flank, [top, damp, damp, damp], surface);
            }
        }
    }

    pub(super) fn bole(&mut self, foot: Vec3, top: Vec3, radius: f32, marked: bool) {
        let axis = top - foot;
        let direction = axis.normalize();
        let rotation = Quat::from_rotation_arc(Vec3::Y, direction);
        let end = if direction.y > 0.9 {
            SAP.lerp(Vec3::new(0.82, 0.92, 1.), self.snow * 0.78)
        } else {
            SAP
        };
        let surface = material_uv(0.85, 0.);
        if marked {
            self.roots(foot, radius, surface);
        }
        for i in 0..20 {
            let angle = i as f32 * TAU / 20.;
            let side = |a: f32| {
                let w = 1. + (a * 8.).sin() * 0.048 + (a * 3.).cos() * 0.06;
                rotation * radial(a) * (w * radius)
            };
            let a = side(angle);
            let b = side(angle + TAU / 20.);
            let foot_ring = |a: f32| foot + side(a) * (1.21 + 0.16 * (a * 4.).sin());
            if direction.y < 0.8 {
                self.face(
                    [foot, foot_ring(angle), foot_ring(angle + TAU / 20.), foot],
                    -direction,
                    [end * 0.65; 4],
                    surface,
                );
            }
            let p = foot + axis * 0.14;
            let color = BARK.lerp(COPPER, 0.49 + 0.41 * (angle * 7. + foot.x).cos());
            let seam = color * 0.68;
            let shoulder = top - direction * (radius * 0.18);
            // The axe strokes leave an uneven cut. Carry the split
            // through every ring and meet the bark on the same edge.
            let cut = |v: Vec3, t: f32| {
                let bite = if marked {
                    let split = 0.74 * (1. - v.x.abs()).max(0.);
                    (0.12 * v.z - 0.095 * v.x - split).max(-radius * 0.16) * t
                } else {
                    0.
                };
                top + v * t + direction * bite
            };
            self.face(
                [foot_ring(angle), foot_ring(angle + TAU / 20.), p + b, p + a],
                a + b,
                [BARK, BARK, color, seam],
                surface,
            );
            self.face(
                [p + a, p + b, shoulder + b * 0.96, shoulder + a * 0.96],
                a + b,
                [seam, color, color * 1.3, color],
                surface,
            );
            self.face(
                [
                    shoulder + a * 0.96,
                    shoulder + b * 0.96,
                    cut(b, 0.85),
                    cut(a, 0.85),
                ],
                a + b,
                [color, color, COPPER, COPPER],
                surface,
            );
            for (r, s, tint) in [
                (0., 0.23, end * 0.73),
                (0.23, 0.41, end),
                (0.41, 0.49, end * 0.59),
                (0.49, 0.68, end),
                (0.68, 0.74, end * 0.63),
                (0.74, 0.85, end),
            ] {
                self.face(
                    [cut(a, r), cut(b, r), cut(b, s), cut(a, s)],
                    direction,
                    [tint; 4],
                    surface,
                );
            }
            // A thin lifted curl catches the light on alternating bark
            // plates. It splits the longest shafts before the axe cuts.
            if marked && i % 3 != 1 {
                let anchor = (angle * 2.7 + top.y).sin() * 0.074;
                let limb = |h: f32, t: f32, lift: f32| {
                    p.lerp(shoulder, h) + a.lerp(b, t) * (1.01 - 0.04 * h + lift)
                };
                self.face(
                    [
                        limb(0.12 + anchor, 0.45, 0.),
                        limb(0.43, 0.67, 0.027),
                        limb(0.87 + anchor, 0.32, 0.),
                        limb(0.63, 0.38, 0.029),
                    ],
                    a + b,
                    [color, BARK, color * 1.14, COPPER],
                    surface,
                );
            }
            // Three axe scars on the marked timber, with a paler
            // lip on the top of each stroke.
            if marked && matches!(i, 3..=6 | 13..=16) {
                for h in [0.37, 0.49, 0.61] {
                    let q = foot + axis * (h + (i % 10) as f32 * 0.03);
                    self.face(
                        [
                            q + a,
                            q + b + axis * 0.03,
                            q + b + axis * 0.076,
                            q + a + axis * 0.046,
                        ],
                        a + b,
                        [COPPER, COPPER, HONEY, SAP],
                        ATLAS_PAINT_UV,
                    );
                }
            }
        }
    }
}
