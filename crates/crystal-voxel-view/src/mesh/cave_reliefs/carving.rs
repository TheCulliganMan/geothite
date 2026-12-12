//! Local coordinates are eight-pixel stone units. Negative Z is inside
//! the rock. Keep each outcrop within half a walking square of its face.
use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::Relief;
use crate::mesh::SurfaceMeshData;
use crate::mesh::cave_formations::face;

pub(super) struct Carving<'a> {
    pub out: &'a mut SurfaceMeshData,
    pub stone: Vec3,
    pub dust: Vec3,
    pub light: Vec3,
    pub phase: f32,
}

impl Carving<'_> {
    pub fn draw(&mut self, relief: Relief) {
        match relief {
            Relief::Shell => self.ammonite(),
            Relief::Organ => self.flowstone(),
            Relief::Seep | Relief::Cedar => self.roots(matches!(relief, Relief::Seep)),
            Relief::Flint | Relief::Granite | Relief::Fault | Relief::Copper => {
                self.columns(relief)
            }
            Relief::Geode => self.geode(),
            Relief::Fan => self.fan(),
        }
    }

    // Tapered hexagonal sections. For turns in the face plane the first
    // facet always points out of the rock, even through the spiral's centre.
    fn shaft(&mut self, a: Vec3, b: Vec3, bottom: f32, top: f32, color: Vec3) {
        let axis = (b - a).normalize();
        let tangent = axis.cross(Vec3::Z).normalize();
        let forward = tangent.cross(axis);
        let ring = |i: usize| {
            let (sin, cos) = (TAU * i as f32 / 6.).sin_cos();
            sin * tangent + cos * forward
        };
        for i in 0..6 {
            let u = ring(i);
            let v = ring(i + 1);
            let p = a + bottom * u;
            let q = a + bottom * v;
            let r = b + top * v;
            let s = b + top * u;
            face(self.out, [p, q, r], color);
            face(self.out, [p, r, s], color);
            face(self.out, [a, q, p], color * 0.85);
            face(self.out, [b, s, r], color * 1.28);
        }
    }

    fn ammonite(&mut self) {
        let center = Vec3::new(0.15, 2.46, 0.15);
        let shell = Vec3::new(0.94, 0.69, 0.39);
        let point = |i: usize| {
            let t = i as f32 / 32.;
            let (s, c) = (t * TAU * 1.68 + 0.45).sin_cos();
            let r = 0.105 * (t * 2.64).exp();
            (center + Vec3::new(c * r, s * r, 0.), r)
        };
        for i in 0..32 {
            let (a, small) = point(i);
            let (b, large) = point(i + 1);
            let bone = shell.lerp(self.dust, if i % 2 == 0 { 0.20 } else { 0.40 });
            self.shaft(a, b, small * 0.44, large * 0.39, bone);
            if i > 13 {
                let radial = a - center;
                let crest = a + Vec3::Z * (small * 0.34);
                self.shaft(
                    crest - radial * 0.35,
                    crest + radial * 0.34,
                    small * 0.039,
                    small * 0.064,
                    shell * 1.42,
                );
            }
        }
    }

    fn flowstone(&mut self) {
        // Overlapping ivory curtains hang from a common ledge. Their
        // scalloped lower edge leaves the floor and shaft approaches clear.
        for i in 0..9 {
            let x = (i as f32 - 4.) * 0.39;
            let wave = (i as f32 * 4.8 + self.phase).sin();
            let top = Vec3::new(x, 4.62, -0.08);
            let foot = Vec3::new(x * 0.93, 1.10 + wave * 0.56 + x.abs(), 0.33);
            let shoulder = top.lerp(foot, 0.41) + Vec3::Z * 0.16;
            let calcite = self
                .dust
                .lerp(Vec3::new(0.95, 0.69, 0.43), 0.34 + 0.25 * wave);
            self.shaft(top, shoulder, 0.33, 0.24, calcite * 0.72);
            self.shaft(shoulder, foot, 0.24, 0.047, calcite * 1.12);
        }
    }

    fn columns(&mut self, relief: Relief) {
        let cool = matches!(relief, Relief::Flint);
        let iron = matches!(relief, Relief::Copper | Relief::Fault);
        let pitch: f32 = if iron {
            0.66
        } else if cool {
            -0.42
        } else {
            0.
        };
        let count = if cool { 7 } else { 5 };
        let width = (3.93 - pitch.abs()) / count as f32;
        for i in 0..count {
            let x = (i as f32 - (count - 1) as f32 * 0.5) * width;
            let phase = self.phase + 2.39 * i as f32;
            let h = 3.50 + phase.cos() + (0.26 - 0.26 * x.abs());
            // The hexagonal foot is perpendicular to the shaft. On a
            // leaning column its downhill edge dips below the centre.
            let foot_height = if iron { 0.13 } else { 0.06 };
            let a = Vec3::new(x - 0.5 * pitch, foot_height, 0.);
            let b = Vec3::new(x + 0.5 * pitch, h, 0.12 + 0.10 * phase.sin());
            let stone = self.stone.lerp(self.dust, 0.12 + 0.09 * phase.sin());
            let radius = width * 0.566;
            let line = a.lerp(b, 0.50 + x * 0.11 + 0.035 * phase.cos());
            let band = match relief {
                Relief::Copper => Vec3::new(0.18, 0.65, 0.52),
                Relief::Fault => Vec3::new(0.87, 0.32, 0.12),
                Relief::Flint => Vec3::new(0.28, 0.69, 0.94),
                _ => self.dust * 0.58,
            };
            let seam = line + Vec3::Y * if iron { 0.19 } else { 0.065 };
            self.shaft(a, line, radius, radius, stone * 1.22);
            self.shaft(line, seam, radius * 1.05, radius * 1.05, band);
            self.shaft(seam, b, radius, radius * 0.89, stone);
            if cool {
                self.shaft(
                    b,
                    b + Vec3::new(-0.13, 0.60, -0.1),
                    radius * 0.89,
                    0.02,
                    band.lerp(Vec3::ONE, 0.32),
                );
            } else {
                let rim = if iron { self.dust } else { self.light * 0.71 };
                self.shaft(b, b + Vec3::Y * 0.10, radius * 0.89, radius * 0.79, rim);
            }
        }
    }

    fn roots(&mut self, seep: bool) {
        let bark = Vec3::new(0.26, 0.105, 0.048);
        let green = if seep {
            Vec3::new(0.13, 0.49, 0.29)
        } else {
            Vec3::new(0.27, 0.48, 0.09)
        };
        for i in 0..5 {
            let phase = i as f32 * 2.4 + self.phase;
            let x = (i as f32 - 2.) * 0.67;
            let top = Vec3::new(x * 0.6, 4.74, -0.13);
            let bend = Vec3::new(x + phase.sin() * 0.22, 3.35 + phase.cos() * 0.42, 0.41);
            let end = Vec3::new(x, 1.66 + phase.sin() * 0.86, 0.25);
            let wood = if seep { self.dust * 0.83 } else { bark };
            self.shaft(top, bend, 0.30, 0.14, wood);
            self.shaft(bend, end, 0.14, 0.024, wood * 1.32);
            for j in 1..=7 {
                let t = j as f32 * 0.10;
                let root = bend.lerp(end, t) + Vec3::Z * 0.08;
                let sign = if j % 2 == 0 { 1. } else { -1. };
                let length = 0.39 - 0.23 * t;
                let tip = root + Vec3::new(sign * length, 0.13 - t * 0.44, length);
                let tint = green * (1.32 - t) + self.light * t * 0.14;
                self.shaft(root, tip, 0.102, 0.012, tint);
            }
            if seep {
                let drop = end - Vec3::Y * 0.19;
                let glow = Vec3::new(0.24, 0.97, 0.87);
                self.shaft(end, drop, 0.019, 0.092, glow);
                self.shaft(drop, drop - Vec3::Y * 0.08, 0.092, 0.052, glow * 1.5);
            }
        }
    }

    fn geode(&mut self) {
        let center = Vec3::new(0., 2.56, 0.10);
        for i in 0..17 {
            let angle = TAU * i as f32 / 17.;
            let (s, c) = angle.sin_cos();
            let ray = Vec3::new(c, s, 0.);
            let tangent = Vec3::new(-s, c, 0.);
            let phase = (angle * 7. + self.phase).sin();
            let rim = center + ray * 1.69;
            let root = center + ray * 1.36 + Vec3::Z * 0.08;
            let tip = center + ray * (0.73 + phase * 0.23) + Vec3::Z * 0.53;
            self.shaft(
                rim - tangent * 0.33,
                rim + tangent * 0.33,
                0.24,
                0.25,
                self.dust,
            );
            self.shaft(rim, root, 0.31, 0.25, self.light * 0.65);
            self.shaft(
                root,
                tip,
                0.25,
                0.026,
                self.light * 1.17 + Vec3::splat(0.16),
            );
        }
    }

    fn fan(&mut self) {
        // The same seven rays as the brass basin furniture. Carved high
        // and flush on the wall, without the console's plinth or handles.
        let hub = Vec3::new(0., 1.36, 0.13);
        let gold = Vec3::new(0.98, 0.57, 0.11);
        for i in -3..=3 {
            let angle = 0.34 * i as f32;
            let (s, c) = angle.sin_cos();
            let ray = Vec3::new(s * 1.92, c * 2.43, 0.);
            self.shaft(hub, hub + ray, 0.08, 0.30, self.light * 0.36);
            let tip = hub + ray + Vec3::Z * 0.31;
            self.shaft(hub + Vec3::Z * 0.16, tip, 0.07, 0.112, gold);
            self.shaft(tip, tip + ray * 0.083, 0.112, 0.048, Vec3::splat(1.24));
        }
        self.shaft(hub - Vec3::X * 0.49, hub + Vec3::X * 0.49, 0.29, 0.29, gold);
    }
}
