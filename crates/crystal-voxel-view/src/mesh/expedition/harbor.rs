//! The Lake Superior shipwright's bench, the survey depot, and the farmhouse.
//! Keep each slice of shared furniture inside its own collision square. The
//! work orders, cable splice and diaries still use their live atlas drawings.

use super::{Model, Paint, Site};

const IRON: Paint = [0.033, 0.053, 0.084];
const LAKE: Paint = [0.038, 0.22, 0.32];
const GLASS: Paint = [0.15, 0.72, 0.79];
const OXIDE: Paint = [0.72, 0.085, 0.038];
const WALNUT: Paint = [0.16, 0.057, 0.031];
const CEDAR: Paint = [0.41, 0.145, 0.057];
const MAPLE: Paint = [0.68, 0.372, 0.143];
const GOLD: Paint = [0.96, 0.56, 0.115];
const LINEN: Paint = [0.93, 0.84, 0.61];
const ENAMEL: Paint = [0.88, 0.945, 0.93];
const DRAWING: [f32; 4] = [0., 0., 16., 16.];

pub(super) fn build(m: &mut Model, s: Site) {
    match (s.atlas, s.id) {
        ("mn_echo_farm", 0x41..=0x46) => {
            m.wall(MAPLE, WALNUT, GOLD);
            if matches!(s.x, 0 | 3 | 8) {
                wheat(m);
            }
        }
        ("mn_echo_farm", 0x4c..=0x4f) => breakfast(m, s.id),
        ("mn_echo_harbor", 0x41..=0x43) => {
            m.wall(LAKE, IRON, GOLD);
            if s.x == 4 {
                life_ring(m);
            }
        }
        ("mn_echo_harbor", 0x50) => signal_desk(m, s.q),
        ("mn_echo_harbor", 0x45 | 0x46 | 0x4b | 0x4c | 0x51 | 0x52) => dry_dock(m, s),
        ("mn_echo_depot", 0x45) => archive(m, s.q),
        ("mn_echo_depot", 0x46 | 0x47) => survey(m, s),
        ("mn_echo_depot", 0x40..=0x44) => {
            m.wall([0.19, 0.319, 0.33], LAKE, GOLD);
            if matches!(s.x, 4 | 19) {
                clock(m);
            }
        }
        _ => {}
    }
}

fn wheat(m: &mut Model) {
    m.block([8., 4.9, 6.4], [13., 1., 6.], CEDAR);
    for x in [3., 13.] {
        m.rod([x, 1.2, 3.2], [x, 4.45, 8.2], 0.53, WALNUT);
    }
    m.taper([8., 5.4, 6.5], 1.8, 2.38, 2.75, 8, LAKE);
    m.taper([8., 8.15, 6.5], 2.38, 1.35, 1.45, 8, GLASS);
    m.taper([8., 9.6, 6.5], 1.55, 1.55, 0.6, 8, LINEN);
    for i in -2..=2 {
        let dx = i as f32;
        let stalk = [8. + dx * 1.57, 14.8 - dx.abs(), 6.6 + dx * 0.55];
        m.rod([8. + dx * 0.28, 10.1, 6.6], stalk, 0.16, MAPLE);
        m.rod(
            stalk,
            [stalk[0] + dx * 0.72, stalk[1] + 3.1, stalk[2]],
            0.67,
            GOLD,
        );
    }
}

fn breakfast(m: &mut Model, id: u16) {
    let (leg, cloth) = if id & 1 == 0 {
        (2.5, 12.5)
    } else {
        (13.5, 3.5)
    };
    let z = if id < 0x4e { 2.5 } else { 13.5 };
    m.taper([leg, 0., z], 0.9, 1.25, 5., 8, WALNUT);
    m.taper([leg, 0.55, z], 1.18, 1.18, 0.54, 8, GOLD);
    m.block([8., 4.5, z], [16., 1.43, 1.35], WALNUT);
    m.block([leg, 4.5, 8.], [1.35, 1.43, 16.], WALNUT);
    m.block([8., 5.45, 8.], [16., 1.1, 16.], MAPLE);
    // A two-colour woven runner crosses the centre seam. At the ends it
    // wraps around the table edge and hangs between the turned legs.
    m.block([cloth, 6.09, 8.], [7., 0.18, 16.], OXIDE);
    let end = if id < 0x4e { 0.27 } else { 15.73 };
    m.block([cloth, 4.5, end], [7., 3., 0.44], OXIDE);
    for dx in [-2.56, 2.56] {
        m.block([cloth + dx, 6.2, 8.], [0.5, 0.09, 16.], LINEN);
        m.block([cloth + dx, 4.53, end], [0.5, 3.04, 0.53], LINEN);
    }
    match id {
        0x4c | 0x4f => {
            m.taper([8., 6.18, 8.], 4.5, 5.76, 0.85, 12, ENAMEL);
            m.taper([8., 7.03, 8.], 5.26, 5.26, 0.15, 12, LAKE);
            m.taper([8., 7.18, 8.], 4.87, 4.87, 0.07, 12, LINEN);
            for i in 0..3 {
                let y = 7.25 + i as f32 * 0.83;
                m.taper(
                    [8., y, 8.],
                    3.58,
                    3.36,
                    0.83,
                    10,
                    if i == 1 { MAPLE } else { CEDAR },
                );
            }
            m.block([8., 10.05, 8.], [2.74, 0.62, 2.42], GOLD);
        }
        0x4d => {
            m.taper([6., 6.18, 9.], 2.62, 2.62, 4.34, 10, [0.44, 0.041, 0.111]);
            m.taper([6., 7.37, 9.], 2.66, 2.66, 2., 10, LINEN);
            m.taper([6., 10.52, 9.], 2.77, 2.77, 0.91, 10, OXIDE);
            mug(m, 12., 4., LAKE);
        }
        _ => {
            m.rod([5.8, 8.4, 7.5], [11.1, 8.4, 7.5], 2.4, MAPLE);
            for x in [6.65, 8.72, 10.77] {
                m.rod([x - 0.55, 10.49, 6.23], [x + 0.28, 10.49, 8.8], 0.34, LINEN);
            }
            mug(m, 3.1, 12.3, OXIDE);
        }
    }
}

fn mug(m: &mut Model, x: f32, z: f32, color: Paint) {
    m.taper([x, 6., z], 1.76, 2.13, 3.4, 10, color);
    m.taper([x, 9.4, z], 2.13, 2.13, 0.4, 10, ENAMEL);
    m.taper([x, 9.8, z], 1.78, 1.78, 0.08, 10, WALNUT);
    for y in [7., 8.62] {
        m.block([x + 2.39, y, z], [1.85, 0.53, 0.66], color);
    }
    m.block([x + 3.21, 7.81, z], [0.61, 2.15, 0.66], color);
}

fn life_ring(m: &mut Model) {
    m.rod([8., 22., 3.1], [8., 18., 4.6], 0.35, GOLD);
    let rim = |i: i32| {
        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_8).sin_cos();
        [8. + cos * 5., 13. + sin * 5., 4.6]
    };
    for i in 0..16 {
        m.rod(
            rim(i),
            rim(i + 1),
            1.24,
            if i % 4 == 0 { ENAMEL } else { OXIDE },
        );
    }
}

fn dry_dock(m: &mut Model, s: Site) {
    let west = matches!(s.id, 0x45 | 0x4b | 0x51);
    let leg = if west { 1.6 } else { 14.4 };
    m.block([leg, 3.94, 8.], [1.5, 2., 16.], IRON);
    m.block([8., 5.4, 8.], [16., 1.2, 16.], CEDAR);
    for z in [2., 6., 10., 14.] {
        m.block([8., 6.08, z], [16., 0.16, 3.86], MAPLE);
    }
    m.block([leg, 2.4, 2.05], [1.92, 4.8, 1.92], LAKE);
    m.block([leg, 0.49, 2.05], [2.46, 0.98, 2.46], IRON);
    m.block([leg, 4.04, 2.05], [2.06, 0.83, 2.06], GOLD);
    match s.z {
        5 => {
            let cord = if west { OXIDE } else { LAKE };
            m.taper([8., 6.16, 8.], 5.4, 5.4, 0.9, 12, WALNUT);
            for i in 0..4 {
                m.taper([8., 7.06 + i as f32 * 1.18, 8.], 4.73, 4.42, 1.18, 12, cord);
            }
            m.taper([8., 11.78, 8.], 5.4, 5.4, 0.91, 12, CEDAR);
            m.taper([8., 12.69, 8.], 1.79, 1.79, 0.16, 10, IRON);
        }
        6 => freighter(m, west),
        7 => {
            m.block([8., 6.32, 8.], [14., 0.32, 14.], IRON);
            m.print(DRAWING, [1.42, 1.42, 14.58, 14.58], 6.54);
            for x in [1., 15.] {
                m.rod([x, 6.35, 1.], [x, 6.35, 15.], 0.36, GOLD);
            }
        }
        _ => {
            m.block([8., 3., 13.5], [16., 3.6, 3.], LAKE);
            m.block([8., 3., 15.21], [14.5, 2.53, 0.46], IRON);
            m.block([8., 3., 15.66], [5., 0.89, 0.62], GOLD);
            m.block([8., 6.33, 8.], [13.9, 0.34, 12.4], LAKE);
            m.print(DRAWING, [1.5, 2.26, 14.5, 13.74], 6.56);
        }
    }
}

// A laker in two transverse sections. At the shared midship edge both
// sections have the same moulded beam and waterline.
fn freighter(m: &mut Model, stern: bool) {
    let stations = if stern {
        [(1., 2.6), (4., 3.84), (11., 4.14), (16., 4.14)]
    } else {
        [(0., 4.14), (8., 4.14), (12., 2.86), (15.58, 0.42)]
    };
    m.block([8., 6.66, 8.], [15.4, 1., 11.], IRON);
    for x in [4., 12.] {
        m.block([x, 7.65, 8.], [1.6, 1., 8.5], GOLD);
    }
    for &[left, right] in stations.array_windows() {
        let point = |(x, beam): (f32, f32), (y, scale): (f32, f32), sign: f32| {
            [x, y, 8. + beam * scale * sign]
        };
        let keel = (8.15, 0.62);
        let chine = (9.74, 0.93);
        let rail = (11.51, 1.);
        let deck = (12., 1.);
        for (lo, hi, color) in [
            (keel, chine, IRON),
            (chine, rail, OXIDE),
            (rail, deck, LINEN),
        ] {
            for (a, b, side) in [(left, right, 1.), (right, left, -1.)] {
                m.face(
                    [
                        point(a, hi, side),
                        point(a, lo, side),
                        point(b, lo, side),
                        point(b, hi, side),
                    ],
                    color,
                );
            }
        }
        m.face(
            [
                point(left, deck, -1.),
                point(left, deck, 1.),
                point(right, deck, 1.),
                point(right, deck, -1.),
            ],
            LAKE,
        );
        m.face(
            [
                point(left, keel, 1.),
                point(left, keel, -1.),
                point(right, keel, -1.),
                point(right, keel, 1.),
            ],
            IRON,
        );
    }
    let (x, width) = if stern { stations[0] } else { stations[3] };
    let d = if stern { -width } else { width };
    for (low, high, a, b, color) in [
        (8.15, 9.74, 0.62, 0.93, IRON),
        (9.74, 11.51, 0.93, 1., OXIDE),
        (11.51, 12., 1., 1., LINEN),
    ] {
        m.face(
            [
                [x, high, 8. + d * b],
                [x, low, 8. + d * a],
                [x, low, 8. - d * a],
                [x, high, 8. - d * b],
            ],
            color,
        );
    }
    for x in if stern {
        [9.2, 11.9, 14.6]
    } else {
        [1.4, 4.1, 6.8]
    } {
        m.block([x, 12.48, 8.], [2.16, 0.96, 5.6], MAPLE);
        m.block([x, 12.95, 8.], [0.52, 0.16, 5.64], LINEN);
    }
    if stern {
        m.block([4.7, 13.35, 8.], [4.82, 2.7, 4.87], ENAMEL);
        m.block([4.7, 14.79, 8.], [5.12, 0.45, 5.34], IRON);
        m.taper([4.7, 15., 8.], 1.59, 1.46, 2.75, 8, OXIDE);
        m.taper([4.7, 17.75, 8.], 1.46, 1.46, 1.24, 8, IRON);
        m.taper([4.7, 16.34, 8.], 1.59, 1.59, 0.54, 8, LINEN);
    } else {
        m.block([10.42, 13.51, 8.], [3.9, 3.02, 4.73], LINEN);
        m.block([10.42, 15.51, 8.], [4.32, 1.11, 5.44], IRON);
        m.block([10.42, 16.24, 8.], [4.95, 0.6, 5.76], ENAMEL);
        for x in [9., 10.42, 11.84] {
            m.block([x, 15.51, 10.75], [0.99, 0.74, 0.17], GLASS);
        }
        m.rod([10.42, 16.45, 8.], [10.42, 20., 8.], 0.21, GOLD);
        m.block([9.12, 19.13, 8.], [2.7, 1.28, 0.25], OXIDE);
    }
}

fn cabinet(m: &mut Model, body: Paint) {
    m.block([8., 0.62, 8.], [14., 1.24, 14.], IRON);
    m.block([8., 3.86, 8.], [15.5, 5.24, 14.], body);
    for y in [2.53, 5.06] {
        m.block([8., y, 15.24], [14., 2.21, 0.52], WALNUT);
        m.block([8., y, 15.71], [4., 0.86, 0.44], GOLD);
    }
    m.block([8., 6.99, 8.], [16., 1.02, 16.], MAPLE);
}

fn ledger(m: &mut Model) {
    m.block([8., 7.83, 8.], [14.8, 0.66, 14.8], WALNUT);
    m.block([8., 8.56, 8.], [14., 0.8, 14.], LINEN);
    m.print(DRAWING, [1.42, 1.42, 14.58, 14.58], 9.01);
    m.block([1.24, 8.8, 8.], [0.77, 0.58, 14.68], OXIDE);
    for z in [2.52, 4.5, 11.5, 13.48] {
        m.block([1.24, 9.14, z], [1.5, 0.38, 0.56], GOLD);
    }
}

// Keep the two authored logbook read faces at the front of the workstation.
fn signal_desk(m: &mut Model, q: u8) {
    cabinet(m, LAKE);
    match q {
        0 => receiver(m),
        1 => {
            m.taper([8., 7.5, 8.], 5., 4.37, 2.7, 10, IRON);
            m.taper([8., 10.2, 8.], 3.75, 3.75, 6.8, 10, GOLD);
            for x in [4., 12.] {
                m.rod([x, 10., 8.], [x, 17., 8.], 0.43, IRON);
            }
            m.taper([8., 17., 8.], 5., 2.7, 2.5, 10, OXIDE);
            m.taper([8., 19.5, 8.], 2.7, 2.7, 1.25, 10, IRON);
            m.rod([8., 20.71, 8.], [8., 22.12, 8.], 0.64, GOLD);
        }
        _ => ledger(m),
    }
}

fn receiver(m: &mut Model) {
    m.block([8., 11.81, 6.], [14.8, 8.62, 9.], IRON);
    m.block([6., 12.5, 10.58], [9., 5.83, 0.48], LAKE);
    m.panel(
        DRAWING,
        [
            [1.98, 15., 10.9],
            [1.98, 10., 10.9],
            [10., 10., 10.9],
            [10., 15., 10.9],
        ],
    );
    for y in [11., 14.15] {
        m.rod([12.8, y, 10.5], [12.8, y, 11.72], 1.2, GOLD);
    }
    m.rod([2.6, 16., 4.], [6.1, 24.3, 4.], 0.33, LINEN);
    m.block([8., 8.17, 13.2], [14., 1.34, 4.4], LAKE);
    for i in 0..6 {
        m.block(
            [2.5 + i as f32 * 2.2, 9.12, 13.2],
            [1.43, 0.68, 2.24],
            if i == 5 { OXIDE } else { ENAMEL },
        );
    }
}

fn archive(m: &mut Model, q: u8) {
    cabinet(m, CEDAR);
    match q {
        0 => {
            m.block([8., 7.93, 8.], [15., 0.86, 10.], WALNUT);
            for (i, color) in [OXIDE, LAKE, WALNUT, MAPLE, LAKE, OXIDE]
                .into_iter()
                .enumerate()
            {
                let x = 2.16 + i as f32 * 2.31;
                let h = 6.8 + (i % 3) as f32 * 1.2;
                m.block([x, 8.36 + h * 0.5, 8.], [2.18, h, 7.47], color);
                m.block([x, 10., 11.86], [1.7, 0.64, 0.34], GOLD);
                m.block([x, 6.4 + h, 11.86], [1.36, 1.7, 0.34], LINEN);
            }
        }
        1 => {
            for (x, z, height) in [(4., 9., 7.), (8.5, 6., 10.), (12., 10., 8.5)] {
                m.taper([x, 7.5, z], 2., 2., height, 8, LINEN);
                m.taper([x, 10., z], 2.12, 2.12, 1.82, 8, OXIDE);
                m.taper([x, 7.5 + height, z], 1.3, 1.3, 0.15, 8, MAPLE);
            }
        }
        _ => ledger(m),
    }
}

fn survey(m: &mut Model, s: Site) {
    cabinet(m, LAKE);
    if s.id == 0x47 || s.q == 0 {
        receiver(m);
    } else if s.q == 1 {
        for (x, z) in [(2.5, 3.), (13.5, 3.), (8., 14.)] {
            m.rod([x, 7.5, z], [8., 15., 8.], 0.66, MAPLE);
        }
        m.taper([8., 14.62, 8.], 3.4, 3.4, 1.6, 10, IRON);
        m.taper([8., 16.22, 8.], 1.82, 1.82, 2., 10, GOLD);
        m.rod([1., 17., 8.], [14.72, 20.43, 8.], 1.44, IRON);
        m.rod([5., 18., 8.], [13.6, 20.15, 8.], 2.17, GOLD);
        m.rod([13.6, 20.15, 8.], [14.7, 20.425, 8.], 2.43, LAKE);
        m.rod([14.7, 20.425, 8.], [14.92, 20.48, 8.], 1.84, GLASS);
    } else {
        ledger(m);
    }
}

fn clock(m: &mut Model) {
    m.rod([8., 13., 2.5], [8., 13., 4.65], 6.25, WALNUT);
    m.rod([8., 13., 4.65], [8., 13., 5.21], 5.68, GOLD);
    m.rod([8., 13., 5.21], [8., 13., 5.49], 5.16, LINEN);
    for (x, y) in [(8., 17.), (12., 13.), (8., 9.), (4., 13.)] {
        m.block([x, y, 5.54], [0.8, 0.8, 0.28], IRON);
    }
    m.rod([8., 13., 5.58], [5., 15.5, 5.58], 0.36, IRON);
    m.rod([8., 13., 5.83], [10.2, 14., 5.83], 0.45, OXIDE);
}
