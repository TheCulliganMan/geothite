//! Painted timber, grandstand, bunting and the sawdust oval. Static details
//! share one vertex-coloured mesh. Moving marks and score cards stay separate.
use crate::mesh::SurfaceMeshData;
use bevy::prelude::{Color, Mesh, Quat, Vec3};
use std::f32::consts::TAU;

pub(super) const BLUE: u32 = 0x133456;
pub(super) const RED: u32 = 0xc33b40;
pub(super) const GOLD: u32 = 0xffb931;
pub(super) const IVORY: u32 = 0xffefbe;
const BROWN: u32 = 0x834531;
const WOOD: u32 = 0xc5703c;
const AQUA: u32 = 0x208c89;
const PAINT: [u32; 6] = [RED, IVORY, AQUA, GOLD, 0x4e5290, 0x9d3555];

#[derive(Default)]
struct Batch(SurfaceMeshData);

impl Batch {
    fn face(&mut self, p: [Vec3; 4], ink: u32) {
        let rgb = Color::srgb_u8((ink >> 16) as u8, (ink >> 8) as u8, ink as u8).to_linear();
        let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let at = self.0.positions.len() as u32;
        for v in p {
            self.0.positions.push(v.to_array());
            self.0.normals.push(normal.to_array());
            self.0.colors.push([rgb.red, rgb.green, rgb.blue, 1.]);
            self.0.uvs.push([0., 0.]);
        }
        self.0
            .indices
            .extend([at, at + 1, at + 2, at, at + 2, at + 3]);
    }
    fn beam(&mut self, center: Vec3, size: Vec3, q: Quat, ink: u32) {
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| q * (size * v * 0.5));
        for (a, b, c) in [(x, y, z), (y, z, x), (z, x, y)] {
            for s in [1., -1.] {
                let p = center + a * s;
                self.face(
                    [p - b * s - c, p + b * s - c, p + b * s + c, p - b * s + c],
                    ink,
                );
            }
        }
    }
    fn block(&mut self, p: [f32; 3], size: [f32; 3], ink: u32) {
        self.beam(Vec3::from(p), Vec3::from(size), Quat::IDENTITY, ink);
    }
    fn globe(&mut self, p: [f32; 3], size: [f32; 3], ink: u32) {
        let point = |a: f32, b: f32| {
            Vec3::from(p)
                + Vec3::from(size) * Vec3::new(a.sin() * b.cos(), b.sin(), a.cos() * b.cos())
        };
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            for j in -2..2 {
                let b = j as f32 * TAU / 8.;
                let d = TAU / 8.;
                self.face(
                    [
                        point(a, b),
                        point(a + d, b),
                        point(a + d, b + d),
                        point(a, b + d),
                    ],
                    ink,
                );
            }
        }
    }
    fn letter(&mut self, bits: [u8; 7], p: [f32; 3], pitch: f32, ink: u32) {
        for (y, row) in bits.into_iter().enumerate() {
            for x in 0..5 {
                if row & (16 >> x) != 0 {
                    self.block(
                        [p[0] + pitch * x as f32, p[1] - pitch * y as f32, p[2]],
                        [pitch * 1.01, pitch * 1.01, 0.025],
                        ink,
                    );
                }
            }
        }
    }
}

pub(super) fn oval(glyph: fn(char) -> [u8; 7]) -> Mesh {
    let mut b = Batch::default();
    b.block([0., -0.12, 0.], [42., 0.2, 30.], 0x87aa68);
    let rim = |a: f32| Vec3::new(7.8 * a.sin(), 0., 5.4 * a.cos());
    for i in 0..64 {
        let a = i as f32 * TAU / 64.;
        let p = rim(a);
        let q = rim(a + TAU / 64.);
        b.face([Vec3::ZERO, p, q, Vec3::ZERO], 0xe3ad66);
        let d = q - p;
        let rot = Quat::from_rotation_y(-d.z.atan2(d.x));
        for h in [0.24, 0.58, 0.94] {
            b.beam(
                (p + q) * 0.5 + Vec3::Y * h,
                Vec3::new(d.length() + 0.02, 0.135, 0.09),
                rot,
                if h > 0.8 { RED } else { IVORY },
            );
        }
        if i % 2 == 0 {
            b.beam(p + Vec3::Y * 0.54, Vec3::new(0.15, 1.08, 0.16), rot, IVORY);
            b.beam(p + Vec3::Y * 1.1, Vec3::new(0.18, 0.09, 0.18), rot, GOLD);
        }
        let x = p * 0.91;
        let y = q * 0.91;
        b.face(
            [
                x + Vec3::Y * 0.005,
                y + Vec3::Y * 0.005,
                y * 0.992 + Vec3::Y * 0.005,
                x * 0.992 + Vec3::Y * 0.005,
            ],
            IVORY,
        );
    }
    for i in 1..1600 {
        let x = (i * 731 % 1601) as f32 / 106. - 7.55;
        let z = (i * 547 % 1597) as f32 / 156. - 5.1;
        if x * x / 56. + z * z / 25. < 1. {
            b.beam(
                Vec3::new(x, 0.008, z),
                Vec3::new(0.029 + 0.009 * (i % 8) as f32, 0.005, 0.018),
                Quat::from_rotation_y(i as f32 * 0.7),
                [0xeaba76, 0xd59b58, 0xf1bf76][i % 3],
            );
        }
    }
    // Four numbered entry gates.
    for (i, x) in [-5.9_f32, -3.8, 3.8, 5.9].into_iter().enumerate() {
        let z = -5.4 * (1. - (x / 7.8).powi(2)).sqrt();
        for side in [-1., 1.] {
            b.block([x + side * 0.78, 1.12, z], [0.12, 2.24, 0.12], BROWN);
            b.globe([x + side * 0.78, 2.29, z], [0.11; 3], GOLD);
        }
        b.block([x, 2., z], [1.65, 0.57, 0.14], BLUE);
        b.letter(
            glyph(['1', '2', '3', '4'][i]),
            [x - 0.104, 2.16, z + 0.08],
            0.052,
            IVORY,
        );
    }
    for n in 0..4 {
        let z = -6.6 - n as f32 * 0.86;
        let h = 0.5 + n as f32 * 0.56;
        b.block(
            [0., h - 0.19, z],
            [28., 0.37, 0.95],
            if n % 2 == 0 { BROWN } else { WOOD },
        );
        for i in 0..35 {
            let x = -13.6 + i as f32 * 0.8;
            let k = (i * 31 + n * 61 + i * n * 19) % 97;
            let y = h + 0.76 + (k % 5) as f32 * 0.04;
            let face = [0xffc586, 0xac633d, 0xe59057, 0x753f36][k % 4];
            b.globe([x, y - 0.46, z], [0.28, 0.38, 0.19], PAINT[k % 6]);
            b.globe([x, y, z], [0.212, 0.239, 0.207], face);
            b.globe(
                [x, y + 0.11, z - 0.035],
                [0.235, 0.18, 0.23],
                [BLUE, BROWN, 0x512e37, 0xbe692b, 0x423542][k % 5],
            );
            for side in [-1., 1.] {
                b.block(
                    [x + side * 0.085, y, z + 0.197],
                    [0.039, 0.061, 0.026],
                    BLUE,
                );
            }
            if k % 3 == 0 {
                b.block(
                    [x, y + 0.13, z + 0.12],
                    [0.48, 0.055, 0.36],
                    PAINT[(k + 2) % 6],
                );
            }
        }
    }
    for i in -16..=16 {
        let x = i as f32 * 0.88;
        let ink = if i % 2 == 0 { RED } else { IVORY };
        b.beam(
            Vec3::new(x, 4.56, -8.),
            Vec3::new(0.89, 0.17, 5.8),
            Quat::from_rotation_x(0.19),
            ink,
        );
        b.block([x, 3.82, -5.23], [0.89, 0.4, 0.12], ink);
        b.globe([x, 3.64, -5.23], [0.44, 0.16, 0.066], ink);
        if i % 5 == 0 {
            b.block([x, 2.06, -5.49], [0.12, 4.12, 0.12], BROWN);
        }
    }
    for i in -26..=26 {
        let x = i as f32 * 0.49;
        let y = 3.12 + 0.52 * (x * 0.71).cos();
        b.block([x, y, -4.99], [0.53, 0.035, 0.04], BLUE);
        b.globe([x, y - 0.055, -4.92], [0.066; 3], 0xfff093);
        let p = Vec3::new(x, y - 0.08, -4.99);
        b.face(
            [
                p - Vec3::X * 0.2,
                p - Vec3::Y * 0.42,
                p + Vec3::X * 0.2,
                p + Vec3::X * 0.2,
            ],
            PAINT[(i + 26) as usize % 6],
        );
    }
    b.block([0., 3.05, -4.75], [6.82, 0.98, 0.12], GOLD);
    b.block([0., 3.05, -4.67], [6.68, 0.85, 0.08], BLUE);
    for (i, ch) in "MN STATE FAIR".chars().enumerate() {
        b.letter(
            glyph(ch),
            [-3.04 + 0.48 * i as f32, 3.29, -4.61],
            0.08,
            IVORY,
        );
    }
    for x in [-3.13, 3.13] {
        b.globe([x, 3.05, -4.55], [0.078; 3], GOLD);
    }
    // Three judges and a long cloth-covered rail.
    b.block([0., 0.57, -3.49], [4.64, 1.14, 0.66], BLUE);
    b.block([0., 1.15, -3.49], [4.77, 0.11, 0.74], IVORY);
    for x in [-1.48, 0., 1.48] {
        b.block([x, 0.65, -3.14], [1.22, 0.72, 0.06], RED);
        b.globe([x, 0.73, -3.08], [0.25, 0.25, 0.065], GOLD);
        b.globe([x, 0.73, -3.02], [0.15, 0.15, 0.04], IVORY);
    }
    b.0.into_mesh()
}

// The pleats are folded surfaces. Two forked satin streamers attach behind
// the rosette, so the badge and the full-size awards share their silhouettes.
fn ribbon(b: &mut Batch, kind: usize, glyph: fn(char) -> [u8; 7]) {
    let (velvet, satin, light) = match kind {
        4 | 5 => (0x143891, 0x2455e2, 0x71acff),
        31 => (0x981337, 0xd02845, 0xff7662),
        32 => (0xc0abd1, 0xfff4dd, 0xffffff),
        _ => (0x491478, 0x8528cf, 0xc18bff),
    };
    for s in [-1., 1.] {
        let tail =
            |x: f32, y: f32| Vec3::new(x + s * (0.11 - y * 0.115), y, 0.005 * (y * 12.).sin());
        for panel in 0..6 {
            let x = -0.137 + panel as f32 * 0.0456;
            let d = x + 0.0456;
            let y = |v: f32| -0.95 - v.abs() * 0.89;
            b.face(
                [tail(x, y(x)), tail(d, y(d)), tail(d, -0.1), tail(x, -0.1)],
                [velvet, light, satin, satin, velvet, satin][panel],
            );
        }
        for x in [-0.107, 0.107] {
            b.beam(
                tail(x, -0.696) + Vec3::Z * 0.016,
                Vec3::new(0.012, 0.56, 0.009),
                Quat::from_rotation_z(s * 0.115),
                if kind == 32 { velvet } else { GOLD },
            );
        }
        for (i, ch) in (if s < 0. { "STATE" } else { "FAIR" }).chars().enumerate() {
            let y = -0.47 - i as f32 * 0.09;
            let p = tail(-0.023, y);
            b.letter(
                glyph(ch),
                [p.x, y, 0.024],
                0.0115,
                if kind == 32 { velvet } else { IVORY },
            );
        }
    }
    let at = |a: f32, r: f32, z: f32| Vec3::new(a.cos() * r, a.sin() * r, z);
    for (layer, (radius, depth)) in [(0.445, 0.045), (0.351, 0.104)].into_iter().enumerate() {
        if layer > 0 && matches!(kind, 4 | 6 | 31 | 32) {
            break;
        }
        for i in 0..48 {
            let a = (i as f32 + 0.5 * layer as f32) * TAU / 48.;
            let d = a + TAU / 48.;
            let (z1, z2) = if i % 2 == 0 { (0., 0.048) } else { (0.048, 0.) };
            b.face(
                [
                    at(a, 0.152, depth),
                    at(a, radius + z1 * 0.4, depth + z1),
                    at(d, radius + z2 * 0.4, depth + z2),
                    at(d, 0.152, depth),
                ],
                match (layer, i % 2) {
                    (0, 0) => velvet,
                    (1, 1) => light,
                    _ => satin,
                },
            );
        }
    }
    for i in 0..48 {
        let a = i as f32 * TAU / 48.;
        let d = a + TAU / 48.;
        for (r, z, color) in [
            (0.224, 0.158, GOLD),
            (0.199, 0.165, IVORY),
            (0.178, 0.171, velvet),
        ] {
            let center = Vec3::Z * z;
            b.face([center, at(a, r, z), at(d, r, z), center], color);
        }
        if kind == 8 && i % 2 == 0 {
            b.globe(at(a, 0.365, 0.136).to_array(), [0.016; 3], GOLD);
        }
    }
    for (i, ch) in "MN".chars().enumerate() {
        b.letter(
            glyph(ch),
            [-0.11 + i as f32 * 0.132, 0.043, 0.184],
            0.022,
            IVORY,
        );
    }
    for n in 0..8 {
        let a = n as f32 * TAU / 8.;
        b.beam(
            Vec3::new(0., 0.105, 0.19),
            Vec3::new(0.011, if n % 2 == 0 { 0.083 } else { 0.049 }, 0.014),
            Quat::from_rotation_z(a),
            GOLD,
        );
    }
}

pub(super) fn prop(kind: usize, glyph: fn(char) -> [u8; 7]) -> Mesh {
    let mut b = Batch::default();
    match kind {
        0 => {
            // target
            b.globe([0., 0.024, 0.], [0.56, 0.016, 0.56], BLUE);
            for n in 0..12 {
                let a = n as f32 * TAU / 12.;
                b.block(
                    [0.42 * a.sin(), 0.035, 0.42 * a.cos()],
                    [0.18, 0.05, 0.18],
                    GOLD,
                );
            }
            b.globe([0., 0.11, 0.], [0.24, 0.07, 0.24], 0xffdf3b);
        }
        1 => {
            for i in 0..8 {
                let r = 0.59 - i as f32 * 0.06;
                b.block(
                    [0., 0.06 + i as f32 * 0.12, 0.],
                    [r, 0.12, r],
                    if matches!(i, 3 | 4) { IVORY } else { 0xe94718 },
                );
            }
        }
        2 => {
            b.block([0., 0.3, 0.], [3.7, 0.6, 2.2], BLUE);
            b.block([0., 0.58, 0.], [3.82, 0.09, 2.3], GOLD);
            b.letter(glyph('1'), [-0.115, 0.46, 1.12], 0.056, IVORY);
            for n in 0..22 {
                let x = -1.79 + n as f32 * 0.17;
                if x.abs() > 0.32 {
                    b.globe([x, 0.24, 1.14], [0.1; 3], PAINT[n % 6]);
                }
            }
        }
        3 => b.globe([0., 0., 0.], [1., 0.006, 0.64], 0xb67e46),
        4..=8 | 31 | 32 => ribbon(&mut b, kind, glyph),
        9..=19 => {
            b.block([0., 0., -0.016], [0.67, 0.58, 0.045], GOLD);
            b.block([0., 0., 0.], [0.58, 0.49, 0.05], IVORY);
            let text = (kind - 9).to_string();
            for (i, ch) in text.chars().enumerate() {
                b.letter(
                    glyph(ch),
                    [
                        -0.092 - (text.len() - 1) as f32 * 0.126 + i as f32 * 0.25,
                        0.13,
                        0.036,
                    ],
                    0.044,
                    BLUE,
                );
            }
        }
        20 => {
            b.globe([0., 0., 0.], [1.; 3], GOLD);
            b.globe([0.5, 0.55, 0.], [0.67; 3], IVORY);
        }
        21 => b.globe([0., 0., 0.], [1.; 3], 0x35bef4),
        22 => b.globe([0., 0., 0.], [1.; 3], 0xf3542a),
        23 => b.globe([0., 0., 0.], [1.; 3], IVORY),
        24 => b.block([0., 0., 0.], [1., 1., 1.], 0xaa5deb),
        25 => b.block([0., 0., 0.], [1., 1., 1.], IVORY),
        26 => {
            b.block([0., 0.55, 0.], [0.075, 1.19, 0.06], BROWN);
            b.block([0., 0.065, 0.], [0.59, 0.13, 0.42], BLUE);
            b.block([0., 0.129, 0.], [0.55, 0.028, 0.37], GOLD);
        }
        27 => b.globe([0., 0., 0.], [1., 0.022, 0.72], 0x428eac),
        28 => {
            // Chalk dashes through the two lobes. The gold marker is the active call.
            let point = |a: f32| Vec3::new(4.68 * a.sin(), 0.014, 2.34 * (2. * a).sin());
            for n in 0..80 {
                let a = n as f32 * TAU / 80.;
                let p = point(a);
                let q = point(a + 0.044);
                b.beam(
                    (p + q) * 0.5,
                    Vec3::new((q - p).length(), 0.005, 0.067),
                    Quat::from_rotation_y(-(q.z - p.z).atan2(q.x - p.x)),
                    IVORY,
                );
            }
        }
        _ => {
            b.block([0., 0., 0.], [0.022, 0.62, 0.025], BROWN);
            b.block(
                [0.18, 0.19, 0.],
                [0.36, 0.23, 0.042],
                if kind == 29 { RED } else { AQUA },
            );
            b.globe([0.18, 0.19, 0.031], [0.069, 0.069, 0.021], IVORY);
        }
    }
    b.0.into_mesh()
}
