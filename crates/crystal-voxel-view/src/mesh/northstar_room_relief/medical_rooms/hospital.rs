//! Rochester's ward uses the same solid wall returns and six treatment
//! islands as the classic scene. All dimensions are local to their owners.
use super::{CYAN, GLASS, GOLD, Kit, NAVY, PEARL, Paint, STEEL, TEAL};

const RED: Paint = [0.78, 0.056, 0.084];
const WINE: Paint = [0.31, 0.033, 0.06];
const CREAM: Paint = [0.97, 0.79, 0.56];
const MINT: Paint = [0.36, 0.78, 0.68];

pub(super) fn wall(k: &mut Kit<'_>) {
    let (x, z) = (k.plot.x, k.plot.z);
    if z == 1 && x == 15 {
        stairs(k);
        return;
    }
    if z == 12 && matches!(x, 1..=7 | 10..=16) {
        lounge(k, x);
        return;
    }
    let h = match z {
        0 => 28.,
        1 => 26.,
        12.. => 3.,
        _ => 5.5,
    };
    k.block([0., 16., 0., 1., 0., 16.], NAVY);
    k.block([0., 16., 1., h - 1., 0., 14.8], CREAM);
    k.block([0., 16., h - 1., h, 0., 15.1], RED);
    k.block([0., 16., h - 1.35, h - 1., 14.8, 15.2], GOLD);
    if z != 1 {
        return;
    }
    k.block([0., 16., 1., 6., 14.8, 15.3], TEAL);
    k.block([0., 16., 6., 6.8, 14.8, 15.7], MINT);
    if matches!(x, 2..=5 | 10..=13) {
        k.block([0., 16., 8., 23., 14.8, 15.1], NAVY);
        for a in [0.6, 8.2] {
            k.block([a, a + 7.1, 8.6, 22.4, 15.1, 15.3], GLASS);
            k.block([a, a + 7.1, 18.5, 22.4, 15.3, 15.4], TEAL);
            k.face(
                [
                    [a, 9., 15.45],
                    [a + 1., 9., 15.45],
                    [a + 7., 21., 15.45],
                    [a + 6., 21., 15.45],
                ],
                CYAN,
            );
        }
        k.block([0., 16., 18., 18.6, 15.3, 15.6], PEARL);
        k.block([0., 16., 7.6, 8.6, 14.8, 16.], PEARL);
        if matches!(x, 2 | 5 | 10 | 13) {
            let a = if matches!(x, 2 | 10) { 0. } else { 12. };
            for i in 0..4 {
                let b = a + i as f32;
                k.block(
                    [b, b + 1., 9., 24., 15.5, 15.8 + 0.18 * (i % 2) as f32],
                    if i % 2 == 0 { RED } else { WINE },
                );
            }
            k.block([a, a + 4., 12., 13., 15.8, 16.], GOLD);
        }
    } else if (7..=8).contains(&x) {
        k.block([0., 16., 8., 23., 14.8, 15.1], NAVY);
        k.block([0., 16., 8.7, 22.3, 15.1, 15.35], RED);
        let a = if x == 7 { 14. } else { 0. };
        k.block([a, a + 2., 10., 21., 15.35, 15.7], PEARL);
        let b = if x == 7 { 10.5 } else { 0. };
        k.block([b, b + 5.5, 13.5, 17.5, 15.35, 15.75], PEARL);
    }
}

fn stairs(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 26., 0., 0.6], NAVY);
    k.block([0., 16., 24.65, 25., 0.6, 16.], GOLD);
    k.block([0., 16., 25., 26., 0.6, 16.], RED);
    for i in 0..4 {
        let d = 4. * i as f32;
        let h = 2. * (4 - i) as f32;
        k.block([0., 16., 0., h, d, d + 4.], STEEL);
        k.block([0., 16., h - 0.45, h, d, d + 4.], PEARL);
    }
    // A single low red cord closes the staff entrance on the last step.
    for x in [0.9, 15.1] {
        k.block([x - 0.5, x + 0.5, 2., 8., 14., 15.], GOLD);
        k.block([x - 0.8, x + 0.8, 8., 9., 13.7, 15.3], GOLD);
    }
    for i in 0..8 {
        let u = (i as f32 - 3.5) / 3.5;
        let x = 1. + i as f32 * 1.75;
        let h = 5.5 + 2. * u * u;
        k.block([x, x + 1.75, h, h + 1., 14.1, 14.9], RED);
    }
}

fn lounge(k: &mut Kit<'_>, x: usize) {
    k.block([0., 16., 0., 0.4, 0., 16.], CREAM);
    // A low planter backs each station. Keep the three seats per bank
    // in front of open floor so people can actually sit down.
    if matches!(x, 1..=3 | 14..=16) {
        k.block([0., 16., 0.4, 1.6, 2., 14.], NAVY);
        k.block([0., 16., 1.6, 6., 1., 15.], TEAL);
        k.block([0., 16., 6., 6.6, 0.8, 15.2], CREAM);
        k.block([0., 16., 6.6, 6.7, 2., 14.], WINE);
        for (a, b, h) in [(3., 6., 11.), (8., 9., 12.5), (13., 6., 10.)] {
            k.ring(
                [a, b],
                &[
                    (2.7, 6.7, TEAL),
                    (3., h - 2., [0.12, 0.46, 0.16]),
                    (0., h, MINT),
                ],
            );
        }
        return;
    }
    if matches!(x, 7 | 10) {
        k.ring(
            [8., 8.],
            &[
                (4., 0.4, TEAL),
                (5., 6., CREAM),
                (5.35, 6.8, TEAL),
                (4.5, 7., NAVY),
                (0., 7., NAVY),
            ],
        );
        for [a, b, h] in [[5., 8., 12.], [11., 8., 11.], [8., 5., 15.], [8., 11., 13.]] {
            k.ring(
                [a, b],
                &[
                    (0.5, 7., TEAL),
                    (3., h - 2., [0.12, 0.46, 0.16]),
                    (0., h, MINT),
                ],
            );
        }
        return;
    }
    for a in [2., 13.] {
        k.block([a, a + 1., 0.4, 5., 2., 14.], NAVY);
    }
    k.block([0.6, 15.4, 4., 5., 1., 15.], WINE);
    k.block([1., 15., 5., 7., 1.2, 13.], RED);
    k.block([1., 15., 5., 12., 13., 15.], WINE);
    k.block([1., 15., 7., 11.7, 12., 13.], RED);
    for a in [0.4, 14.6] {
        k.block([a, a + 1., 6., 8.5, 2., 14.], CREAM);
    }
}

pub(super) fn gait_trainer(k: &mut Kit<'_>) {
    k.block([0.4, 15.6, 0.3, 2.3, 1., 15.], NAVY);
    k.block([0.6, 15.4, 2.3, 3., 1., 15.], PEARL);
    k.block([1., 13.4, 3., 3.4, 2., 14.], GLASS);
    for i in 0..12 {
        let x = 1.3 + i as f32;
        k.block([x, x + 0.13, 3.4, 3.5, 2., 14.], TEAL);
    }
    // Alternating tread markers and an instrument column at the end
    // leave the near end of the walking belt unobstructed.
    for (x, z) in [(2., 5.), (4.5, 9.), (7., 5.), (9.5, 9.)] {
        k.block([x, x + 0.42, 3.5, 3.59, z, z + 1.75], CREAM);
        k.block([x + 0.55, x + 1.31, 3.5, 3.59, z - 0.11, z + 1.86], MINT);
    }
    for z in [1.3, 13.8] {
        for x in [2., 12.5] {
            k.block([x, x + 0.38, 3., 14., z, z + 0.82], STEEL);
            k.block([x - 0.15, x + 0.54, 3., 4.8, z - 0.18, z + 1.], NAVY);
        }
        k.block([1.9, 13., 13.5, 14.4, z - 0.1, z + 0.9], RED);
        for x in [3., 8.] {
            k.block([x, x + 3., 13.39, 14.51, z - 0.17, z + 0.97], NAVY);
        }
    }
    k.block([13.5, 15.1, 3., 16., 4., 12.], STEEL);
    super::screen(k, [12.5, 15.5, 14., 19., 12.], CYAN, false);
    k.block([13., 15.4, 12.9, 13.5, 11.8, 12.4], RED);
}

pub(super) fn weights(k: &mut Kit<'_>) {
    super::cabinet(k, TEAL);
    for (x, color) in [(3., RED), (8., GOLD), (13., TEAL)] {
        k.block([x - 2.2, x + 2.2, 7.35, 7.8, 3., 13.], NAVY);
        k.block([x - 1.85, x + 1.85, 9.2, 10.2, 7., 9.], STEEL);
        for a in [x - 1.95, x + 0.95] {
            k.block([a, a + 1., 7.8, 11.6, 4.6, 11.4], color);
            k.block([a, a + 1., 11.6, 11.7, 6.2, 7.], PEARL);
        }
    }
}

pub(super) fn first_aid(k: &mut Kit<'_>) {
    super::cabinet(k, TEAL);
    k.block([1., 15., 7.35, 16., 4., 12.], RED);
    for x in [2.5, 12.3] {
        k.block([x, x + 1.2, 9.5, 11.6, 12.1, 12.5], CREAM);
        k.block([x - 0.35, x + 1.55, 16., 16.1, 7.5, 8.5], PEARL);
        k.block([x + 0.1, x + 1.1, 16., 16.11, 6., 10.], PEARL);
    }
    k.block([1., 15., 9., 10., 4., 12.1], WINE);
    k.block([6.9, 9.1, 8.5, 15., 12.1, 12.4], PEARL);
    k.block([4.75, 11.25, 10.7, 12.8, 12.1, 12.45], PEARL);
    for a in [5., 10.] {
        k.block([a, a + 1., 16., 18., 7., 9.], NAVY);
    }
    k.block([5., 11., 18., 19., 7., 9.], NAVY);
}
