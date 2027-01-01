//! Casework for the pulse lab, device line and rehab room. Each kit
//! spans its complete authored footprint in a local 16 by 16 square.

use super::{
    AMBER, CYAN, GLASS, GOLD, GREEN, Kind, Kit, MOBILITY, NAVY, PEARL, PULSE, Paint, STEEL, TEAL,
    TRACE, WHITE, base, cabinet, plans, screen,
};

const RED: Paint = [0.81, 0.061, 0.042];
const INK: Paint = [0.012, 0.043, 0.083];
const COPPER: Paint = [0.73, 0.21, 0.062];

/// Give the cabinet a standing work height without stretching the objects
/// on top. The backed-up benches on an island face the free end of the row.
pub(super) fn finish(k: &mut Kit<'_>, kind: Kind, start: usize) {
    let map = plans()[k.plot.plan].map.as_str();
    let turn = match kind {
        Kind::CutawayCase | Kind::TestSpools => -1,
        Kind::Consumables | Kind::Samples => 1,
        Kind::PartsTrays => 2,
        Kind::InstrumentCabinet if map == PULSE => 2,
        Kind::AuxiliaryMonitor if map == MOBILITY => 1,
        Kind::InstrumentCabinet if map == MOBILITY => -1,
        _ => 0,
    };
    let [cx, _, cz] = k.point([8., 0., 8.]);
    let rotate = |x: f32, z: f32| match turn {
        -1 => (-z, x),
        1 => (z, -x),
        2 => (-x, -z),
        _ => (x, z),
    };
    let mesh = &mut k.mesh.solid;
    for [x, y, z] in &mut mesh.positions[start..] {
        if !matches!(kind, Kind::MobilityScan) {
            *y += (0.52 * *y).min(3.822 * k.scale[1]);
        }
        let (dx, dz) = rotate(*x - cx, *z - cz);
        *x = cx + dx;
        *z = cz + dz;
    }
    for [x, _, z] in &mut mesh.normals[start..] {
        (*x, *z) = rotate(*x, *z);
    }
}

fn pad(k: &mut Kit<'_>, x: f32, z: f32, top: f32, color: Paint) {
    k.ring(
        [x, z],
        &[
            (1.45, top, NAVY),
            (1.45, top + 0.26, PEARL),
            (1.23, top + 0.41, WHITE),
            (0.68, top + 0.46, color),
            (0.56, top + 0.68, color),
            (0., top + 0.68, color),
        ],
    );
}

pub(super) fn electrodes(k: &mut Kit<'_>) {
    cabinet(k, TEAL);
    k.block([1.1, 14.9, 7.35, 7.7, 1., 14.7], INK);
    for (i, color) in [RED, GOLD, CYAN].into_iter().enumerate() {
        let x = 3.6 + 4.4 * i as f32;
        k.block([x - 1.96, x + 1.96, 7.7, 8.08, 2., 14.], TEAL);
        for z in [4., 8., 12.] {
            pad(k, x, z, 8.08, color);
        }
    }
}

pub(super) fn cutaway_case(k: &mut Kit<'_>) {
    cabinet(k, TEAL);
    // Open clamshell, two padded recesses, circuit and protective cover.
    k.block([1., 15., 7.35, 8.55, 2., 14.], NAVY);
    k.block([1.4, 14.6, 8.55, 8.74, 2.5, 13.6], GLASS);
    k.block([1., 15., 8.4, 16.4, 1.5, 2.4], TEAL);
    k.block([1.5, 14.5, 9., 15.8, 2.4, 2.66], INK);
    k.block([2., 7.7, 9.7, 15., 2.66, 3.1], WHITE);
    k.block([3., 6.7, 10.4, 14.4, 3.1, 3.25], GLASS);
    for x in [9., 10.5, 12.] {
        k.block([x, x + 0.63, 10., 14.5, 2.66, 3.2], GOLD);
    }
    k.block([2., 8.1, 8.74, 9.23, 4., 12.], GREEN);
    k.block([3.2, 6.9, 9.23, 9.94, 6., 9.], INK);
    for x in [2.45, 3.8, 5.15, 6.5] {
        k.block([x, x + 0.44, 9.23, 9.42, 9., 11.6], GOLD);
    }
    pad(k, 11.35, 8., 8.74, CYAN);
    for x in [2., 12.] {
        k.block([x, x + 1.7, 7.6, 8.4, 14., 14.35], STEEL);
    }
}

pub(super) fn consumables(k: &mut Kit<'_>) {
    cabinet(k, STEEL);
    k.block([1., 15., 7.35, 8., 1., 15.], NAVY);
    for i in 0..3 {
        let x = 3.5 + i as f32 * 4.5;
        for j in 0..3 {
            let z = 3.7 + j as f32 * 4.3;
            let cap = [CYAN, TEAL, GOLD][i];
            k.ring(
                [x, z],
                &[
                    (1.47, 8., GLASS),
                    (1.47, 10., WHITE),
                    (1.47, 12.1, GLASS),
                    (1.26, 12.6, cap),
                    (1.36, 12.8, cap),
                    (1.36, 13.4, cap),
                    (0., 13.4, cap),
                ],
            );
        }
    }
}

pub(super) fn probe(k: &mut Kit<'_>) {
    cabinet(k, TEAL);
    k.block([1.4, 14.6, 7.35, 8., 1., 14.4], NAVY);
    // Cantilever and lens suspended over the circular inspection pad.
    k.block([2., 4.2, 8., 17.5, 2.1, 5.7], STEEL);
    k.block([2., 11.6, 16.8, 18.5, 2.1, 5.7], TEAL);
    k.block([8., 11.6, 16.8, 18.5, 5.7, 9.6], TEAL);
    k.ring(
        [9.8, 7.8],
        &[
            (0., 13.4, CYAN),
            (0.8, 13.4, INK),
            (1.2, 14., WHITE),
            (1.3, 15.5, NAVY),
            (1.5, 16.8, NAVY),
        ],
    );
    k.ring(
        [9.8, 7.8],
        &[
            (3.85, 8., STEEL),
            (3.85, 8.64, PEARL),
            (3.3, 8.64, GLASS),
            (0., 8.64, GLASS),
        ],
    );
    pad(k, 9.8, 7.8, 8.64, GOLD);
    for z in [8., 10., 12.] {
        k.block([2., 4., 8., 8.6, z, z + 1.1], CYAN);
    }
}

pub(super) fn leads(k: &mut Kit<'_>) {
    cabinet(k, TEAL);
    k.block([1., 15., 7.35, 7.64, 1., 15.], GLASS);
    for (x, z, ink) in [(4.8, 5., RED), (11.1, 5., GOLD), (7.9, 11.35, CYAN)] {
        for r in [2.8, 2.1] {
            k.ring(
                [x, z],
                &[
                    (r, 7.64, ink),
                    (r, 8.12, ink),
                    (r - 0.46, 8.12, ink),
                    (r - 0.46, 7.64, ink),
                ],
            );
        }
        k.block([x - 0.23, x + 0.23, 7.64, 8.13, z - 2.1, z], ink);
        k.block([x - 0.56, x + 0.56, 7.64, 8.4, z - 0.5, z + 1.1], WHITE);
    }
}

pub(super) fn reader(k: &mut Kit<'_>) {
    cabinet(k, GREEN);
    k.block([1., 10.8, 7.35, 7.8, 1., 13.], GLASS);
    k.block([5., 7., 7.8, 11.4, 3., 6.4], STEEL);
    screen(k, [2., 9.8, 10., 18.3, 6.8], TRACE, true);
    k.block([2.1, 9.8, 7.8, 8.2, 8.5, 12.5], INK);
    for i in 0..8 {
        let a = 2.5 + i as f32 * 0.9;
        for z in [9., 10.1, 11.2] {
            k.block([a, a + 0.64, 8.2, 8.33, z, z + 0.72], WHITE);
        }
    }
    k.block([11.54, 14.7, 7.35, 8.4, 3., 13.], INK);
    k.block([11.54, 14.7, 8.4, 13., 3., 4.7], TEAL);
    k.block([11.54, 14.7, 12.7, 14., 4.7, 9.], STEEL);
    k.block([11.86, 14.4, 8.4, 8.75, 6., 12.], PEARL);
    for i in 0..6 {
        let a = 12.1 + i as f32 * 0.36;
        k.block([a, a + 0.14, 8.75, 8.81, 7.3, 10.4], INK);
    }
    k.block([11.63, 14.6, 8.85, 8.96, 8.41, 8.7], RED);
}

pub(super) fn coils(k: &mut Kit<'_>, test: bool) {
    cabinet(k, if test { TEAL } else { GREEN });
    k.block([0.9, 15.1, 7.35, 7.87, 1., 15.], INK);
    for (x, z, top) in [(4.65, 5.1, 14.), (11.3, 5.1, 13.), (8., 11.25, 11.8)] {
        let wire = if test { TEAL } else { COPPER };
        k.ring(
            [x, z],
            &[
                (3., 7.87, STEEL),
                (3., 8.41, PEARL),
                (2.53, 8.41, wire),
                (2.53, top, wire),
                (3., top, WHITE),
                (3., top + 0.58, PEARL),
                (1., top + 0.58, INK),
                (0., top + 0.58, INK),
            ],
        );
        for i in 0..4 {
            let y = 8.86 + i as f32 * 0.74;
            k.ring(
                [x, z],
                &[
                    (2.55, y, if test { CYAN } else { GOLD }),
                    (2.55, y + 0.15, STEEL),
                ],
            );
        }
    }
}

pub(super) fn samples(k: &mut Kit<'_>) {
    cabinet(k, AMBER);
    for (z, ink) in [(1.3, TEAL), (6., GOLD), (10.7, CYAN)] {
        k.block([1.5, 14.5, 7.35, 9.4, z, z + 3.8], NAVY);
        k.block([1.7, 14.3, 9.4, 9.94, z + 0.1, z + 3.7], WHITE);
        k.block([2.1, 4.1, 9.94, 10.1, z + 0.2, z + 3.6], ink);
        k.block([9.2, 13., 9.94, 10.1, z + 1., z + 2.5], GLASS);
    }
}

pub(super) fn inventory(k: &mut Kit<'_>, pulse: bool) {
    // The factory rack has access from the ends. Its long sides adjoin
    // the spool station and the cutaway wall, so omit the drawer fronts.
    if pulse {
        cabinet(k, TEAL);
    } else {
        base(k, GREEN);
    }
    for x in [0.55, 14.9] {
        for z in [1.3, 13.6] {
            k.block([x, x + 0.55, 7.35, 15.9, z, z + 1.1], STEEL);
        }
    }
    for row in 0..2 {
        let y = 7.35 + row as f32 * 4.45;
        k.block([0.55, 15.45, y, y + 0.52, 1.3, 14.7], NAVY);
        for col in 0..4 {
            let x = 0.99 + col as f32 * 3.55;
            let ink = if pulse {
                [TEAL, CYAN, TEAL, GLASS][col]
            } else {
                [GREEN, GOLD, GREEN, AMBER][col]
            };
            k.block([x, x + 3.23, y + 0.52, y + 3.62, 2.5, 13.5], WHITE);
            k.block([x, x + 3.23, y + 2.5, y + 3.1, 2.35, 13.6], ink);
            for z in [2.28, 13.64] {
                k.block([x + 0.6, x + 2.6, y + 1., y + 2., z, z + 0.16], GLASS);
            }
        }
    }
}

pub(super) fn line(k: &mut Kit<'_>) {
    base(k, GREEN);
    // The covered chamber takes the western half. A separate outfeed
    // carries the finished housings into a row of inspection gates.
    k.block([0.4, 8., 7.35, 8.6, 1., 14.8], NAVY);
    k.block([0.4, 8., 8.6, 18.1, 1., 2.], STEEL);
    for x in [0.4, 7.63] {
        k.block([x, x + 0.37, 8.6, 18.1, 2., 14.8], WHITE);
    }
    k.block([0.4, 8., 18.1, 19.1, 1., 14.8], WHITE);
    k.block([0.8, 7.6, 18.9, 19.4, 2., 13.8], GREEN);
    k.block([0.81, 7.6, 9.2, 17.8, 13.2, 13.6], GLASS);
    k.block([0.81, 7.6, 16.5, 17.1, 13.6, 13.8], CYAN);
    for i in 0..5 {
        let x = 1.15 + i as f32 * 1.32;
        k.block([x, x + 0.97, 10.3, 14.2, 13.6, 13.87], NAVY);
        k.block([x + 0.13, x + 0.84, 10.8, 11.6, 13.87, 13.97], TRACE);
        k.block([x + 0.36, x + 0.61, 11.6, 13.6, 13.87, 13.97], STEEL);
    }
    k.block([8., 15.65, 7.35, 8.7, 3., 13.], INK);
    for i in 0..13 {
        let x = 8.1 + i as f32 * 0.58;
        k.block([x, x + 0.34, 8.7, 8.96, 3.4, 12.6], STEEL);
    }
    for x in [8.6, 10.6, 12.6, 14.6] {
        k.block([x, x + 0.88, 8.96, 10.2, 5.1, 10.9], WHITE);
        k.block([x + 0.16, x + 0.72, 10.2, 10.46, 6.5, 9.5], TEAL);
    }
    for x in [10., 14.] {
        for z in [2., 13.] {
            k.block([x, x + 0.28, 7.35, 14., z, z + 1.], GREEN);
        }
        k.block([x, x + 0.28, 14., 14.73, 2., 14.], WHITE);
        k.block([x, x + 0.28, 13.47, 14., 4., 12.], CYAN);
    }
}
