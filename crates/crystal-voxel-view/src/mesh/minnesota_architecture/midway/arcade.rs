//! Fitted games on the Fair's marked counters. The props sit on the two
//! end panels, clear of the attendant and the customer across the middle.
use bevy::math::Vec2;

use super::{CHERRY, CREAM, GOLD, IRON, LAKE, MILK, PLUM, Paint, SUN, Structure, TEAL, vendors};

const OAK: Paint = [0.38, 0.154, 0.069];
const TOP: f32 = 0.74;

pub(in crate::mesh::minnesota_architecture) fn dress(h: &mut Structure<'_>, address: [i32; 2]) {
    let (name, paint) = match address {
        [16, 24] => ("RINGS", CHERRY),
        [24, 24] => ("BALLS", PLUM),
        [32, 24] => ("RIBBON", LAKE),
        [20, 64] => ("PRIZE", TEAL),
        _ => return,
    };
    vendors::label(h, name, paint, Vec2::new(4., 3.11), 3.08);
    h.block([0.046, 7.954], [0.02, 0.13], [0.063, 0.14], IRON);
    for i in 0..8 {
        let u = i as f32;
        h.block([u + 0.10, u + 0.90], [0.14, 0.50], [0.046, 0.12], paint);
        h.block([u + 0.13, u + 0.18], [0.17, 0.46], [0.025, 0.07], GOLD);
        h.block([u + 0.82, u + 0.87], [0.17, 0.46], [0.025, 0.07], GOLD);
    }
    h.block([0.06, 7.94], [0.54, 0.606], [0.024, 0.095], paint);
    for (x, color) in [(1.03, CHERRY), (6.97, LAKE)] {
        let tray = [x - 0.886, x + 0.886];
        h.block(tray, [TOP, 0.819], [0.18, 1.72], OAK);
        h.block([x - 0.84, x + 0.84], [0.819, 0.844], [0.22, 1.68], paint);
        match address {
            [16, 24] => pegs(h, x, color),
            [24, 24] => balls(h, x, color),
            [32, 24] => ribbons(h, x, color),
            _ if x < 4. => ribbons(h, x, TEAL),
            _ => tokens(h, x),
        }
    }
}

fn pegs(h: &mut Structure<'_>, x: f32, paint: Paint) {
    for (offset, depth, height) in [(-0.4, 1.27, 0.56), (0.4, 1.27, 0.67), (0., 0.61, 0.42)] {
        let center = Vec2::new(x + offset, 0.844);
        h.turned(center, depth, &[[0., 0.135], [0.10, 0.071], [height, 0.071]], CREAM);
        h.turned(center, depth, &[[height - 0.08, 0.077], [height, 0.08], [height + 0.04, 0.01]], paint);
    }
    // Rounded, hollow hoops sit over two scoring pins.
    for (dx, depth, y, ink) in [(0., 0.62, 0.85, TEAL), (0., 0.62, 0.96, SUN), (0.42, 1.27, 0.85, paint)] {
        h.turned(Vec2::new(x + dx, y), depth, &[
            [0., 0.286], [0.045, 0.329], [0.10, 0.295], [0.10, 0.235],
            [0.045, 0.20], [0., 0.23], [0., 0.286],
        ], ink);
    }
}

fn balls(h: &mut Structure<'_>, x: f32, paint: Paint) {
    for offset in [-0.80, 0.80] {
        h.block([x + offset - 0.05, x + offset + 0.05], [0.82, 1.06], [0.21, 1.69], OAK);
    }
    for depth in [0.26, 1.64] {
        h.block([x - 0.82, x + 0.82], [0.82, 1.03], [depth - 0.05, depth + 0.05], GOLD);
    }
    for (dx, depth, y, ink) in [
        (-0.35, 0.66, 1.133, paint), (0.35, 0.66, 1.133, SUN),
        (-0.35, 1.28, 1.133, MILK), (0.35, 1.28, 1.133, paint),
        (0., 0.97, 1.477, TEAL),
    ] {
        let center = Vec2::new(x + dx, y);
        h.turned(center, depth, &[
            [-0.29, 0.045], [-0.22, 0.195], [-0.11, 0.27], [0., 0.291],
            [0.11, 0.27], [0.22, 0.195], [0.29, 0.045],
        ], ink);
        h.turned(center, depth, &[[-0.038, 0.294], [0.038, 0.294]], CREAM);
    }
}

fn ribbons(h: &mut Structure<'_>, x: f32, paint: Paint) {
    for dx in [-0.74, 0.74] {
        h.block([x + dx - 0.06, x + dx + 0.06], [0.84, 1.91], [1.02, 1.19], OAK);
    }
    h.block([x - 0.87, x + 0.87], [1.72, 1.85], [1.00, 1.15], GOLD);
    for (dx, ink) in [(-0.46, TEAL), (0., paint), (0.46, PLUM)] {
        let knot = Vec2::new(x + dx, 1.69);
        for side in [-1., 1.] {
            h.bar(knot, knot + Vec2::new(side * 0.127, -0.58), 0.948, 0.135, ink);
        }
        h.hoop(knot, 0.87, 0.148, 0.117, ink);
        h.brick(knot, 0.83, [0.167, 0.167, 0.12], SUN);
    }
}

fn tokens(h: &mut Structure<'_>, x: f32) {
    for (offset, count) in [(-0.46, 3), (0., 6), (0.46, 4)] {
        for k in 0..count {
            let center = Vec2::new(x + offset, 0.846 + 0.095 * k as f32);
            h.turned(center, 1.07, &[[0., 0.198], [0.075, 0.204], [0.095, 0.17], [0.095, 0.01]], GOLD);
        }
    }
}
