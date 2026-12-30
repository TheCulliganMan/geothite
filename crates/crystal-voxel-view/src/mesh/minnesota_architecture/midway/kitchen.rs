//! Food Hall bay fronts. The center two service tiles under each sign
//! stay clear, with an order on each of the two blocked counter ends.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec2, Vec3};

use super::{CREAM, GOLD, IRON, MILK, Paint, STRIPES, Structure, vendors};
use crate::mesh::housewares;
use crate::model_storage::{include_model, pieces};

const BAYS: [(&str, &str); 8] = [
    ("COOKIE", "Cookie"),
    ("CORN", "Corn"),
    ("PRETZ", "Pretz"),
    ("CURDS", "Curds"),
    ("ROOT", "Root"),
    ("CREAM", "Cream"),
    ("PICKLE", "Pickle"),
    ("KETTLE", "Kettle"),
];

pub(super) fn trays(h: &mut Structure<'_>, x: f32, kind: &str) {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let parts = KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/fairkitchen.glb"), 72_000)
    });
    let Some(orders) = parts.as_ref().and_then(|parts| parts.get(kind)) else {
        return;
    };
    let root = Vec3::new(h.west + x * h.grid.tile_width, 0., h.south);
    housewares::place(h.surface, orders, root, housewares::unit(h.grid), Quat::IDENTITY, false);
}

// Pigments repeat on the tongue-and-groove counter and the matching awning.
fn millwork(h: &mut Structure<'_>, x: f32, ink: Paint) {
    let dark = ink.map(|channel| channel * 0.53 + 0.016);
    for j in 0..8 {
        let a = x + j as f32;
        let paint = if j % 2 == 0 { dark } else { ink };
        h.block([a + 0.02, a + 0.98], [0.08, 0.54], [0.062, 0.108], paint);
    }
    h.block([x + 0.03, x + 7.97], [0.04, 0.13], [0.036, 0.115], IRON);
    h.block([x + 0.04, x + 7.96], [0.57, 0.64], [0.02, 0.081], GOLD);
    for u in [0.16, 7.84] {
        h.block([x + u - 0.095, x + u + 0.095], [0.075, 0.57], [0.012, 0.119], CREAM);
    }
    // Inlaid spot for the customer's order.
    for (r, height, color) in [(0.69, 0.744, dark), (0.61, 0.752, CREAM), (0.52, 0.762, ink)] {
        h.turned(Vec2::new(x + 4., height), 0.93, &[[0., r], [0.008, 0.012]], color);
    }
}

fn awning(h: &mut Structure<'_>, x: f32, ink: Paint, snowy: bool) {
    // The working edge is behind the vendor's head at three grid units.
    // Stripes wrap the rolled lip. Each scallop follows an actual fold.
    for j in 0..8 {
        let a = x + j as f32;
        let color = if j % 2 == 0 { ink } else { CREAM };
        let top = |u: f32, t: f32, lift: f32| {
            let arc = (u * std::f32::consts::PI).sin();
            [a + u, 3.04 + 0.19 * t + 0.079 * arc + lift, 3.27 + t * 1.16]
        };
        let rim = |u: f32, lift: f32| {
            [a + u, 2.88 - 0.16 * (u * std::f32::consts::PI).sin() + lift, 3.213]
        };
        for k in 0..4 {
            let l = k as f32 / 4.;
            let r = l + 0.25;
            let fabric = |lift| {
                [top(l, 0., lift), top(r, 0., lift), top(r, 1., lift), top(l, 1., lift)]
            };
            h.panel(fabric(0.), color);
            h.panel([rim(l, 0.), rim(r, 0.), top(r, 0., 0.), top(l, 0., 0.)], color);
            h.panel([rim(l, -0.054), rim(r, -0.054), rim(r, 0.), rim(l, 0.)], GOLD);
            if snowy {
                h.panel(fabric(0.04), [0.86, 0.93, 0.97]);
            }
        }
    }
    h.block([x + 0.015, x + 7.985], [2.825, 3.24], [4.27, 4.445], ink);
    for a in [x + 0.22, x + 7.78] {
        h.block([a - 0.13, a + 0.13], [0., 2.84], [4.65, 5.86], IRON);
        h.block([a - 0.17, a + 0.17], [2.75, 3.01], [3.31, 5.04], ink);
    }
    for u in [0.99, 1.57, 6.43, 7.01] {
        let p = Vec2::new(x + u, 2.66);
        h.brick(p + Vec2::Y * 0.16, 3.27, [0.087, 0.31, 0.087], IRON);
        h.bulb(p, 3.27, 0.19, MILK);
    }
}

pub(in super::super) fn pavilion(
    h: &mut Structure<'_>,
    address: [i32; 2],
    width: usize,
    snowy: bool,
) {
    if address != [54, 10] || width != 64 {
        return;
    }
    for (i, (label, order)) in BAYS.into_iter().enumerate() {
        let x = i as f32 * 8.;
        let ink = STRIPES[i % STRIPES.len()];
        h.block(
            [x + 0.12, x + 7.88],
            [0.12, 2.46],
            [5.79, 5.97],
            [0.35, 0.18, 0.077],
        );
        h.block([x + 0.27, x + 7.73], [0.48, 1.51], [5.71, 5.82], CREAM);
        h.block([x + 0.39, x + 7.61], [0.58, 1.42], [5.65, 5.74], ink);
        for j in 0..7 {
            let left = x + 0.42 + j as f32 * 1.05;
            h.block([left, left + 0.07], [0.12, 2.47], [5.62, 5.81], CREAM);
        }
        millwork(h, x, ink);
        awning(h, x, ink, snowy);
        vendors::label(h, label, ink, Vec2::new(x + 4., 3.34), 3.09);
        trays(h, x, order);
    }
}
