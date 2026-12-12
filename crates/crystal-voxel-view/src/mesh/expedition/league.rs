//! The Ely registration lodge and Casey's processional aisle.
//! The first edition uses the Echoes metatiles. The lodge renovation kept
//! the banks and assigned complete new drawings to previously unused glyphs.

use super::{Model, Paint, Site};

const MIDNIGHT: Paint = [0.027, 0.047, 0.10];
const WALNUT: Paint = [0.146, 0.054, 0.047];
const CEDAR: Paint = [0.43, 0.144, 0.056];
const HONEY: Paint = [0.72, 0.34, 0.11];
const BRASS: Paint = [0.94, 0.49, 0.094];
const GOLD: Paint = [1., 0.75, 0.26];
const IVORY: Paint = [1., 0.88, 0.61];
const GLASS: Paint = [0.25, 0.85, 0.77];
const ENAMEL: Paint = [0.031, 0.31, 0.31];
const SLATE: Paint = [0.108, 0.157, 0.243];
const OXIDE: Paint = [0.68, 0.105, 0.06];

const ART: [f32; 4] = [0., 0., 16., 16.];

pub(super) fn build(m: &mut Model, s: Site) {
    match s.atlas {
        "mn_echo_league" => match (s.id, s.q) {
            (0x40..=0x42, 0 | 1) => window(m, s.id == 0x41),
            (0x40, 2) | (0x42, 3) => lantern(m, 7.),
            (0x43, 0) | (0x45, 1) => standard(m, ENAMEL),
            (0x43, 2) | (0x45, 3) => lantern(m, 4.5),
            (0x43..=0x45, 2 | 3) => desk(m, s.x),
            (0x46, 0) | (0x48, 1) => bookend(m),
            (0x46..=0x48, 0 | 1) => cabinet(m, s.x),
            (0x46, 2) | (0x48, 3) => lantern(m, 2.5),
            (0x49.., _) => match s.glyph {
                160 => desk(m, s.x),
                164 => bookend(m),
                168 => lantern(m, if s.z == 7 { 2.5 } else { 6. }),
                172 | 176 | 180 | 184 => cabinet(m, 3 + i32::from((s.glyph - 172) / 4)),
                188 | 228 => window(m, false),
                224 if s.z == 0 => m.wall(WALNUT, HONEY, BRASS),
                224 => bookend(m),
                _ => {}
            },
            _ => {}
        },
        "mn_echo_champion" => match (s.id, s.q) {
            (0x41..=0x44, 0 | 1) => window(m, matches!(s.x, 2 | 7)),
            (0x41..=0x44, _) if matches!(s.x, 0 | 3 | 6 | 9) => pier(m),
            (0x41..=0x44, _) => sill(m),
            (0x45..=0x48, 0 | 1) => {
                let silk = match s.z {
                    6 => ENAMEL,
                    10 => OXIDE,
                    14 => [0.24, 0.13, 0.42],
                    18 => [0.042, 0.27, 0.46],
                    _ => BRASS,
                };
                standard(m, silk);
            }
            (0x45..=0x48, _) => lantern(m, 4.5),
            (0x4a.., _) => match s.glyph {
                25 | 84 => lantern(m, 6.),
                29 | 80 if s.z == 0 => window(m, s.glyph == 80),
                44 => pier(m),
                29 | 40 => sill(m),
                76 => buoy(m, 0.),
                _ => {}
            },
            _ => {}
        },
        "mn_ely_register" if s.z == 0 => window(m, false),
        "mn_ely_register" => sill(m),
        _ => {}
    }
}

// A clerestory with an inset panorama. Each bay has a stepped lintel and
// the central two rise above the wall. Leave the artwork continuous at seams.
fn window(m: &mut Model, high: bool) {
    let top = if high { 31. } else { 27. };
    m.block([8., top / 2., 4.], [16., top, 8.], MIDNIGHT);
    m.block([8., 4., 8.5], [16., 8., 2.], WALNUT);
    for x in [4., 12.] {
        m.block([x, 4., 9.6], [7.35, 6.1, 0.5], CEDAR);
        m.block([x, 4., 9.9], [6., 4.85, 0.3], WALNUT);
    }
    m.block([8., 7.5, 9.3], [16., 1., 3.4], HONEY);
    m.block([8., 8.18, 9.3], [16., 0.36, 3.6], BRASS);
    m.panel(
        ART,
        [
            [0., 24.5, 8.1],
            [0., 8., 8.1],
            [16., 8., 8.1],
            [16., 24.5, 8.1],
        ],
    );
    for x in [0.47, 15.53] {
        m.block([x, 16.5, 8.6], [0.94, 16.2, 1.5], HONEY);
        m.block([x, 16.5, 9.4], [0.3, 16., 0.24], GOLD);
    }
    for (y, h, d, paint) in [
        (24.6, 0.7, 10., BRASS),
        (25.55, 1.2, 11., WALNUT),
        (26.6, 0.9, 11.8, CEDAR),
        (27.27, 0.45, 12., HONEY),
    ] {
        m.block([8., y, d / 2.], [16., h, d], paint);
    }
    if high {
        for x in [2., 6., 10., 14.] {
            m.block([x, 29.2, 8.5], [2.55, 3.1, 1.35], ENAMEL);
            m.block([x, 29.4, 9.25], [0.7, 2., 0.3], GLASS);
        }
        m.block([8., 31., 5.], [16., 0.9, 10.], BRASS);
        m.block([8., 31.9, 5.4], [16., 0.9, 10.8], WALNUT);
    }
}

fn sill(m: &mut Model) {
    m.block([8., 2.4, 4.], [16., 4.8, 8.], SLATE);
    m.block([8., 5., 4.5], [16., 0.9, 9.], MIDNIGHT);
    m.block([8., 5.6, 4.6], [16., 0.3, 9.2], BRASS);
    m.print(ART, [0.5, 0.5, 15.5, 8.7], 5.8);
}

// Fluted pilasters at the Hall of Fame threshold. The narrow open passage
// between them belongs entirely to the animated doors.
fn pier(m: &mut Model) {
    m.block([8., 1.25, 8.], [14., 2.5, 14.], MIDNIGHT);
    for (y, bottom, top, h, paint) in [
        (2.5, 7., 5.7, 1.5, SLATE),
        (4., 5.8, 5.8, 0.9, BRASS),
        (4.9, 5., 4., 15., ENAMEL),
        (19.9, 4.6, 5.2, 1.1, BRASS),
        (21., 5.1, 6.6, 2., SLATE),
        (23., 6.8, 6.8, 0.9, GOLD),
        (23.9, 6.5, 3.5, 2.6, MIDNIGHT),
        (26.5, 2., 3.55, 3.6, GLASS),
        (30.1, 3.55, 0.18, 5., IVORY),
    ] {
        m.taper([8., y, 8.], bottom, top, h, 8, paint);
    }
    for i in 0..8 {
        let (x, z) = (std::f32::consts::FRAC_PI_4 * i as f32).sin_cos();
        m.rod(
            [8. + 5. * x, 4.7, 8. + 5. * z],
            [8. + 4. * x, 20., 8. + 4. * z],
            0.4,
            HONEY,
        );
    }
}

// The pennant wraps around two timber uprights and leaves the centre open.
// A folded brass star sits on the crossbar over the original embroidered silk.
fn standard(m: &mut Model, silk: Paint) {
    m.block([8., 1.15, 8.], [15., 2.3, 12.], MIDNIGHT);
    m.block([8., 2.6, 8.], [14., 0.65, 11.], BRASS);
    for x in [2., 14.] {
        m.block([x, 12., 8.], [2., 19., 2.45], WALNUT);
        m.block([x, 12., 9.22], [0.7, 17., 0.4], HONEY);
        for y in [4., 19.6, 22.] {
            m.block([x, y, 8.], [2.5, 1.2, 3.1], BRASS);
        }
        m.taper([x, 22.6, 8.], 1.25, 0.12, 2., 6, GOLD);
    }
    m.rod([0.6, 20.7, 10.], [15.4, 20.7, 10.], 0.72, GOLD);
    m.block([8., 13., 10.], [12.5, 15., 0.72], silk);
    m.panel(
        ART,
        [
            [2.8, 19., 10.5],
            [2.8, 6.6, 10.5],
            [13.2, 6.6, 10.5],
            [13.2, 19., 10.5],
        ],
    );
    for x in [3., 5.5, 8., 10.5, 13.] {
        m.block([x, 4.8, 10.], [1.48, 1.6, 0.5], BRASS);
    }
    m.block([8., 21., 11.], [2.6, 2.6, 1.8], BRASS);
    for (dx, dy) in [(0., 1.), (-1., 0.), (0., -1.), (1., 0.)] {
        m.face(
            [
                [8., 21., 12.4],
                [8. + dy, 21. - dx, 11.55],
                [8. + 4. * dx, 21. + 4. * dy, 11.52],
                [8. - dy, 21. + dx, 11.55],
            ],
            if dy + dx > 0. { IVORY } else { BRASS },
        );
    }
}

fn lantern(m: &mut Model, post: f32) {
    m.taper([8., 0., 8.], 6., 5., 1.5, 8, MIDNIGHT);
    m.taper([8., 1.5, 8.], 4.7, 3., 1., 8, BRASS);
    m.taper([8., 2.5, 8.], 2.8, 2., post, 8, ENAMEL);
    let y = 2.5 + post;
    for (base, bottom, top, height, tint) in [
        (0., 3.5, 4.7, 1.2, MIDNIGHT),
        (1.2, 4., 4.1, 0.55, BRASS),
        (1.75, 3.4, 3.75, 5., IVORY),
        (6.75, 4.9, 5.15, 0.65, BRASS),
        (7.4, 5.15, 1.1, 3.1, ENAMEL),
        (10.5, 1.18, 0.3, 1.5, GOLD),
    ] {
        m.taper([8., y + base, 8.], bottom, top, height, 8, tint);
    }
    for dx in [-2.58, 2.58] {
        for dz in [-2.58, 2.58] {
            m.block([8. + dx, y + 4.2, 8. + dz], [0.56, 5.3, 0.56], MIDNIGHT);
        }
    }
}

// The clerk stands behind bay five. Keep the sight line above that bay
// open, with the register to the left and the service bell on the right.
fn desk(m: &mut Model, bay: i32) {
    m.block([8., 0.7, 8.], [16., 1.4, 13.], WALNUT);
    m.block([8., 4.5, 8.], [16., 6.2, 11.], CEDAR);
    m.block([8., 4.55, 13.65], [13.7, 4.95, 0.4], WALNUT);
    m.block([8., 4.55, 13.91], [12.7, 4.18, 0.24], ENAMEL);
    m.panel(
        [0., 8., 16., 16.],
        [
            [2., 6.45, 14.1],
            [2., 2.65, 14.1],
            [14., 2.65, 14.1],
            [14., 6.45, 14.1],
        ],
    );
    for x in [0.75, 15.25] {
        m.block([x, 4.45, 13.6], [1., 6.2, 1.7], HONEY);
    }
    m.block([8., 7.9, 8.], [16., 0.72, 14.], BRASS);
    m.block([8., 8.75, 8.], [16., 1., 15.], WALNUT);
    m.block([8., 9.5, 8.], [16., 0.5, 14.6], HONEY);
    m.print([0., 0., 16., 8.], [0., 1.4, 16., 6.5], 9.82);
    match bay {
        3 => {
            for (z, paint) in [(7., ENAMEL), (10., OXIDE), (13., BRASS)] {
                m.rod([3., 11., z], [13., 11., z], 1.27, IVORY);
                m.rod([7., 11., z], [9., 11., z], 1.38, paint);
            }
        }
        4 => {
            m.block([8., 10., 9.], [13., 0.5, 9.2], OXIDE);
            for x in [5., 11.] {
                m.block([x, 10.57, 9.], [5.7, 0.7, 8.6], IVORY);
                for i in 0..4 {
                    m.block([x, 11., 6.6 + 1.55 * i as f32], [4., 0.18, 0.5], SLATE);
                }
            }
            m.block([8., 10.55, 13.5], [0.8, 0.55, 3.4], OXIDE);
        }
        6 => {
            for (y, bottom, top, height, tint) in [
                (9.75, 4.1, 3.65, 1.15, MIDNIGHT),
                (10.9, 3.45, 2.7, 1.95, BRASS),
                (12.85, 2.7, 1., 1.1, GOLD),
                (13.95, 0.55, 0.55, 0.76, MIDNIGHT),
                (14.71, 1.3, 1., 0.65, GOLD),
            ] {
                m.taper([8., y, 10.], bottom, top, height, 10, tint);
            }
        }
        _ => {}
    }
}

fn bookend(m: &mut Model) {
    m.block([8., 0.8, 8.], [15., 1.6, 13.], WALNUT);
    m.block([8., 4., 8.], [13.75, 4.8, 11.], CEDAR);
    m.block([8., 6.7, 8.], [14., 0.6, 12.], BRASS);
    m.block([8., 7.6, 8.], [15., 1.2, 13.], WALNUT);
    m.print(ART, [1.25, 2.25, 14.75, 13.75], 8.26);
    for x in [2., 14.] {
        m.block([x, 8.62, 8.], [0.7, 0.85, 11.], BRASS);
    }
}

// Low models along the visitor side tell the four trials in order. The
// original floor art remains as the enamel panel under the objects.
fn cabinet(m: &mut Model, bay: i32) {
    m.block([8., 0.6, 8.], [16., 1.2, 12.], MIDNIGHT);
    m.block([8., 2.52, 8.], [16., 2.64, 11.], WALNUT);
    m.block([8., 2.52, 13.6], [13., 1.48, 0.3], CEDAR);
    m.block([8., 4., 8.], [16., 0.4, 13.], BRASS);
    m.block([8., 4.48, 8.], [16., 0.56, 13.5], ENAMEL);
    m.print(ART, [1., 1.9, 15., 14.1], 4.83);
    match bay {
        3 => nest(m),
        4 => jack(m),
        5 => crescent(m),
        6 => buoy(m, 4.84),
        _ => {}
    }
}

fn nest(m: &mut Model) {
    m.taper([8., 4.84, 8.], 3., 5.6, 2.45, 10, CEDAR);
    for i in 0..10 {
        let peg = |n: usize, y| {
            let (x, z) = (std::f32::consts::TAU * n as f32 / 10.).sin_cos();
            [8. + x * 5.85, y, 8. + z * 5.85]
        };
        m.rod(
            peg(i, 7.05),
            peg(i + 2, 8.4),
            0.58,
            if i % 2 == 0 { HONEY } else { BRASS },
        );
    }
    for (x, z, paint) in [(5.9, 9., IVORY), (10.1, 9., GLASS), (8., 5.8, IVORY)] {
        m.taper([x, 7.29, z], 1.3, 1.72, 1.65, 8, paint);
        m.taper([x, 8.94, z], 1.72, 0.7, 1.65, 8, paint);
    }
}

fn jack(m: &mut Model) {
    m.block([8., 5.24, 8.], [11., 0.85, 8.], MIDNIGHT);
    for z in [5.7, 10.3] {
        for side in [-1., 1.] {
            let x = 8. + side * 4.6;
            m.rod([x, 5.6, z], [8. + side * 3.25, 11., z], 0.77, OXIDE);
            m.rod([x, 5.9, z], [8., 9.5, z], 0.39, BRASS);
        }
        m.block([8., 11., z], [10., 1.3, 1.6], HONEY);
    }
    m.rod([8., 9.55, 4.1], [8., 9.55, 11.9], 1., SLATE);
    m.rod([8., 9.55, 6.85], [8., 9.55, 9.15], 2.28, BRASS);
    m.rod([8., 9.55, 11.81], [8., 9.55, 12.3], 1.2, GOLD);
}

// Closed crescent cut from a thick slab of brass, with an open bite on
// the right and two different radii instead of a flat disk.
fn crescent(m: &mut Model) {
    m.taper([8., 4.84, 8.], 4.6, 3., 1., 8, MIDNIGHT);
    m.taper([8., 5.84, 8.], 2., 1.1, 1., 8, BRASS);
    let section = |i: usize| {
        let t = i as f32 / 12.;
        let (y, x) = (1.15 + 3.98 * t).sin_cos();
        let (v, u) = (1.64 + 3.0 * t).sin_cos();
        let outer = [8. + 4.7 * x, 11.2 + 4.7 * y];
        let inner = [10. + 3.75 * u, 11.2 + 3.75 * v];
        [
            [outer[0], outer[1], 9.5],
            [inner[0], inner[1], 9.5],
            [inner[0], inner[1], 6.5],
            [outer[0], outer[1], 6.5],
        ]
    };
    for i in 0..12 {
        let a = section(i);
        let b = section(i + 1);
        for j in 0..4 {
            let k = (j + 1) % 4;
            m.face([a[j], b[j], b[k], a[k]], [GOLD, BRASS, GOLD, IVORY][j]);
        }
    }
    m.face(section(0), GOLD);
    let mut end = section(12);
    end.reverse();
    m.face(end, GOLD);
}

fn buoy(m: &mut Model, y: f32) {
    for (base, bottom, top, h, tint) in [
        (0., 4.8, 5., 0.7, ENAMEL),
        (0.7, 2.8, 3.4, 1.2, MIDNIGHT),
        (1.9, 3.4, 3.35, 2.1, OXIDE),
        (4., 3.35, 3.25, 2., IVORY),
        (6., 3.25, 1.45, 2.6, OXIDE),
        (8.6, 1.4, 1., 1.3, GOLD),
    ] {
        m.taper([8., y + base, 8.], bottom, top, h, 8, tint);
    }
}
