//! Tiered exhibits and the signing desk in Ely's victory archive.
use super::{CREAM, DARK, EDGE, GLASS, GOLD, Kit, NAVY, WALNUT};

const GILT: [f32; 3] = [0.98, 0.64, 0.17];
const PAPER: [f32; 3] = [0.98, 0.9, 0.67];
const WINE: [f32; 3] = [0.43, 0.018, 0.065];
const COURTS: [[f32; 3]; 4] = [
    [0.034, 0.335, 0.184],
    [0.71, 0.119, 0.033],
    [0.29, 0.098, 0.49],
    [0.023, 0.36, 0.60],
];

/// Only the ends of the stacks facing the central aisle have storage.
pub(super) fn archive(k: &mut Kit<'_>, x: usize, z: usize) {
    let row = (z - 4) / 2;
    let cloth = COURTS[row];
    let west = x < 11;
    let slot = if west { x - 1 } else { 20 - x };
    let h = 18. - row as f32 * 3.15;
    let (l, r) = if slot < 4 {
        (0., 16.)
    } else if west {
        (0., 14.)
    } else {
        (2., 16.)
    };
    k.block([l, r, 0., h - 2., 0., 32.], WALNUT);
    k.block([l, r, h - 2., h - 1.2, 0., 32.], GOLD);
    k.block([l, r, h - 1.2, h, 0., 32.], EDGE);
    if slot < 4 {
        k.block([0., 16., h, h + 0.4, 1., 30.], NAVY);
        k.block([0., 16., h + 0.4, h + 0.64, 2., 3.], GOLD);
        k.block([0., 16., h + 0.4, h + 0.64, 28., 29.], GOLD);
        if slot == 1 || slot == 2 {
            k.block([0., 16., h + 0.4, h + 0.74, 3., 28.], cloth);
        }
        if slot == 0 || slot == 3 {
            // A pair of inlaid brass corner guards.
            for a in [2., 12.] {
                k.block([a, a + 2., h + 0.4, h + 0.9, 4., 27.], GOLD);
            }
            k.block([4., 12., h + 0.4, h + 0.8, 10., 20.], EDGE);
            k.block([4.5, 11.5, h + 0.8, h + 1.05, 10.5, 19.5], CREAM);
            for a in [12., 14., 16., 18.] {
                k.block([5.6, 10.4, h + 1.05, h + 1.23, a, a + 0.57], DARK);
            }
        }
        return;
    }

    let cap = 24. - row as f32 * 1.9;
    let mut side = |a, b, y, t, u, v, c| {
        let (l, r) = if west { (a, b) } else { (16. - b, 16. - a) };
        k.block([l, r, y, t, u, v], c);
    };
    side(0., 14., h - 1., cap - 1., 0.3, 31.7, WALNUT);
    side(1., 15.5, cap - 1., cap, 0., 32., EDGE);
    side(1., 15.9, cap, cap + 0.35, 0., 32., GOLD);
    side(2., 15., cap + 0.35, cap + 0.58, 1., 31., NAVY);
    // Pulls project toward open floor only. The two pairs share a post.
    let shelf = cap - 9.;
    for a in [0., 15.5, 31.] {
        side(14., 16., 1., cap - 1., a, a + 1., EDGE);
    }
    for a in [1., 16.5] {
        for j in 0..2 {
            let low = 1. + j as f32 * (shelf - 1.) * 0.5;
            let high = low + (shelf - 1.) * 0.5 - 0.4;
            side(14., 15.65, low, high, a, a + 14.5, EDGE);
            side(
                15.65,
                15.84,
                low + 0.25,
                high - 0.25,
                a + 0.6,
                a + 13.9,
                WALNUT,
            );
            side(
                15.84,
                16.,
                (low + high) * 0.5 - 0.45,
                (low + high) * 0.5 + 0.45,
                a + 5.,
                a + 9.5,
                GILT,
            );
        }
        for j in 0..7 {
            let d = a + 2. * j as f32;
            let color = [NAVY, GLASS, cloth, GLASS, NAVY, GLASS, NAVY][j];
            let top = cap - 1.4 - 0.48 * ((j + row) % 3) as f32;
            side(14., 15.91, shelf + 0.37, top, d, d + 1.79, color);
            side(15.91, 16., top - 1.42, top - 1., d, d + 1.79, GOLD);
        }
    }
    side(14., 16., shelf, shelf + 0.37, 0., 32., GOLD);
}

/// Stained enamel and raised gold on the four stepped display levels.
/// Each model spans the two contiguous center bays of a single tier.
pub(super) fn award(k: &mut Kit<'_>, x: usize, z: usize) {
    let row = (z - 4) / 2;
    let h = 18.74 - row as f32 * 3.15;
    let cloth = COURTS[row];
    k.block([4., 28., h, h + 1.2, 4., 24.], DARK);
    k.block([5., 27., h + 1.2, h + 2., 5., 23.], GOLD);
    k.block([6., 26., h + 2., h + 4., 6., 22.], WALNUT);
    k.block([10., 22., h + 2.2, h + 3.8, 22., 22.4], CREAM);
    k.block([13., 19., h + 4., h + 12., 9., 13.], GOLD);
    let y = h + 13.;
    let count = if x < 11 {
        [6, 4, 8, 5][row]
    } else {
        [5, 7, 4, 8][row]
    };
    // Short lappets hang behind the rosette.
    for a in [9., 18.] {
        k.block([a, a + 5., h + 3., h + 12., 13., 14.], cloth);
        k.block([a + 0.6, a + 1.2, h + 3., h + 12., 14., 14.4], GILT);
    }
    k.ring([16., y], 0., 9., 15., GOLD);
    k.ring([16., y], 0., 8.4, 15.3, NAVY);
    k.ring([16., y], 0., 7.7, 15.6, cloth);
    for i in 0..count {
        let t = std::f32::consts::TAU * i as f32 / count as f32;
        let at = |r: f32, a: f32| [16. + r * a.sin(), y + r * a.cos(), 16.];
        k.face(
            [at(0., t), at(3., t + 0.52), at(7., t), at(3., t - 0.52)],
            GILT,
        );
    }
    k.ring([16., y], 0., 2.7, 16.25, PAPER);
    k.ring([16., y], 0., 1.8, 16.53, cloth);
    for a in [6., 24.] {
        k.block([a, a + 2., h + 3., h + 9., 13., 14.], GOLD);
    }
}

/// The two family photo events occupy (5,5) and (16,5). Stand the
/// frames on their real shelf ends with both faces visible from the aisle.
pub(super) fn portrait(k: &mut Kit<'_>, x: usize, _: usize) {
    let h: f32 = 24.58;
    let mut part = |a, b, c, d, y, t, color| {
        let (l, r) = if x == 5 { (a, b) } else { (16. - b, 16. - a) };
        k.block([l, r, h + y, h + t, c, d], color);
    };
    part(1., 15., 17., 31., 0., 1., GOLD);
    part(2., 14., 18., 30., 1., 11., EDGE);
    for (a, b, y, t, color, depth) in [
        (2., 14., 1., 11., GILT, 0.15),
        (3., 13., 1.8, 10.2, NAVY, 0.3),
        (4., 12., 2.4, 9.6, PAPER, 0.45),
        (5., 11., 2.5, 4.9, WINE, 0.55),
        (6., 10., 5.2, 8.8, DARK, 0.65),
        (6.6, 9.4, 5.3, 7.8, GOLD, 0.78),
    ] {
        part(a, b, 30., 30. + depth, y, t, color);
        part(14., 14. + depth, 16. + a, 16. + b, y, t, color);
    }
}

/// The six blocked cells across the rear counter span x=8..13. Keep
/// the centerline clear behind the registrar and the book over (12,3).
pub(super) fn register(k: &mut Kit<'_>, _: usize, _: usize) {
    k.block([0., 96., 0., 1.5, 0., 32.], DARK);
    k.block([1., 95., 1.5, 9.7, 1., 31.], WALNUT);
    k.block([0., 96., 9.7, 10.4, 0., 32.], GOLD);
    k.block([0., 96., 10.4, 11.6, 0., 32.], EDGE);
    for x in [2., 25., 48., 71.] {
        k.block([x, x + 22., 2.2, 9., 31., 31.6], GOLD);
        k.block([x + 0.7, x + 21.3, 2.9, 8.3, 31.6, 31.9], NAVY);
        k.block([x + 9., x + 13., 4.6, 6.6, 31.9, 32.], GOLD);
    }
    k.block([3., 93., 11.6, 11.82, 2., 30.], GILT);
    k.block([4., 92., 11.82, 12., 3., 29.], WINE);
    k.block([53., 77., 12., 13.2, 16., 31.8], DARK);
    for a in [54., 65.35] {
        k.block([a, a + 10.65, 13.2, 14., 16.7, 31.], PAPER);
        for z in [18., 20., 22., 24., 26.5, 28.] {
            k.block([a + 1.2, a + 9.5, 14., 14.13, z, z + 0.48], WALNUT);
        }
    }
    k.block([64.1, 64.7, 14., 14.3, 17., 32.], WINE);
    for a in [10., 86.] {
        k.block([a - 4., a + 4., 12., 13.6, 14., 22.], DARK);
        k.block([a - 2., a + 2., 13.6, 17., 16., 20.], GOLD);
        k.block([a - 3., a + 3., 17., 23.5, 15., 21.], PAPER);
        for h in [16.5, 23.5] {
            k.block([a - 3.7, a + 3.7, h, h + 1., 14.3, 21.7], GILT);
        }
        k.block([a - 1., a + 1., 24.5, 26., 17., 19.], GOLD);
    }
    // Stepped two-handled victory cup on the raised back of the lectern.
    k.block([23., 41., 12., 15., 3., 15.], NAVY);
    k.block([24., 40., 15., 16., 4., 14.], GILT);
    k.block([30., 34., 16., 21., 7., 11.], GOLD);
    for i in 0..5 {
        let d = i as f32;
        k.block(
            [
                29. - d,
                35. + d,
                20. + d,
                22. + d,
                6. - d * 0.7,
                12. + d * 0.7,
            ],
            GOLD,
        );
    }
    k.block([25., 39., 26., 31., 3., 15.], GILT);
    k.block([30., 34., 26., 30., 15., 15.3], WINE);
    k.block([31., 33., 27., 29., 15.3, 15.6], PAPER);
    k.block([24., 40., 31., 32., 2., 16.], PAPER);
    k.block([25., 39., 32., 32.1, 3., 15.], EDGE);
    for x in [20., 42.] {
        k.block([x, x + 2., 23., 30., 8., 10.], GILT);
    }
    for y in [23., 29.] {
        k.block([20., 44., y, y + 1., 8., 10.], GILT);
    }
}

pub(super) fn wall(k: &mut Kit<'_>, x: usize, z: usize) {
    if z >= 12 {
        if x == 0 || x == 21 {
            let (a, b) = if x == 0 { (0., 6.) } else { (10., 16.) };
            k.block([a, b, 0., 3., 0., 16.], WALNUT);
            k.block([a, b, 3., 3.55, 0., 16.], GOLD);
        }
        if z == 13 {
            k.block([0., 16., -1., 1.6, 12., 16.], WALNUT);
            k.block([0., 16., 1.6, 2.05, 11.7, 16.], GOLD);
        }
        return;
    }
    let start = if z == 0 { 6.4 } else { 0. };
    let mut side = |r, t, b, h, c| {
        let (l, u) = if x == 0 { (r, t) } else { (16. - t, 16. - r) };
        k.block([l, u, b, h, start, 16.], c);
    };
    side(0., 4., -1., 41.9, NAVY);
    side(0., 6., 41.9, 42.4, CREAM);
    side(4., 6., 37., 41.9, WALNUT);
    side(4., 6.2, 36., 37., GOLD);
    side(4., 6., 0., 11., EDGE);
    side(4., 6.4, 11., 12., GOLD);
    if z % 3 == 0 || z == 11 {
        side(4., 7., 12., 36., WALNUT);
        side(7., 7.8, 12., 36., EDGE);
    } else {
        side(4., 4.5, 12., 36., WINE);
        side(4.5, 5., 14., 15., GOLD);
        side(4.5, 5., 33., 34., GOLD);
    }
    let (l, r) = (6., 10.);
    if matches!(z, 3 | 6 | 9) {
        k.block([l, r, 24., 31., 5., 11.], PAPER);
        for y in [23., 31.] {
            k.block([l - 1., r + 1., y, y + 1., 4., 12.], GILT);
        }
    }
}
