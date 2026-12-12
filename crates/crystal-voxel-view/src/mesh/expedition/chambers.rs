//! Freestanding pieces from the four private Ely lodge sheets. Keys are
//! the northwest glyphs in ely-lodge-v01/plans.json. A common glyph number
//! can describe a different object in each chamber.

use super::{Model, Paint, Site};

const INK: Paint = [0.036, 0.041, 0.081];
const NIGHT: Paint = [0.056, 0.079, 0.18];
const SLATE: Paint = [0.15, 0.19, 0.27];
const BARK: Paint = [0.15, 0.057, 0.036];
const CEDAR: Paint = [0.39, 0.147, 0.053];
const AMBER: Paint = [0.68, 0.31, 0.072];
const BIRCH: Paint = [0.92, 0.59, 0.24];
const BRASS: Paint = [0.97, 0.52, 0.089];
const PENNANT: Paint = [0.78, 0.094, 0.038];
const CREAM: Paint = [1., 0.86, 0.54];
const WATER: Paint = [0.016, 0.23, 0.27];
const FROST: Paint = [0.42, 0.86, 0.81];
const REED: Paint = [0.41, 0.52, 0.069];
const MOSS: Paint = [0.14, 0.27, 0.051];
const ART: [f32; 4] = [0., 0., 16., 16.];

pub(super) fn build(m: &mut Model, s: Site) {
    match (s.atlas, s.glyph) {
        ("mn_ely_prairie", 160) => nest(m),
        ("mn_ely_prairie", 164) => rushes(m, s.x),
        ("mn_ely_prairie", 184) => flag(m),
        ("mn_ely_prairie", 188) => lantern(m, MOSS),
        ("mn_ely_prairie", 208..=220) | ("mn_ely_portage", 208..=216) => {
            panorama(m, s.z, WATER);
        }
        ("mn_ely_timber", 160) => sleeper(m),
        ("mn_ely_timber", 164) => logs(m),
        ("mn_ely_timber", 168) => granite(m, [0.39, 0.26, 0.19]),
        ("mn_ely_timber", 172) => cord(m),
        ("mn_ely_timber", 184) => lantern(m, PENNANT),
        ("mn_ely_timber", 188) => jack(m),
        ("mn_ely_timber", 208) | ("mn_ely_portage", 188) => piling(m),
        ("mn_ely_timber", 212) => strut(m),
        ("mn_ely_timber", 216) => panorama(m, s.z, SLATE),
        ("mn_ely_search", 160) => granite(m, [0.29, 0.26, 0.47]),
        ("mn_ely_search", 164) => bench(m),
        ("mn_ely_search", 184) => lantern(m, NIGHT),
        ("mn_ely_search", 188) => finder(m),
        ("mn_ely_search", 208) => spruce(m, s.x, s.z),
        ("mn_ely_search", 212..=220) => panorama(m, s.z, NIGHT),
        ("mn_ely_portage", 160 | 164 | 168) => canoe(m, s.glyph),
        ("mn_ely_portage", 172) => buoy(m),
        ("mn_ely_portage", 184) => lantern(m, WATER),
        _ => {}
    }
}

// The second row sits in front of the high windows. Step down toward the
// room so both parts of the landscape are visible from the playing field.
fn panorama(m: &mut Model, row: i32, paint: Paint) {
    if row == 0 {
        m.wall(INK, paint, BRASS);
        m.block([8., 24., 2.2], [16., 1., 4.4], BARK);
        m.block([8., 24.7, 2.35], [16., 0.45, 4.7], BRASS);
    } else {
        m.block([8., 3.65, 5.], [16., 7.3, 10.], paint);
        m.block([8., 0.65, 10.3], [16., 1.3, 1.], BARK);
        m.panel(
            ART,
            [
                [0., 12., 1.],
                [0., 7.5, 10.],
                [16., 7.5, 10.],
                [16., 12., 1.],
            ],
        );
        m.block([8., 9.25, 0.6], [16., 5.5, 1.1], INK);
        m.block([8., 7.33, 10.45], [16., 0.55, 1.1], BRASS);
        for x in [0.45, 15.55] {
            m.rod([x, 7.43, 10.], [x, 12., 1.], 0.39, BIRCH);
        }
    }
}

fn lantern(m: &mut Model, enamel: Paint) {
    m.block([8., 0.67, 8.], [9., 1.34, 9.], INK);
    for (base, low, high, h, color) in [
        (1.34, 4.4, 2.1, 1.8, BRASS),
        (1.34 + 1.8, 1.92, 1.4, 4.7, enamel),
        (7.84, 2.1, 4.6, 1.25, INK),
        (9.09, 4.6, 4.25, 0.65, BRASS),
        (9.74, 3.5, 3.8, 5.1, CREAM),
        (14.84, 5.1, 4.9, 0.7, BRASS),
        (15.54, 4.9, 1., 2.9, enamel),
        (18.44, 1., 0.22, 1.75, BRASS),
    ] {
        m.taper([8., base, 8.], low, high, h, 8, color);
    }
    for x in [5.42, 10.58] {
        for z in [5.42, 10.58] {
            m.block([x, 12.3, z], [0.65, 5.3, 0.65], INK);
        }
    }
}

fn rushes(m: &mut Model, x: i32) {
    m.taper([8., 0., 8.], 7.5, 6.15, 1.42, 8, MOSS);
    let side = if x % 2 == 0 { 1. } else { -1. };
    for (dx, z, height) in [(-4., 6., 4.), (0., 4., 6.), (2., 10., 5.)] {
        let center = 8. + side * dx;
        for (tilt, color) in [(-1., MOSS), (1., REED)] {
            let point = center + 2.5 * tilt;
            m.face(
                [
                    [center - 0.9, 0.95, z],
                    [center + 0.9, 0.95, z],
                    [point + 0.15, height, z - 1.5],
                    [point - 0.15, height, z - 1.5],
                ],
                color,
            );
        }
        m.taper([center, 1.2, z], 0.27, 0.18, height, 6, REED);
        m.taper([center, 1.2 + height, z], 0.56, 0.41, 1.9, 6, AMBER);
    }
}

fn nest(m: &mut Model) {
    m.taper([8., 0., 8.], 6.7, 5.3, 1.4, 8, MOSS);
    m.taper([8., 1.4, 8.], 4.25, 6.55, 2.4, 10, AMBER);
    m.taper([8., 3.8, 8.], 5.1, 4.95, 0.2, 8, BARK);
    for (x, z, color) in [(6., 9., CREAM), (10., 9., FROST), (8., 5.65, CREAM)] {
        m.taper([x, 4., z], 1.4, 1.78, 1.4, 6, color);
        m.taper([x, 5.4, z], 1.78, 0.66, 2.1, 6, color);
    }
    for i in 0..6 {
        let tip = |index: usize, height| {
            let (x, z) = (index as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
            [8. + x * 6.12, height, 8. + z * 6.12]
        };
        m.rod(tip(i, 3.52), tip(i + 1, 4.94), 0.64, BIRCH);
    }
}

fn flag(m: &mut Model) {
    m.taper([4., 0., 8.], 3.5, 1., 2., 6, CEDAR);
    m.rod([4., 1., 8.], [4., 15.7, 8.], 0.5, BIRCH);
    m.taper([4., 15.7, 8.], 0.95, 0.3, 1.4, 6, BRASS);
    for (a, b, c, d, sag) in [(4., 8., 9., 6.5, 0.), (9., 6.5, 14.8, 8.5, 0.25)] {
        for (low, high, paint) in [(9., 12.3, PENNANT), (12.3, 14.8, CREAM)] {
            let mut cloth = [
                [a, high - sag, b],
                [a, low - sag, b],
                [c, low - sag - 0.25, d],
                [c, high - sag - 0.25, d],
            ];
            m.face(cloth, paint);
            cloth.reverse();
            m.face(cloth, paint);
        }
    }
}

fn sleeper(m: &mut Model) {
    for z in [3., 8., 13.] {
        m.block([8., 1.9, z], [16., 3.8, 4.6], CEDAR);
        for x in [2., 14.] {
            m.block([x, 3.95, z], [0.96, 0.42, 0.96], INK);
        }
    }
    m.print(ART, [0.3, 0.85, 15.7, 15.15], 3.86);
}

fn logs(m: &mut Model) {
    for (x, y) in [(3., 2.4), (8., 2.4), (13., 2.4), (5.5, 6.44), (10.5, 6.44)] {
        m.rod([x, y, 1.], [x, y, 14.3], 2.4, CEDAR);
        m.rod([x, y, 14.3], [x, y, 14.64], 1.92, BIRCH);
        m.rod([x, y, 14.64], [x, y, 14.9], 0.76, AMBER);
    }
}

fn granite(m: &mut Model, tint: Paint) {
    for (x, z, r, h) in [
        (5., 5., 4.85, 4.5),
        (10., 10., 5.6, 3.4),
        (3., 12., 2.8, 2.),
    ] {
        m.taper([x, 0., z], r, r * 0.89, h, 6, SLATE);
        m.taper([x, h, z], r * 0.89, r * 0.61, 1.4, 6, tint);
    }
}

fn cord(m: &mut Model) {
    for x in [1.2, 14.8] {
        m.block([x, 4., 8.], [2., 8., 2.], CEDAR);
        m.block([x, 7.7, 8.], [2.3, 0.8, 2.3], BRASS);
    }
    for y in [3., 6.7] {
        m.rod([1.2, y, 8.], [8., y - 1.7, 8.], 0.45, BIRCH);
        m.rod([8., y - 1.7, 8.], [14.8, y, 8.], 0.45, BIRCH);
    }
}

fn piling(m: &mut Model) {
    m.block([8., 0.92, 8.], [12., 1.84, 12.], SLATE);
    m.taper([8., 1.84, 8.], 5.4, 4.57, 10.8, 8, CEDAR);
    for y in [2.62, 10.7] {
        m.taper([8., y, 8.], 5.46, 5.46, 1.1, 8, INK);
    }
    m.taper([8., 12.64, 8.], 4.26, 4.22, 0.35, 8, BIRCH);
    m.taper([8., 12.99, 8.], 1.8, 1.7, 0.18, 8, AMBER);
}

fn strut(m: &mut Model) {
    for x in [1.6, 14.4] {
        m.block([x, 8., 8.], [2.6, 16., 5.], CEDAR);
        m.block([x, 2., 8.], [3., 1.8, 5.4], SLATE);
    }
    m.block([8., 15.7, 8.], [16., 2., 6.], AMBER);
    m.rod([2., 1., 7.], [14., 14.7, 7.], 1., BIRCH);
    m.rod([14., 1., 9.], [2., 14.7, 9.], 1., AMBER);
    m.rod([8., 8., 7.], [8., 8., 10.5], 1.25, INK);
}

fn jack(m: &mut Model) {
    m.block([8., 0.84, 8.], [14., 1.68, 11.], INK);
    for side in [-1., 1.] {
        for z in [4.5, 11.5] {
            m.rod(
                [8. + side * 6., 1., z],
                [8. + side * 3.8, 10., z],
                1.,
                SLATE,
            );
        }
        m.block([8. + side * 4., 10., 8.], [2.5, 1.5, 10.], PENNANT);
    }
    m.rod([2., 8., 8.], [14., 8., 8.], 1.1, BRASS);
    m.rod([5.8, 8., 8.], [10.2, 8., 8.], 3.15, CEDAR);
    for x in [5.6, 10.4] {
        m.rod([x - 0.32, 8., 8.], [x + 0.32, 8., 8.], 3.88, AMBER);
    }
    m.rod([8., 7., 11.], [8., 2., 11.], 0.42, BIRCH);
}

fn spruce(m: &mut Model, x: i32, z: i32) {
    let scale = 0.78 + (x * 3 + z * 5).rem_euclid(7) as f32 * 0.04;
    m.taper([8., 0., 8.], 2.4, 1.22, 8., 6, BARK);
    for (base, radius, height, paint) in [
        (4., 7.6, 10., [0.023, 0.122, 0.162]),
        (10., 6.2, 9., [0.029, 0.197, 0.22]),
        (15., 4.8, 10., [0.052, 0.31, 0.31]),
    ] {
        m.taper(
            [8., base * scale, 8.],
            radius,
            0.32,
            height * scale,
            8,
            paint,
        );
        m.taper(
            [8., (base + height * 0.52) * scale, 8.],
            radius * 0.52 + 0.2,
            0.32,
            (height * 0.48 + 0.55) * scale,
            8,
            FROST,
        );
    }
}

fn bench(m: &mut Model) {
    for x in [2., 14.] {
        for z in [5., 11.] {
            m.block([x, 2.5, z], [1.6, 5., 1.6], BARK);
        }
        m.block([x, 7.4, 4.1], [1.24, 6.8, 1.3], INK);
    }
    for z in [6., 8.6, 11.2] {
        m.block([8., 5.4, z], [15.6, 1.1, 2.37], AMBER);
    }
    for y in [8., 10.5] {
        m.block([8., y, 5.], [15.8, 2.15, 0.8], CEDAR);
        for x in [2., 14.] {
            m.block([x, y, 5.4], [0.55, 0.55, 0.28], BRASS);
        }
    }
}

fn finder(m: &mut Model) {
    for x in [4., 12.] {
        m.block([x, 0.42, 8.], [2.6, 0.84, 10.], INK);
        m.rod([x, 0.5, 4.], [x, 10., 8.], 0.89, BIRCH);
        m.rod([x, 0.5, 12.], [x, 10., 8.], 0.89, BIRCH);
    }
    m.block([8., 11., 8.], [13., 8.8, 3.], NIGHT);
    m.panel(
        [2., 2., 14., 10.],
        [
            [1.63, 15.2, 9.6],
            [1.63, 6.8, 9.6],
            [14.37, 6.8, 9.6],
            [14.37, 15.2, 9.6],
        ],
    );
    for (z, r, paint) in [
        (9.5, 3.12, INK),
        (10.1, 2.66, BRASS),
        (10.7, 2.2, WATER),
        (11.3, 1.58, FROST),
    ] {
        m.rod([8., 11., z], [8., 11., z + 0.61], r, paint);
    }
}

fn buoy(m: &mut Model) {
    for (y, r, s, h, paint) in [
        (0., 5., 5.8, 1.2, WATER),
        (1.2, 3.4, 4., 1.25, INK),
        (2.45, 4., 3.9, 2., PENNANT),
        (4.45, 3.9, 3.8, 2., CREAM),
        (6.45, 3.8, 1.34, 3., PENNANT),
        (9.45, 1.34, 0.74, 1.6, BRASS),
    ] {
        m.taper([8., y, 8.], r, s, h, 8, paint);
    }
}

// Each of the three adjacent drawings owns a length of the hull. The
// gunwale, paint stripe, chine and inner floor meet the next section
// exactly at a shared edge. All measurements are local to a single square.
fn canoe(m: &mut Model, glyph: u16) {
    let station = |x: f32, w: f32, keel: f32, rail: f32| {
        let point = |y, z| [x, y, 8. + z];
        let stripe = rail - 1.28;
        [
            point(keel, 0.54 * w),
            point(stripe, 0.95 * w),
            point(rail, w),
            point(rail, w - 0.57),
            point(stripe, 0.95 * w - 0.57),
            point(keel + 0.52, 0.54 * w - 0.26),
            point(keel + 0.52, 0.26 - 0.54 * w),
            point(stripe, 0.57 - 0.95 * w),
            point(rail, 0.57 - w),
            point(rail, -w),
            point(stripe, -0.95 * w),
            point(keel, -0.54 * w),
        ]
    };
    let bow = |x| station(x, 0.92, 2.5, 9.);
    let shoulder = |x| station(x, 4.6, 0.5, 6.42);
    let beam = |x| station(x, 6.72, 0., 5.58);
    let sections = match glyph {
        160 => [bow(0.), shoulder(8.), beam(16.)],
        164 => [beam(0.), station(8., 7.26, 0., 5.4), beam(16.)],
        _ => [beam(0.), shoulder(8.), bow(16.)],
    };
    for [a, b] in [[sections[0], sections[1]], [sections[1], sections[2]]] {
        for i in 0..12 {
            let k = (i + 1) % 12;
            let paint = match i {
                0 | 10 => PENNANT,
                1 | 9 => CREAM,
                2 | 8 => BIRCH,
                5 | 11 => BARK,
                _ => CEDAR,
            };
            m.face([a[i], b[i], b[k], a[k]], paint);
        }
    }
    if glyph == 164 {
        for x in [3.5, 12.5] {
            m.block([x, 5.53, 8.], [2.35, 0.73, 13.8], BIRCH);
            for z in [2., 14.] {
                m.block([x, 5.93, z], [0.55, 0.16, 0.55], BARK);
            }
        }
    } else {
        let end = if glyph == 160 {
            sections[0]
        } else {
            sections[2]
        };
        for [p, q, r, s] in [[0, 1, 10, 11], [1, 2, 9, 10]] {
            let mut cap = [end[p], end[q], end[r], end[s]];
            if glyph == 168 {
                cap.reverse();
            }
            m.face(cap, AMBER);
        }
        m.block([8., 6.48, 8.], [1.52, 0.5, 9.2], BIRCH);
    }
}
