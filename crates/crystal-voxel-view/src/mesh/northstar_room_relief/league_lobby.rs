//! Ely's reception hall. Every fixture is bound to a wall, PC or
//! counter square of the expanded 24 by 18 lobby.
use super::{GridGeometry, Kit, Paint, Plot, TerrainMeshData, finish, link, plans};
use crate::scenery_finish::ATLAS_PAINT_UV;

#[path = "league_lobby/services.rs"]
mod services;

const INK: Paint = [0.028, 0.042, 0.102];
const BLUE: Paint = [0.068, 0.136, 0.302];
const LAPIS: Paint = [0.115, 0.246, 0.478];
const BRASS: Paint = [0.64, 0.31, 0.064];
const GOLD: Paint = [0.96, 0.62, 0.18];
const PEARL: Paint = [1., 0.87, 0.55];
const WHITE: Paint = [0.92, 0.91, 0.78];
const RUBY: Paint = [0.68, 0.025, 0.08];
const WINE: Paint = [0.27, 0.012, 0.043];
const AQUA: Paint = [0.23, 0.79, 0.85];

pub(super) fn fixture(k: &mut Kit<'_>) -> bool {
    if plans()[k.plot.plan].map != "MnLeagueLobby" {
        return false;
    }
    let (x, z) = (k.plot.x, k.plot.z);
    let start = k.mesh.solid.positions.len();
    if k.plot.role == b'C' {
        runner(k, x, z);
        k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
        return true;
    }
    match (x, z) {
        (_, 0..=3) => elevation(k, x, z),
        (2..=3, 4..=5) => services::healing(k, x, z),
        (14..=15, 4..=5) => services::registrar(k, x, z),
        (2..=5 | 18..=21, 7) => services::counter(k, x),
        (1, 9) => services::terminal(k),
        (4..=5, 10..=11) => services::seat(k, z),
        (22..=23, 8..=11) | (16..=17 | 20..=21, 10..=11) => services::stock(k, x, z),
        (_, 16..=17) => {
            k.block([0., 16., 0., 1., 0., 16.], INK);
            k.block([0., 16., 1., 2., 0., 16.], BLUE);
            if z == 16 {
                k.block([0., 16., 2., 2.28, 0., 1.], GOLD);
            } else {
                k.block([0., 16., 2., 3.6, 12., 16.], LAPIS);
                k.block([0., 16., 3.6, 3.94, 12., 16.], GOLD);
            }
        }
        _ => divider(k, x, z),
    }
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    true
}

fn runner(k: &mut Kit<'_>, x: usize, z: usize) {
    if matches!(x, 9 | 14) {
        k.block([0., 16., 0., 0.05, 0., 16.], WHITE);
        if x == 9 {
            for (a, b, c, d) in [
                (3., 7., 4., 6.),
                (9., 13., 4., 6.),
                (2., 14., 6., 9.),
                (4., 12., 9., 11.),
                (6., 10., 11., 13.),
            ] {
                k.block([a, b, 0.05, 0.13, c, d], RUBY);
            }
        } else {
            k.block([2., 14., 0.05, 0.13, 6., 14.], LAPIS);
            k.block([5., 11., 0.05, 0.13, 3., 6.], BLUE);
            k.block([6., 10., 0.13, 0.2, 4., 6.], WHITE);
        }
        return;
    }
    k.block([0., 16., -0.05, 0.06, 0., 16.], [0.48, 0.029, 0.065]);
    if matches!(x, 10 | 13) {
        let a = if x == 10 { 0. } else { 13. };
        k.block([a, a + 3., 0.06, 0.095, 0., 16.], WINE);
        k.block([a + 0.7, a + 2.3, 0.095, 0.13, 0., 16.], GOLD);
    }
    if z == 4 {
        for d in [2., 10.] {
            k.block([0., 16., 0.13, 0.165, d, d + 1.5], GOLD);
        }
    }
    if matches!(z, 7 | 15) && matches!(x, 11 | 12) {
        for i in 0..6 {
            let a = i as f32;
            let b = if x == 11 { 15. - a } else { a };
            let d = if z == 15 { 10. - a } else { 3. + a };
            k.block(
                [
                    b,
                    b + 1.,
                    0.06,
                    0.15,
                    d,
                    if z == 15 { d + 2. } else { 14. - a },
                ],
                GOLD,
            );
        }
    }
}

/// Lay the two enamel halves and the brass binding on the same flat plane
/// as the service carpet. No part of the inlay changes player support.
pub(super) fn medallion(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(first) = plots.first() else { return };
    let plan = &plans()[first.plan];
    if plan.map != "MnLeagueLobby" {
        return;
    }
    let Some(p) = link::group(mesh, g, plots, b'C', [10, 9, 4, 4]) else {
        return;
    };
    let mut k = link::model(mesh, g, &p, finish(&plan.style));
    let start = k.mesh.solid.positions.len();
    for i in 0..4 {
        let p = |r: f32, t: f32| [8. + t.cos() * r, 0.15, 8. + t.sin() * r];
        let a = i as f32 * std::f32::consts::FRAC_PI_2;
        k.face(
            [p(5., a - 0.24), p(2., a), p(5., a + 0.24), p(7.6, a)],
            GOLD,
        );
    }
    for (r, h, color) in [
        (5.65, 0.18, INK),
        (5.25, 0.21, GOLD),
        (4.9, 0.24, INK),
        (4.35, 0.27, RUBY),
        (1.94, 0.32, INK),
        (1.43, 0.35, GOLD),
        (0.96, 0.38, PEARL),
    ] {
        for i in 0..48 {
            let at = |j: usize, radius: f32| {
                let a = j as f32 * std::f32::consts::TAU / 48.;
                [8. + a.cos() * radius, h, 8. + a.sin() * radius]
            };
            let tone = if color == RUBY && i < 24 {
                WHITE
            } else {
                color
            };
            k.face([at(i, 0.), at(i + 1, r), at(i, r), at(i, 0.)], tone);
        }
    }
    k.block([3.6, 12.4, 0.28, 0.30, 7.58, 8.42], INK);
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
}

fn star(k: &mut Kit<'_>, x: f32, y: f32, z: f32, r: f32) {
    for s in [-1., 1.] {
        k.face(
            [
                [x, y, z],
                [x + s * r, y, z],
                [x + s * r * 0.28, y + s * r * 0.31, z],
                [x, y + s * r * 1.45, z],
            ],
            PEARL,
        );
        k.face(
            [
                [x, y, z],
                [x, y + s * r * 1.45, z],
                [x - s * r * 0.28, y + s * r * 0.31, z],
                [x - s * r, y, z],
            ],
            GOLD,
        );
    }
}

fn elevation(k: &mut Kit<'_>, x: usize, z: usize) {
    let crown = (8..16).contains(&x);
    let h = if crown { 48. } else { 37. };
    if z < 3 {
        // The reserved depth behind the facade is a continuous roof.
        k.block([0., 16., 0., h - 1., 0., 16.], INK);
        k.block([0., 16., h - 1., h, 0., 16.], BLUE);
        if z == 0 {
            k.block([0., 16., h, h + 0.55, 0., 0.9], BRASS);
        }
        k.block([0., 16., h, h + 0.38, 0.4, 0.95], INK);
        if x % 2 == 0 {
            k.block([0., 0.85, h, h + 0.42, 0., 16.], LAPIS);
        }
        if z == 1 && matches!(x, 2..=5 | 18..=21) {
            k.block([0., 16., h, h + 0.4, 1., 15.], BRASS);
            k.block([0.65, 15.35, h + 0.4, h + 0.55, 1.6, 14.4], LAPIS);
        }
        return;
    }
    k.block([0., 16., 0., h, 0., 7.], BLUE);
    k.block([0., 16., h - 3., h - 2., 7., 8.8], GOLD);
    k.block([0., 16., h - 2., h, 7., 10.], INK);
    k.block([0., 16., h, h + 0.55, 7., 10.5], BRASS);
    if (9..=14).contains(&x) {
        gate(k, x);
    } else if matches!(x, 2..=5 | 18..=21) {
        lake(k, x);
    } else {
        k.block([0., 16., 0., h - 3., 7., 10.], INK);
        k.block([1., 15., 0., h - 3., 10., 11.], LAPIS);
        for i in [2., 5., 8., 11.] {
            k.block([i, i + 1.9, 3., h - 4., 11., 12.], BRASS);
            k.block([i, i + 0.55, 3., h - 4., 12., 12.3], GOLD);
        }
        if crown {
            k.block([0.6, 15.4, 6., 44., 12.4, 12.9], GOLD);
            k.block([1.4, 14.6, 7., 43., 12.9, 13.3], RUBY);
            k.block([2.2, 3.4, 7., 43., 13.3, 13.5], WINE);
            star(k, 8., 25., 13.6, 4.8);
        }
    }
}

fn lake(k: &mut Kit<'_>, x: usize) {
    k.block([0., 16., 0., 10., 7., 12.], BLUE);
    k.block([0., 16., 10., 11., 7., 14.], GOLD);
    k.block([0., 16., 11., 34., 7., 7.4], LAPIS);
    k.block([0., 16., 11., 19., 7.4, 7.8], BLUE);
    for i in 0..8 {
        let a = i as f32 * 2.;
        let ridge = 22. + ((x * 8 + i) as f32 * 0.4).sin() * 2.5;
        k.block([a, a + 2., 18., ridge, 7.8, 8.], INK);
    }
    for a in [0., 15.4] {
        k.block([a, a + 0.6, 11., 34., 8., 11.], INK);
    }
    if x == 3 {
        for (y, r) in [(24., 2.5), (25., 3.7), (26., 4.4), (30., 3.7), (31., 2.5)] {
            let dy = if y == 26. { 4. } else { 1. };
            k.block([8. - r, 8. + r, y, y + dy, 8., 8.3], PEARL);
        }
    } else if x == 20 {
        k.block([6., 10., 18., 26., 8., 8.3], WHITE);
        k.block([6., 10., 21., 23., 8.3, 8.5], RUBY);
        k.block([5., 11., 26., 27., 8., 8.5], INK);
        k.block([6., 10., 27., 30., 8., 8.4], PEARL);
        k.block([5.5, 10.5, 30., 31., 8., 8.5], WINE);
    } else {
        star(k, 8., 28., 8.25, 1.35);
    }
    for i in 0..3 {
        let a = 2. + ((i * 3 + x) % 6) as f32;
        let b = 12. + 1.75 * i as f32;
        k.block([a, a + 5., b, b + 0.4, 8., 8.33], AQUA);
    }
}

fn gate(k: &mut Kit<'_>, x: usize) {
    let left = x < 12;
    let column = if left { x - 9 } else { 14 - x };
    k.block([0., 16., 0., 45., 7., 8.], INK);
    if column == 2 {
        k.block([0., 16., 0., 25., 8., 9.5], BLUE);
        for y in [1.5, 13.2] {
            k.block([1., 15., y, y + 10.5, 9.5, 10.], INK);
            k.block([1.9, 14.1, y + 0.9, y + 9.6, 10., 10.4], LAPIS);
        }
        let a = if left { 13. } else { 2. };
        k.block([a - 0.75, a + 0.75, 9., 14., 10., 11.8], GOLD);
        k.block([0., 16., 25., 25.9, 8., 11.], BRASS);
        let c = if left { 16. } else { 0. };
        for i in 0..16 {
            let t = (i as f32 - 7.5) * 0.9;
            let width = (52. - t * t).sqrt();
            let (l, r) = if left { (c - width, c) } else { (c, c + width) };
            let dye = if t > 0.9 {
                RUBY
            } else if t < -0.9 {
                WHITE
            } else {
                INK
            };
            k.block([l, r, 32. + t, 32.9 + t, 11., 12.], dye);
        }
        let l = if left { 13. } else { 0. };
        k.block([l, l + 3., 29.6, 35.2, 12., 12.7], INK);
        let l = if left { 14. } else { 0. };
        k.block([l, l + 2., 30.6, 34.2, 12.7, 13.], GOLD);
    } else {
        let a = if (column == 0) == left { 4. } else { 12. };
        k.block([a - 3., a + 3., 0., 24., 8., 12.], BLUE);
        k.block([a - 1.6, a + 1.6, 0., 23., 12., 13.], BRASS);
        for y in [1., 6., 16.] {
            k.block([a - 2.4, a + 2.4, y, y + 1.15, 12., 14.], GOLD);
        }
        if column == 1 {
            k.block([a - 1.9, a + 1.9, 17., 22., 13., 15.], PEARL);
            k.block([a - 2.6, a + 2.6, 22., 23., 12., 15.], GOLD);
        }
    }
    for i in 0..8 {
        let u = if left {
            2. * i as f32
        } else {
            14. - 2. * i as f32
        };
        let t = (16. * column as f32 + u + 1.) / 48.;
        let y = 20. + 21. * (t * (2. - t)).sqrt();
        let a = 2. * i as f32;
        k.block([a, a + 2., y - 2., y + 1., 8., 11.], BRASS);
        k.block([a, a + 2., y - 0.8, y + 0.7, 11., 11.4], PEARL);
    }
}

fn divider(k: &mut Kit<'_>, x: usize, z: usize) {
    let h = 13.;
    let front = z == 7 || (z == 5 && x < 4);
    let depth = if front { 15.5 } else { 16. };
    k.block([0., 16., 0., h, 0., depth], BLUE);
    for a in [0.6, 14.25] {
        k.block([a, a + 1.15, h, h + 0.4, 0., 16.], GOLD);
    }
    k.block([2., 14., h, h + 0.2, 0., 16.], LAPIS);
    if z == 4 || z == 7 {
        k.block([1., 15., h, h + 1., 1., 15.], INK);
        k.block([1.4, 14.6, h + 1., h + 1.6, 1.4, 14.6], BRASS);
        k.block([2.1, 13.9, h + 1.6, h + 2., 2.1, 13.9], BLUE);
        for i in 0..5 {
            let d = i as f32;
            k.block([7.4 - d, 8.6 + d, h + 2., h + 2.15, 3. + d, 13. - d], PEARL);
        }
    }
    if front {
        k.block([0., 16., 0., h - 0.1, 14., 15.7], INK);
        k.block([0.8, 15.2, 2., h - 0.8, 15.7, 15.9], BRASS);
        k.block([1.4, 14.6, 2.6, h - 1.4, 15.9, 15.94], BLUE);
        star(k, 8., h * 0.52, 16., 3.3);
    }
}
