//! A pair of working sheaves over No. 8, behind the low brick Dry House.
//! The two structures share the one authenticated 20 × 16 source footprint.
use super::super::{GOLD, Paint, SLATE, Structure};

const STEEL: Paint = [0.095, 0.112, 0.146];
const EDGE: Paint = [0.26, 0.32, 0.36];
const BRICK: Paint = [0.48, 0.142, 0.087];
const DARK: Paint = [0.043, 0.051, 0.068];
const SNOW: Paint = [0.9, 0.96, 0.98];
const GLASS: Paint = [0.16, 0.43, 0.48];

/// Rectangular section in the elevation plane, including the returns
/// visible as the camera circles the winding gear.
fn girder(
    h: &mut Structure<'_>,
    [x, y]: [f32; 2],
    [u, v]: [f32; 2],
    d: f32,
    r: f32,
    paint: Paint,
) {
    let length = (u - x).hypot(v - y);
    let (a, b) = ((v - y) * r / length, (x - u) * r / length);
    let edge = [[x - a, y - b], [x + a, y + b], [u + a, v + b], [u - a, v - b]];
    let near = edge.map(|[x, y]| [x, y, d - r]);
    let far = edge.map(|[x, y]| [x, y, d + r]);
    h.panel(near, paint);
    h.panel([far[3], far[2], far[1], far[0]], paint);
    for i in 0..4 {
        let j = (i + 1) % 4;
        h.panel([near[j], near[i], far[i], far[j]], paint);
    }
}

fn sheave(h: &mut Structure<'_>, x: f32, d: f32) {
    let hub = [x, 14.3];
    let rim = |i: i32| {
        let a = i as f32 * std::f32::consts::TAU / 24.0;
        [x + a.cos() * 1.64, 14.3 + a.sin() * 1.64]
    };
    for i in 0..24 {
        girder(h, rim(i), rim(i + 1), d, 0.132, BRICK);
        if i % 3 == 0 {
            girder(h, hub, rim(i), d, 0.065, EDGE);
        }
    }
    h.block([x - 0.28, x + 0.28], [14.02, 14.58], [d - 0.35, d + 0.35], GOLD);
    for dx in [-1.64, 1.64] {
        h.block([x + dx - 0.035, x + dx + 0.035], [1.0, 14.3], [d - 0.04, d + 0.04], DARK);
    }
}

fn frame(h: &mut Structure<'_>, snow: bool) {
    for d in [10.25, 14.2] {
        for (x, u) in [(2.4, 7.1), (17.6, 12.9)] {
            girder(h, [x, 0.2], [u, 14.35], d, 0.21, STEEL);
            girder(h, [u, 0.2], [u, 14.35], d, 0.17, STEEL);
            h.block([x - 0.55, x + 0.55], [0.0, 0.8], [d - 0.55, d + 0.55], EDGE);
        }
        for (y, span) in [(0.9, 7.3), (6.6, 5.6)] {
            girder(h, [10.0 - span, y], [10.0 + span - 1.6, y + 5.6], d, 0.095, EDGE);
            girder(h, [10.0 + span, y], [10.0 - span + 1.6, y + 5.6], d + 0.23, 0.095, EDGE);
            h.block([10.0 - span, 10.0 + span], [y, y + 0.28], [d - 0.17, d + 0.17], STEEL);
        }
    }
    h.block([5.4, 14.6], [12.03, 12.38], [9.47, 14.77], STEEL);
    if snow {
        h.block([5.42, 14.58], [12.38, 12.5], [9.48, 14.76], SNOW);
    }
    for x in [5.64, 7.2, 12.8, 14.36] {
        h.block([x - 0.05, x + 0.05], [12.2, 13.22], [9.55, 9.65], DARK);
    }
    h.block([5.5, 14.5], [13.15, 13.24], [9.53, 9.67], DARK);
    for x in [7.93, 12.07] {
        h.block([x - 0.23, x + 0.23], [12.38, 14.43], [10.6, 11.0], STEEL);
        sheave(h, x, 10.32);
    }
    for x in [9.48, 10.52] {
        h.block([x - 0.04, x + 0.04], [0.0, 12.7], [9.5, 9.6], BRICK);
    }
    for i in 0..23 {
        let y = 0.4 + i as f32 * 0.55;
        h.block([9.48, 10.52], [y, y + 0.065], [9.49, 9.59], EDGE);
    }
}

pub(super) fn append(h: &mut Structure<'_>, snow: bool) {
    frame(h, snow);
    h.block([0.45, 19.55], [0.0, 0.53], [1.1, 8.9], STEEL);
    h.block([0.6, 19.4], [0.53, 4.79], [1.19, 8.8], BRICK);
    for y in [0.76, 3.78, 4.42] {
        h.block([0.57, 19.43], [y, y + 0.12], [1.09, 8.84], [0.31, 0.086, 0.06]);
    }
    for x in [2.1, 4.85, 7.6, 14.28, 17.28] {
        h.block([x - 1.08, x + 1.08], [1.13, 3.53], [1.0, 1.23], DARK);
        h.block([x - 0.95, x + 0.95], [1.25, 3.4], [0.96, 1.0], GLASS);
        for dx in [-0.43, 0.43] {
            h.block([x + dx - 0.05, x + dx + 0.05], [1.25, 3.4], [0.9, 0.98], STEEL);
        }
        h.block([x - 1.11, x + 1.11], [1.11, 1.23], [0.79, 1.26], EDGE);
        h.block([x - 1.0, x + 1.0], [2.56, 2.64], [0.9, 0.98], STEEL);
    }
    h.block([9.79, 12.21], [0.02, 3.32], [0.88, 1.22], DARK);
    h.block([10.0, 12.0], [0.05, 3.17], [0.78, 0.92], SLATE);
    h.block([10.23, 11.77], [1.4, 2.94], [0.74, 0.79], GLASS);
    h.block([10.9, 11.1], [0.05, 3.17], [0.68, 0.78], STEEL);
    h.block([9.19, 12.81], [3.32, 3.54], [0.19, 1.34], STEEL);
    super::super::south_districts::wordmark(h, [9.12, 12.88], 4.05, "SOUDAN", GOLD);
    h.block([9.66, 12.34], [0.0, 0.17], [0.08, 1.27], EDGE);
    for x in [9.34, 12.66] {
        h.block([x - 0.13, x + 0.13], [2.65, 3.24], [0.54, 1.2], GOLD);
    }
    h.block([0.23, 19.77], [4.72, 5.15], [0.69, 9.1], STEEL);
    for i in 0..6 {
        let d = 0.72 + 1.38 * i as f32;
        let y = 5.12 + 0.19 * (i.min(5 - i) as f32);
        h.block([0.28, 19.72], [4.98, y], [d, d + 1.39], SLATE);
        if snow {
            h.block([0.3, 19.7], [y, y + 0.17], [d, d + 1.39], SNOW);
        }
    }
}
