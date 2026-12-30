//! Pines shaped by the west wind. Low branches are bare on the exposed
//! side. A broken tree has a snapped leader and a split above the fork.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::{Model, Paint, shade};

const BARK: Paint = [0.166, 0.067, 0.031];
const SILVER: Paint = [0.39, 0.305, 0.225];
const DARK: Paint = [0.013, 0.079, 0.069];
const GREEN: Paint = [0.041, 0.186, 0.108];
const SNOW: Paint = [0.81, 0.907, 0.98];

fn radial(angle: f32) -> Vec3 {
    Vec3::new(angle.cos(), 0., angle.sin())
}

impl Model<'_> {
    pub(super) fn lake_pine(&mut self, root: Vec3, phase: f32, snag: bool) {
        let (s, c) = phase.sin_cos();
        let wind = radial(0.43 * s - 0.15);
        let height = if snag { 3.35 + s } else { 7.13 + c * 0.82 };
        let bark = if snag { SILVER } else { BARK };
        let pole = |t: f32| {
            root + Vec3::Y * t * height
                + wind * (0.74 * t + 0.28 * t * t)
                + radial(phase + t * 6.) * (0.16 * (9. * t).sin())
        };
        let mut joint = root - Vec3::Y * 0.24;
        for i in 0..11 {
            let t = (i + 1) as f32 / 11.;
            let next = pole(t);
            let width = 0.143 - t * if snag { 0.073 } else { 0.117 };
            let step = (next - joint).normalize();
            self.stave(
                (joint - step * 0.053).to_array(),
                (next + step * 0.028).to_array(),
                [width + 0.014, width],
                shade(bark, 1. + (t * 15.).sin() * 0.12),
            );
            joint = next;
        }
        for i in 0..6 {
            let heading = radial(phase + i as f32 * 2.4);
            let knee = root + heading * 0.35 + Vec3::Y * 0.14;
            let tip = root + heading * (0.85 + 0.21 * heading.x) - Vec3::Y * 0.21;
            self.stave(
                pole(0.058).to_array(),
                knee.to_array(),
                [0.093, 0.064],
                bark,
            );
            self.stave(
                knee.to_array(),
                tip.to_array(),
                [0.073, 0.014],
                shade(bark, 0.81),
            );
        }
        if snag {
            for j in 0..3 {
                let tilt = radial(phase + j as f32 * 2.);
                self.stave(
                    (joint - Vec3::Y * 0.083 + tilt * 0.047).to_array(),
                    (joint + Vec3::Y * (0.11 + 0.093 * j as f32) + tilt * 0.084).to_array(),
                    [0.034, 0.006],
                    shade(SILVER, 1.36),
                );
            }
        }

        let count = if snag { 7 } else { 18 };
        for i in 0..count {
            let tilt = phase + i as f32 * 2.399;
            let t = 0.21 + 0.75 * (i as f32 / count as f32);
            let r = radial(tilt);
            let leaf = !snag && t > 0.368 && (r.dot(wind) > -0.44 || t > 0.63);
            let width = if leaf { 1.25 } else { 0.70 };
            let span = width * (1. + 0.34 * r.dot(wind)) * (1.09 - 0.56 * t * t);
            let base = pole(t);
            let step = 0.16 * (tilt * 3.1).cos();
            let elbow = base + r * span * 0.52 + Vec3::Y * step;
            let end = base + r * span + wind * 0.17 + Vec3::Y * (0.23 + step);
            self.stave(
                base.to_array(),
                elbow.to_array(),
                [0.062, 0.037],
                shade(bark, 0.77),
            );
            self.stave(elbow.to_array(), end.to_array(), [0.042, 0.016], bark);
            let fork = elbow + radial(tilt + 0.69) * (span * 0.46) + Vec3::Y * 0.31;
            self.stave(elbow.to_array(), fork.to_array(), [0.029, 0.011], bark);
            if leaf {
                let ink = shade(GREEN, 0.61 + 0.58 * t + 0.12 * tilt.cos());
                self.needles(end, tilt, 0.69 - 0.13 * t, ink);
                self.needles(fork, tilt + 0.63, 0.44, shade(ink, 1.13));
                self.needles(elbow, tilt - 0.44, 0.56, shade(ink, 0.83));
            }
        }
        if !snag {
            self.needles(joint, phase, 0.61, shade(GREEN, 1.27));
            self.needles(
                joint + Vec3::Y * 0.30,
                phase + 1.1,
                0.46,
                shade(GREEN, 1.36),
            );
        }
    }

    // Overlapping flattened sprays. Drooping tips and the raised center
    // give each branch a dark underside even against a bright open sky.
    pub(super) fn needles(&mut self, at: Vec3, angle: f32, size: f32, color: Paint) {
        let tip = at + Vec3::Y * size * 0.73 + radial(angle) * size * 0.29;
        let axis = radial(angle);
        let ring = |i: usize| {
            let a = TAU * i as f32 / 9.;
            let d = radial(a + angle);
            let spread = 1. + 0.26 * a.cos() + 0.14 * (a * 3. + angle).sin();
            let outside = d * spread + Vec3::Y * (0.09 * (a * 4.).sin() - 0.05);
            let edge = at + outside * size;
            let elbow = edge.lerp(tip, 0.43) + Vec3::Y * size * 0.19;
            [edge, elbow]
        };
        let heart = at - Vec3::Y * size * 0.21;
        for i in 0..9 {
            let [a, b] = ring(i);
            let [c, d] = ring((i + 1) % 9);
            let v = 0.93 + 0.12 * (i as f32 * 4. + angle).sin();
            let drop = (a + c) * 0.5 - Vec3::Y * size * 0.23 + axis * size * 0.08;
            self.face([a, drop, heart, heart], DARK);
            self.face([drop, c, heart, heart], DARK);
            self.face([a, b, d, c], shade(color, v * 0.80));
            self.face([a, c, drop, drop], shade(color, v * 0.71));
            let top = if self.snow { SNOW } else { color };
            self.face([b, tip, d, d], shade(top, v * 1.17));
        }
    }
}
