//! Rigid accessories in the same bind-space units and sRGB swatches as
//! the Northstar people. All tools are built once per design.

use std::f32::consts::TAU;

use bevy::math::{Vec3, vec3 as v};

use super::placement::{Piece, ROD_TIP, SPOUT};
use crate::mesh::SurfaceMeshData;
use crate::northstar_people::Figure;

const INK: u32 = 0x183043;
const BRASS: u32 = 0xffbc3c;
const CREAM: u32 = 0xffefbb;
const SKY: u32 = 0x75deef;
const LAKE: u32 = 0x2267b0;
const TEAL: u32 = 0x0f9990;
const PINE: u32 = 0x218653;
const APPLE: u32 = 0xef3831;
const BERRY: u32 = 0xa01d55;
const OAK: u32 = 0xb06532;
const HONEY: u32 = 0xe79d48;
const BARK: u32 = 0x643625;

pub(super) fn build(piece: Piece) -> SurfaceMeshData {
    let mut m = Figure::default();
    match piece {
        Piece::Pennant(color) => {
            m.line(0, OAK, v(0., -0.19, 0.), v(0., 0.71, 0.), 0.035);
            m.oval(0, BRASS, v(0., 0.725, 0.), Vec3::splat(0.064));
            // Folded ribbons taper away from the hoist.
            for i in 0..9 {
                let t = i as f32 / 9.;
                let centre = v(-0.034 - t * 0.56, 0.494 + 0.058 * t, 0.053 * (5. * t).sin());
                m.block(
                    0,
                    if i == 0 || i == 4 { CREAM } else { color },
                    centre,
                    v(0.044, 0.182 * (1. - t), 0.025),
                );
            }
        }
        Piece::Balloon => {
            m.line(0, CREAM, Vec3::ZERO, v(0., 1.52, 0.), 0.016);
            m.taper(0, BERRY, v(0., 1.40, 0.), v(0., 1.52, 0.), 0.084, 0.029);
            m.oval(0, APPLE, v(0., 1.9, 0.), v(0.364, 0.44, 0.363));
            m.oval(0, CREAM, v(-0.141, 2.083, 0.28), v(0.068, 0.109, 0.04));
        }
        Piece::Foldout => {
            for i in -1..=1 {
                let x = i as f32 * 0.189;
                let p = v(x, 0.02, 0.10 + x.abs() * 0.28);
                m.block(
                    0,
                    if i == 0 { CREAM } else { 0xf2ca76 },
                    p,
                    v(0.099, 0.21, 0.032),
                );
                m.block(0, PINE, p + v(0.012, 0.102, 0.036), v(0.06, 0.066, 0.016));
                m.line(
                    0,
                    LAKE,
                    p + v(-0.08, -0.117, 0.04),
                    p + v(0.08, 0.043, 0.04),
                    0.024,
                );
            }
        }
        Piece::Basket | Piece::Creel => basket(&mut m, piece),
        Piece::Loaf => {
            m.oval(0, HONEY, v(0., 0.112, 0.), v(0.32, 0.172, 0.168));
            for i in -1..=1 {
                let x = i as f32 * 0.127;
                m.line(
                    0,
                    CREAM,
                    v(x - 0.034, 0.244, -0.082),
                    v(x + 0.034, 0.244, 0.082),
                    0.027,
                );
            }
        }
        Piece::Cookie => {
            m.line(0, HONEY, v(0., 0.143, 0.031), v(0., 0.143, 0.113), 0.209);
            for (x, y) in [
                (-0.11, 0.16),
                (0.044, 0.226),
                (0.087, 0.098),
                (-0.021, 0.052),
            ] {
                m.oval(0, BARK, v(x, y, 0.11), Vec3::splat(0.039));
            }
        }
        Piece::Pretzel => {
            for sign in [-1., 1.] {
                m.hoop(0, HONEY, v(sign * 0.134, 0.204, 0.), 0.145, 0.136, 0.055);
                m.line(
                    0,
                    HONEY,
                    v(-sign * 0.213, 0.106, 0.),
                    v(sign * 0.038, 0.0, 0.),
                    0.054,
                );
                m.line(
                    0,
                    OAK,
                    v(-sign * 0.132, 0.042, 0.069),
                    v(sign * 0.112, 0.19, 0.04),
                    0.041,
                );
                for i in 1..=3 {
                    let angle = i as f32 * 0.75;
                    m.oval(
                        0,
                        CREAM,
                        v(
                            sign * (0.134 + angle.cos() * 0.145),
                            0.204 + angle.sin() * 0.136,
                            0.051,
                        ),
                        Vec3::splat(0.02),
                    );
                }
            }
        }
        Piece::Rope => {
            for i in -1..=1 {
                m.hoop(
                    0,
                    HONEY,
                    v(0., -0.157, i as f32 * 0.074),
                    0.191,
                    0.232,
                    0.047,
                );
            }
            m.block(0, LAKE, v(0., -0.382, 0.), v(0.084, 0.065, 0.139));
            m.line(0, OAK, v(0., -0.382, 0.), v(0.112, -0.567, 0.), 0.039);
        }
        Piece::Curds | Piece::Berries => {
            m.taper(0, APPLE, v(0., -0.027, 0.), v(0., 0.20, 0.), 0.098, 0.195);
            m.line(0, CREAM, v(0., 0.147, 0.), v(0., 0.184, 0.), 0.197);
            for i in 0..6 {
                let a = TAU * i as f32 / 6.;
                m.oval(
                    0,
                    if piece == Piece::Curds {
                        BRASS
                    } else if i % 2 == 0 {
                        BERRY
                    } else {
                        LAKE
                    },
                    v(0.103 * a.cos(), 0.223, 0.103 * a.sin()),
                    Vec3::splat(0.084),
                );
            }
        }
        Piece::Pot | Piece::Posy => flowers(&mut m, piece),
        Piece::Can => {
            m.line(0, TEAL, v(0., -0.45, 0.), v(0., -0.16, 0.), 0.222);
            m.line(0, SKY, v(0., -0.18, 0.), v(0., -0.13, 0.), 0.234);
            m.hoop(0, INK, v(0., -0.146, 0.), 0.185, 0.156, 0.028);
            m.taper(0, TEAL, v(0.13, -0.31, 0.), SPOUT, 0.106, 0.04);
            m.taper(0, BRASS, SPOUT - Vec3::X * 0.085, SPOUT, 0.048, 0.095);
        }
        Piece::Drops => {
            for i in 0..4 {
                m.oval(
                    0,
                    SKY,
                    v((i as f32 - 1.5) * 0.016, 0.16 + i as f32 * 0.224, 0.),
                    v(0.031, 0.076, 0.028),
                );
            }
        }
        Piece::Pad => {
            let p = v(-0.27, 0., 0.);
            m.block(0, INK, p, v(0.357, 0.264, 0.047));
            for sign in [-1., 1.] {
                let z = sign * 0.055;
                m.block(0, CREAM, p + Vec3::Z * z, v(0.321, 0.219, 0.016));
            }
            for i in -2..=2 {
                let x = i as f32 * 0.125;
                m.line(
                    0,
                    BRASS,
                    v(p.x + x, 0.241, -0.069),
                    v(p.x + x, 0.241, 0.069),
                    0.019,
                );
            }
            for i in 0..3 {
                let x = -0.52 + i as f32 * 0.151;
                let peak = v(x + 0.107, 0.044 + i as f32 * 0.039, 0.081);
                m.line(0, TEAL, v(x, -0.086, 0.081), peak, 0.022);
                m.line(0, TEAL, peak, v(x + 0.214, -0.086, 0.081), 0.022);
            }
        }
        Piece::Pencil => {
            m.line(
                0,
                BRASS,
                v(-0.21, 0.144, -0.08),
                v(0.16, -0.045, 0.071),
                0.044,
            );
            m.taper(
                0,
                INK,
                v(0.15, -0.04, 0.068),
                v(0.243, -0.084, 0.096),
                0.042,
                0.009,
            );
            m.oval(0, APPLE, v(-0.213, 0.144, -0.08), Vec3::splat(0.054));
        }
        Piece::Cocoa | Piece::RootBeer => {
            let soda = piece == Piece::RootBeer;
            let h = if soda { 0.215 } else { 0.157 };
            let paint = if soda { OAK } else { APPLE };
            m.line(0, paint, v(0., -h, 0.), v(0., h, 0.), 0.193);
            m.line(0, CREAM, v(0., h - 0.036, 0.), v(0., h, 0.), 0.203);
            m.line(0, BARK, v(0., h, 0.), v(0., h + 0.007, 0.), 0.157);
            m.hoop(0, paint, v(0.194, 0., 0.), 0.112, 0.10, 0.037);
            for x in [-0.08, 0.0, 0.08] {
                m.oval(
                    0,
                    CREAM,
                    v(x, h + 0.023, x * 0.37),
                    Vec3::splat(if soda { 0.097 } else { 0.041 }),
                );
            }
        }
        Piece::Rod => {
            m.line(0, BARK, v(0., -0.243, 0.), v(0., 0.205, 0.), 0.054);
            m.taper(0, HONEY, v(0., 0.20, 0.), ROD_TIP, 0.04, 0.015);
            m.line(0, INK, v(0., 0.129, 0.062), v(0.12, 0.129, 0.062), 0.102);
            m.line(
                0,
                BRASS,
                v(0.12, 0.129, 0.062),
                v(0.16, 0.129, 0.062),
                0.074,
            );
            for t in [0.35, 0.65, 0.95] {
                m.hoop(0, INK, ROD_TIP * t + Vec3::X * 0.043, 0.043, 0.041, 0.011);
            }
        }
        Piece::Line => {
            m.line(0, CREAM, Vec3::ZERO, v(0., -1.085, 0.), 0.011);
            m.oval(0, APPLE, v(0., -1.064, 0.), v(0.071, 0.129, 0.071));
            m.line(0, CREAM, v(0., -1.087, 0.), v(0., -1.041, 0.), 0.074);
        }
        Piece::Glasses => {
            m.block(0, BARK, v(0., 0., 0.11), v(0.134, 0.066, 0.134));
            for x in [-0.18, 0.18] {
                m.taper(0, INK, v(x, 0., -0.132), v(x, 0., 0.323), 0.111, 0.156);
                m.line(0, BRASS, v(x, 0., 0.245), v(x, 0., 0.304), 0.166);
                m.line(0, LAKE, v(x, 0., 0.324), v(x, 0., 0.352), 0.13);
                m.oval(0, SKY, v(x - 0.037, 0.046, 0.353), Vec3::splat(0.043));
            }
        }
        Piece::Books | Piece::Timber | Piece::Granite | Piece::Corn | Piece::Apples => {
            cargo(&mut m, piece)
        }
    }
    SurfaceMeshData {
        uvs: vec![[0.; 2]; m.positions.len()],
        positions: m.positions,
        normals: m.normals,
        colors: m.colors,
        indices: m.indices,
        ..Default::default()
    }
}

fn basket(m: &mut Figure, piece: Piece) {
    m.hoop(0, BARK, v(0., -0.165, 0.), 0.23, 0.202, 0.033);
    m.taper(0, OAK, v(0., -0.421, 0.), v(0., -0.172, 0.), 0.176, 0.255);
    for i in 0..3 {
        let t = i as f32 / 3.;
        let p = v(0., -0.37 + t * 0.254, 0.);
        m.line(0, HONEY, p, p + Vec3::Y * 0.032, 0.209 + t * 0.071);
    }
    if piece == Piece::Creel {
        m.line(0, PINE, v(0., -0.206, 0.), v(0., -0.15, 0.), 0.269);
        m.block(0, BRASS, v(0., -0.213, 0.252), v(0.054, 0.073, 0.028));
    } else {
        for i in 0..6 {
            let a = i as f32 * TAU / 6.;
            m.oval(
                0,
                if i % 2 == 0 { APPLE } else { BERRY },
                v(0.15 * a.cos(), -0.143, 0.15 * a.sin()),
                Vec3::splat(0.084),
            );
        }
    }
}

fn flowers(m: &mut Figure, piece: Piece) {
    if piece == Piece::Pot {
        m.taper(
            0,
            0xde6434,
            v(0., -0.194, 0.),
            v(0., 0.097, 0.),
            0.149,
            0.205,
        );
        m.line(0, HONEY, v(0., 0.063, 0.), v(0., 0.13, 0.), 0.223);
        m.line(0, BARK, v(0., 0.126, 0.), v(0., 0.134, 0.), 0.183);
    }
    for (i, color) in [BERRY, BRASS, 0xf485ae].into_iter().enumerate() {
        let x = i as f32 - 1.;
        let p = v(x * 0.131, 0.438 - x.abs() * 0.096, x * 0.092);
        m.line(0, PINE, Vec3::ZERO, p, 0.021);
        for k in 0..5 {
            let a = TAU * k as f32 / 5.;
            m.oval(
                0,
                color,
                p + v(a.cos() * 0.076, a.sin() * 0.076, 0.),
                v(0.056, 0.055, 0.043),
            );
        }
        m.oval(0, CREAM, p + Vec3::Z * 0.04, Vec3::splat(0.054));
    }
}

fn cargo(m: &mut Figure, piece: Piece) {
    if piece == Piece::Books {
        for (i, cover) in [LAKE, BERRY, PINE].into_iter().enumerate() {
            let p = v(0., -0.12 + i as f32 * 0.145, 0.);
            m.block(0, cover, p, v(0.411, 0.074, 0.253));
            m.block(0, CREAM, p + Vec3::Z * 0.116, v(0.386, 0.043, 0.15));
        }
        return;
    }
    m.block(0, BARK, v(0., -0.146, 0.), v(0.433, 0.04, 0.242));
    for sign in [-1., 1.] {
        for y in [-0.091, 0.041] {
            m.block(0, HONEY, v(0., y, sign * 0.228), v(0.422, 0.056, 0.036));
            m.block(0, OAK, v(sign * 0.404, y, 0.), v(0.042, 0.055, 0.218));
        }
        for end in [-1., 1.] {
            m.block(
                0,
                BARK,
                v(sign * 0.37, -0.031, end * 0.244),
                v(0.045, 0.156, 0.031),
            );
        }
    }
    for i in -1..=1 {
        let x = i as f32 * 0.213;
        match piece {
            Piece::Timber => {
                let p = v(x, 0.119, 0.);
                m.line(0, BARK, p - Vec3::Z * 0.303, p + Vec3::Z * 0.303, 0.103);
                m.line(0, CREAM, p + Vec3::Z * 0.302, p + Vec3::Z * 0.312, 0.077);
            }
            Piece::Granite => m.block(
                0,
                if i == 0 { 0x899aab } else { 0x697280 },
                v(x, 0.071, 0.),
                v(0.106, 0.133, 0.152),
            ),
            Piece::Corn => {
                m.oval(0, BRASS, v(x, 0.118, 0.), v(0.097, 0.241, 0.087));
                m.oval(0, PINE, v(x, 0.051, 0.062), v(0.096, 0.136, 0.043));
            }
            _ => {
                for z in [-0.101, 0.101] {
                    let p = v(x, 0.114, z);
                    m.oval(0, if i == 0 { PINE } else { APPLE }, p, Vec3::splat(0.118));
                    m.line(0, BARK, p + Vec3::Y * 0.092, p + v(0.025, 0.17, 0.), 0.017);
                }
            }
        }
    }
}
