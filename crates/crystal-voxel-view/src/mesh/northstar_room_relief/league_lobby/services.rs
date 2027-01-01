//! Lobby equipment. Staff work from the north and customers approach
//! from the carpet. The benches are back to back, with an aisle on each side.
use super::{AQUA, BLUE, BRASS, GOLD, INK, Kit, LAPIS, PEARL, Paint, RUBY, WHITE, WINE, star};

const TEAL: Paint = [0.025, 0.34, 0.38];
const MINT: Paint = [0.16, 0.62, 0.60];
const OAK: Paint = [0.41, 0.19, 0.069];

fn desk(k: &mut Kit<'_>, paint: Paint) {
    k.block([0., 16., 0., 1.2, 1., 15.], INK);
    k.block([0., 16., 1.2, 10., 0.5, 15.5], paint);
    k.block([0., 16., 2., 2.6, 15.5, 16.], BRASS);
    k.block([0., 16., 9.5, 10.1, 0., 16.], GOLD);
    k.block([0., 16., 10.1, 11., 0., 16.], WHITE);
}

pub(super) fn registrar(k: &mut Kit<'_>, x: usize, z: usize) {
    desk(k, OAK);
    if z == 4 {
        for a in [1.3, 8.2] {
            k.block([a, a + 6.5, 11., 11.5, 2., 14.], WINE);
            k.block([a + 0.2, a + 6.3, 11.5, 12., 2.3, 13.7], PEARL);
            for i in 0..6 {
                let b = 4. + 1.4 * i as f32;
                k.block([a + 1., a + 5., 12., 12.15, b, b + 0.23], OAK);
            }
        }
    } else {
        k.block([0., 16., 3., 9., 15.5, 15.85], BLUE);
        star(k, 8., 6., 15.95, 2.);
        if x == 15 {
            k.ring(
                [8., 8.],
                &[
                    (4., 11., BRASS),
                    (4., 11.8, GOLD),
                    (2., 14., PEARL),
                    (0., 14.4, GOLD),
                ],
            );
            k.block([7.4, 8.6, 14., 15., 7.4, 8.6], BRASS);
        }
    }
}

pub(super) fn counter(k: &mut Kit<'_>, x: usize) {
    let nurse = x <= 5;
    desk(k, if nurse { RUBY } else { LAPIS });
    // Matching enamel signs on the two public service counters.
    let rows = match x {
        2 => [17, 17, 31, 17, 17], // H
        3 => [31, 16, 30, 16, 31],
        4 | 19 => [14, 17, 31, 17, 17],
        5 => [16, 16, 16, 16, 31],
        18 => [17, 27, 21, 17, 17], // M
        20 => [30, 17, 30, 18, 17],
        _ => [31, 4, 4, 4, 4],
    };
    k.block(
        [0., 16., 2.7, 9.4, 15.5, 15.78],
        if nurse { WINE } else { INK },
    );
    for (i, row) in rows.into_iter().enumerate() {
        let y = 7.72 - i as f32 * 1.12;
        for j in 0..5 {
            if row & (16 >> j) != 0 {
                let a = 4. + j as f32 * 1.6;
                k.block([a, a + 1.6, y, y + 1.12, 15.78, 15.95], WHITE);
            }
        }
    }
    if nurse {
        if x == 3 {
            k.block([1., 15., 11., 12., 2., 14.], WINE);
            k.block([1.5, 14.5, 12., 12.25, 2.5, 13.5], RUBY);
            k.block([6.5, 9.5, 12.25, 12.5, 4., 12.], WHITE);
            k.block([4., 12., 12.25, 12.48, 6.5, 9.5], WHITE);
        }
    } else {
        if x == 21 {
            k.block([1., 15., 11., 13., 2., 13.], BLUE);
            k.block([2., 14., 13., 17.8, 7., 11.], INK);
            k.block([3., 13., 14., 17., 11., 11.3], MINT);
            for a in [3., 5., 7., 9., 11.] {
                k.block([a, a + 1., 13., 13.25, 4., 5.], WHITE);
            }
        }
    }
}

pub(super) fn healing(k: &mut Kit<'_>, x: usize, z: usize) {
    k.block([0., 16., 0., 1.3, 0., 16.], INK);
    k.block([0., 16., 1.3, 9., 0., 16.], TEAL);
    k.block([0., 16., 9., 10., 0., 16.], WHITE);
    if z == 4 {
        k.block([0., 16., 10., 24., 0., 6.], INK);
        k.block([0., 16., 13., 23., 6., 6.5], TEAL);
        let a = if x == 2 { 11. } else { 0. };
        k.block([a, a + 5., 16.7, 19.3, 6.5, 6.9], WHITE);
        let a = if x == 2 { 14.35 } else { 0. };
        k.block([a, a + 1.65, 14., 22., 6.5, 7.], WHITE);
        k.block([0., 16., 10., 12.4, 6., 8.], RUBY);
        k.block([1., 15., 10.7, 11.7, 8., 8.5], PEARL);
    } else {
        k.block([0., 16., 2., 7., 15.45, 16.], WHITE);
        for i in 0..3 {
            let h = 3. + i as f32 * 1.4;
            k.block([2., 14., h, h + 0.7, 15.9, 16.], BLUE);
        }
    }
    for b in if z == 4 { &[12.][..] } else { &[4., 12.][..] } {
        k.ring(
            [8., *b],
            &[
                (3.7, 10., INK),
                (3.6, 11.2, AQUA),
                (3., 11.3, WHITE),
                (2.5, 12., INK),
                (2.5, 12.6, RUBY),
                (1.8, 14., RUBY),
                (0., 14.5, RUBY),
            ],
        );
    }
}

pub(super) fn terminal(k: &mut Kit<'_>) {
    desk(k, BLUE);
    k.block([1., 15., 11., 24., 0.4, 9.], WHITE);
    k.block([1.8, 14.2, 12., 23.2, 9., 9.5], BLUE);
    k.block([2.6, 13.4, 13., 22.2, 9.5, 9.7], TEAL);
    for (a, rows) in [(3.7, [7, 5, 7, 4, 4]), (8.6, [7, 4, 4, 4, 7])] {
        for (i, row) in rows.into_iter().enumerate() {
            for j in 0..3 {
                if row & (4 >> j) != 0 {
                    let x = a + 1.3 * j as f32;
                    let y = 20. - 1.45 * i as f32;
                    k.block([x, x + 1.3, y, y + 1.45, 9.7, 10.], AQUA);
                }
            }
        }
    }
    k.block([1., 15., 11., 11.45, 10., 15.75], INK);
    for i in 0..8 {
        let a = 1.7 + i as f32 * 1.6;
        for z in [10.5, 12.2, 13.9] {
            k.block([a, a + 1.25, 11.45, 11.8, z, z + 1.2], WHITE);
        }
    }
}

pub(super) fn seat(k: &mut Kit<'_>, z: usize) {
    for a in [1., 13.] {
        k.block([a, a + 1.5, 0., 5.5, 2., 14.], BLUE);
    }
    k.block([0., 16., 4.2, 5.5, 0.7, 15.3], INK);
    k.block([0.4, 15.6, 5.5, 7.4, 1., 15.], MINT);
    let b = if z == 10 { 13.5 } else { 0. };
    k.block([0., 16., 5., 13., b, b + 2.5], TEAL);
    k.block([0., 16., 13., 13.6, b, b + 2.5], AQUA);
    let front = z == 11;
    let d = if front { b + 2.5 } else { b - 0.45 };
    k.block([0.6, 15.4, 7.4, 12.5, d, d + 0.45], MINT);
    for a in [4., 11.] {
        k.block([a, a + 1., 9.4, 10.4, d - 0.1, d + 0.55], TEAL);
    }
    let end = if k.plot.x == 4 { 0. } else { 14.4 };
    k.block([end, end + 1.6, 3.8, 8.8, 1., 15.], BLUE);
    k.block([end, end + 1.6, 8.8, 9.35, 1., 15.], GOLD);
}

pub(super) fn stock(k: &mut Kit<'_>, x: usize, z: usize) {
    let color = match x {
        16 | 17 => RUBY,
        20 | 21 => TEAL,
        _ if z < 10 => LAPIS,
        _ => GOLD,
    };
    k.block([0., 16., 0., 1., 0., 16.], INK);
    k.block([0., 16., 1., 8., 0., if z == 11 { 15.5 } else { 16. }], OAK);
    k.block([0., 16., 8., 9., 0., 16.], BRASS);
    k.block([0.4, 15.6, 9., 9.35, 0.4, 15.6], BLUE);
    if z == 11 {
        k.block([0.8, 15.2, 2., 7., 15.5, 15.7], INK);
        k.block([1.4, 14.6, 2.6, 6.4, 15.7, 15.87], OAK);
        k.block([5., 11., 3.8, 5.2, 15.87, 16.], GOLD);
    }
    for a in [4.4, 11.6] {
        let b = if z % 2 == 0 { 9. } else { 6. };
        if z >= 10 && x >= 22 {
            k.block([a - 2.7, a + 2.7, 9.35, 16., b - 3., b + 3.], GOLD);
            k.block([a - 0.65, a + 0.65, 16., 16.3, b - 3., b + 3.], PEARL);
        } else {
            k.ring(
                [a, b],
                &[
                    (2.7, 9.35, color),
                    (2.7, 11., WHITE),
                    (2.7, 13., color),
                    (2.7, 14., color),
                    (1.5, 14.9, WHITE),
                    (1.6, 16., PEARL),
                    (0., 16., WHITE),
                ],
            );
        }
    }
}
