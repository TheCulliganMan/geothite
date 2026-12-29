//! Original silhouettes for the regional battle bank. Coordinates are
//! relative to the centre of a large cel. Transparent cuts carve highlights
//! and the open centres of rings before the final outline is inked.

use super::design::Motif;
use super::drawing::Drawing;

pub(super) fn draw(shape: Motif) -> Drawing {
    use Motif::*;
    let mut d = Drawing::new();
    match shape {
        Cel(scene, phase) => scene.draw(&mut d, phase),
        Burst(phase) => {
            // A torn rim opens into ten tapering shards. Stagger the ray
            // lengths so the gaps reveal the battler through the impact.
            let phase = i32::from(phase);
            for (i, (x, y)) in [
                (21, -5),
                (8, -9),
                (3, -14),
                (-6, -10),
                (-17, -11),
                (-22, 2),
                (-15, 10),
                (-3, 14),
                (6, 9),
                (20, 10),
            ]
            .into_iter()
            .enumerate()
            {
                let start = 1 + 3 * phase + i as i32 % 2;
                let end = 8 + phase;
                let (u, v) = (x * start / 10, y * start / 10);
                let tip = (x * end / 10, y * end / 10);
                let (dx, dy) = (y * (4 - phase) / 14, x * (4 - phase) / 16);
                d.polygon(&[(u - dx, v + dy), tip, (u + dx, v - dy)], 2);
                d.line((u, v), tip, 0, 1);
            }
        }
        Tide => {
            d.polygon(
                &[
                    (-22, 12),
                    (-14, 6),
                    (-9, -4),
                    (-3, -10),
                    (6, -13),
                    (15, -11),
                    (21, -5),
                    (21, 0),
                    (17, -3),
                    (15, 2),
                    (12, -3),
                    (6, -4),
                    (2, 1),
                    (3, 7),
                    (17, 11),
                ],
                2,
            );
            d.stroke(
                &[
                    (-20, 12),
                    (-13, 7),
                    (-6, -4),
                    (0, -9),
                    (9, -11),
                    (17, -8),
                    (20, -5),
                ],
                2,
                1,
            );
            d.stroke(&[(-9, 11), (-4, 7), (-1, 0), (3, -4)], 1, 1);
            d.jewel((-13, -6), (2, 3));
            d.jewel((12, 5), (3, 2));
        }
        Ripple | Spiral => {
            for i in 0..3 {
                let x = if shape == Ripple { i * 12 - 12 } else { 0 };
                let r = if shape == Ripple {
                    13 - i * 2
                } else {
                    14 - i * 5
                };
                let w = if shape == Ripple { 6 } else { r * 3 / 2 };
                d.oval((x, 0), (w, r), 2);
                d.oval((x, 0), (w - 3, r - 3), 0);
                d.stroke(
                    &[(x - w, -1), (x - w + 2, -r / 2), (x - w / 2, -r + 2)],
                    1,
                    1,
                );
            }
        }
        Wake => {
            for sign in [-1, 1] {
                d.polygon(
                    &[
                        (-22, sign * 13),
                        (-2, sign * 9),
                        (-8, sign * 12),
                        (14, sign * 6),
                        (22, 0),
                        (13, 0),
                    ],
                    2,
                );
                d.line((-3, sign * 7), (17, sign * 2), 1, 1);
            }
            d.line((-19, 1), (7, 0), 1, 1);
        }
        Bubbles => {
            for (x, y, r) in [
                (-16, 5, 4),
                (-8, -7, 5),
                (4, 2, 9),
                (16, -9, 3),
                (18, 9, 2),
                (-6, 12, 2),
            ] {
                d.jewel((x, y), (r, r));
                if r >= 5 {
                    d.oval((x, y), (r - 4, r - 4), 0);
                }
            }
        }
        Shard | Shear | Needle | Slug => {
            let w = match shape {
                Needle => 3,
                Shear => 5,
                Slug => 9,
                _ => 11,
            };
            let tip = if shape == Slug { 1 } else { -10 };
            d.polygon(
                &[(-21, 9), (-10, -w + 2), (22, tip), (9, w - 3), (-9, 12)],
                2,
            );
            d.polygon(&[(-21, 9), (-10, -w + 2), (22, tip), (-8, 5)], 1);
            d.line((-9, 5), (-8, 10), 1, 3);
            if shape == Slug {
                d.jewel((11, 0), (8, 7));
                d.oval((12, 0), (3, 3), 3);
            }
            if shape == Shear {
                d.line((-14, 0), (-8, 13), 2, 2);
            }
            if shape == Needle {
                d.jewel((-12, 5), (6, 6));
            }
        }
        Flurry | Frost => {
            for (x, y) in [(0, 13), (12, 7), (12, -7)] {
                d.line((-x, -y), (x, y), 1, 2);
                for s in [-1, 1] {
                    let (u, v) = (s * x * 2 / 3, s * y * 2 / 3);
                    for t in [-1, 1] {
                        d.line((u, v), (s * x + t * y / 4, s * y - t * x / 4), 1, 1);
                    }
                }
            }
            if shape == Flurry {
                d.star((-18, -6), 4, 5);
                d.star((18, 6), 4, 5);
            } else {
                d.oval((0, 0), (6, 6), 2);
                d.star((0, 0), 5, 6);
            }
        }
        Sphere | Agate | Moon => {
            d.jewel((0, 0), (14, 14));
            if shape == Agate {
                for (x, y, r, c) in [
                    (1, 1, 11, 2),
                    (1, 2, 9, 1),
                    (3, 2, 7, 3),
                    (3, 2, 5, 2),
                    (4, 3, 3, 1),
                ] {
                    d.oval((x, y), (r, r - 1), c);
                }
                d.star((-11, -6), 6, 7);
            } else if shape == Moon {
                d.oval((6, -5), (13, 13), 0);
                d.star((11, -5), 8, 9);
                d.star((-17, 6), 4, 4);
            } else {
                d.stroke(
                    &[
                        (-15, 9),
                        (-21, 8),
                        (-19, 4),
                        (-12, 0),
                        (11, -7),
                        (20, -7),
                        (17, -3),
                        (5, 2),
                        (-11, 8),
                    ],
                    1,
                    1,
                );
                d.star((9, 5), 6, 7);
            }
        }
        Leaf | Petal | Reed => {
            d.polygon(
                &[
                    (-16, 11),
                    (-13, -2),
                    (-7, -9),
                    (0, -11),
                    (5, -8),
                    (19, -12),
                    (17, -2),
                    (13, 6),
                    (5, 10),
                    (-3, 11),
                ],
                2,
            );
            d.polygon(&[(-14, 7), (-8, -6), (-2, -8), (5, -6), (16, -10)], 1);
            d.stroke(&[(-21, 13), (-9, 6), (0, 2), (14, -7)], 1, 3);
            if shape == Petal {
                d.oval((12, -9), (5, 5), 0);
                d.line((-8, 7), (7, 4), 1, 1);
            }
            if shape == Reed {
                d.oval((9, -7), (12, 4), 1);
                d.line((-18, 12), (7, -8), 1, 2);
            }
        }
        Fist => {
            d.oval((0, 3), (14, 9), 2);
            for i in 0..4 {
                let x = i * 7 - 10;
                d.oval((x, -4), (4, 7), 3);
                d.jewel((x, -5), (3, 6));
            }
            d.line((-3, 4), (13, 3), 5, 3);
            d.line((-3, 5), (13, 4), 4, 1);
            d.line((-15, 6), (-10, 13), 3, 2);
        }
        Bolt => {
            d.polygon(
                &[(-22, 4), (3, -14), (-1, -4), (22, -9), (-7, 14), (-1, 3)],
                2,
            );
            d.stroke(&[(-14, 2), (-3, -4), (-5, 0), (10, -4), (0, 5)], 1, 1);
            d.line((-20, 10), (-12, 6), 1, 1);
        }
        Helmet => {
            d.jewel((0, 0), (16, 13));
            d.polygon(&[(-5, 0), (19, -3), (15, 10), (5, 14), (-3, 8)], 2);
            d.line((0, 4), (16, 0), 1, 3);
            for x in [3, 8, 13] {
                d.line((x, 6), (x, 9), 1, 1);
            }
            d.polygon(&[(-14, 2), (-22, -12), (-11, -5), (0, -1)], 1);
        }
        Sparks => {
            for (x, y, a, b) in [(-14, -5, 7, 8), (1, 5, 5, 9), (15, -4, 6, 6)] {
                d.star((x, y), a, b);
            }
        }
        Crescent | Hook => {
            d.polygon(
                &[
                    (-20, 14),
                    (-5, 6),
                    (4, -2),
                    (6, -8),
                    (0, -13),
                    (11, -11),
                    (18, -7),
                    (17, -1),
                    (11, 6),
                    (1, 11),
                ],
                2,
            );
            d.stroke(&[(6, -12), (14, -6), (13, 0), (7, 6), (-7, 11)], 1, 1);
            if shape == Hook {
                d.polygon(&[(-18, 13), (-9, -1), (-8, 9)], 2);
                d.line((-15, -9), (9, -9), 2, 2);
            }
        }
        Rail | Log => {
            d.polygon(&[(-19, -3), (16, -11), (19, 4), (-18, 12)], 2);
            for i in [-1, 4] {
                d.line((-16, i), (16, i - 7), 1, 1);
            }
            if shape == Rail {
                for x in [-12, -3, 6, 15] {
                    d.line((x - 2, -6 - x / 4), (x + 1, 7 - x / 4), 1, 3);
                }
            } else {
                d.jewel((15, -3), (6, 7));
                d.oval((15, -3), (3, 4), 3);
                d.oval((15, -3), (2, 2), 1);
                d.line((-6, -1), (-11, -10), 2, 2);
            }
        }
        Drop | Fire | Wisp => {
            d.oval((0, 4), (10, 10), 2);
            d.polygon(&[(-10, 4), (-5, -5), (1, -14), (4, -5), (10, 4)], 2);
            if shape != Drop {
                d.polygon(
                    &[
                        (-9, 11),
                        (-15, 1),
                        (-15, -10),
                        (-6, -2),
                        (-4, -14),
                        (0, -4),
                        (12, -10),
                        (9, 0),
                        (15, -3),
                        (10, 9),
                    ],
                    2,
                );
                if shape == Wisp {
                    d.stroke(&[(-5, 7), (-12, 6), (-18, 0), (-21, -7)], 2, 1);
                }
            }
            d.oval((-1, 6), (6, 6), 1);
            d.line((-5, 5), (0, -4), 1, 1);
        }
        Jaws => {
            for s in [-1, 1] {
                d.stroke(
                    &[(-19, s * 5), (-12, s * 10), (2, s * 13), (18, s * 9)],
                    2,
                    2,
                );
                for x in [-12, 0, 12] {
                    d.polygon(&[(x - 4, s * 10), (x + 4, s * 10), (x - 2, s * 1)], 1);
                }
            }
        }
        Flag => {
            d.line((-8, 13), (-8, -13), 1, 2);
            d.polygon(
                &[(-7, -13), (5, -9), (14, -11), (12, 1), (2, 3), (-7, -1)],
                2,
            );
            d.line((-5, -10), (4, -7), 1, 1);
            d.oval((-9, 12), (9, 2), 1);
        }
        Orchid | Rosette => {
            for (x, y) in [(-10, -7), (0, -8), (10, -7), (-10, 4), (10, 4), (0, 8)] {
                d.jewel((x, y), (7, 6));
            }
            d.oval((0, 0), (7, 7), 3);
            d.jewel((0, 0), (6, 6));
            if shape == Orchid {
                d.oval((0, 4), (6, 7), 1);
                d.oval((0, 2), (4, 3), 2);
            } else {
                d.star((0, 0), 4, 5);
                for x in [-1, 1] {
                    d.line((8 * x, 8), (14 * x, 13), 1, 2);
                }
            }
        }
        Pike | Dragon => {
            d.polygon(
                &[
                    (-22, -8),
                    (-10, -2),
                    (-5, -9),
                    (11, -8),
                    (22, 1),
                    (10, 9),
                    (-9, 6),
                    (-21, 12),
                    (-17, 1),
                ],
                2,
            );
            d.polygon(&[(-10, 1), (4, 4), (20, 1), (11, 7), (-4, 5)], 1);
            d.oval((8, -4), (4, 3), 3);
            d.oval((9, -5), (1, 1), 1);
            d.line((13, 1), (20, 1), 1, 3);
            if shape == Dragon {
                for x in [-14, -6, 2] {
                    d.polygon(&[(x, -4), (x - 6, -14), (x + 7, -5)], 1);
                }
                d.line((7, 7), (15, 13), 1, 2);
            } else {
                for x in [-8, -2, 4] {
                    d.line((x, -5), (x - 2, -2), 1, 1);
                }
            }
        }
        Plume | Wings => {
            for i in 0..3 {
                let y = i * 6;
                d.polygon(
                    &[
                        (-21 + i * 4, y - 12),
                        (6, y - 6),
                        (20, 11),
                        (0, y + 1),
                        (-12, y - 4),
                    ],
                    2,
                );
                d.line((-17 + i * 4, y - 10), (2, y - 4), 1, 1);
            }
            if shape == Wings {
                for x in [-10, 0, 10] {
                    d.jewel((x, x / 2), (4, 4));
                }
            }
        }
        Heart => {
            d.oval((-7, -5), (8, 8), 2);
            d.oval((7, -5), (8, 8), 2);
            d.polygon(&[(-15, -3), (15, -3), (0, 14)], 2);
            d.stroke(&[(-12, -4), (-10, -8), (-6, -10)], 2, 1);
            d.oval((7, -9), (3, 2), 1);
        }
        Note => {
            d.stroke(&[(-8, 7), (-8, -8), (10, -13), (10, 3)], 2, 2);
            d.line((-8, -5), (10, -10), 1, 1);
            d.jewel((-12, 8), (7, 5));
            d.jewel((6, 4), (7, 5));
        }
        Star => {
            d.line((-10, -10), (10, 10), 1, 2);
            d.line((-10, 10), (10, -10), 1, 2);
            d.star((0, 0), 22, 14);
        }
        Prism => {
            d.polygon(&[(-18, -4), (-9, -12), (9, -12), (18, -4), (0, 14)], 2);
            d.polygon(&[(-15, -4), (-8, -10), (6, -10), (1, -4), (0, 11)], 1);
            d.stroke(
                &[
                    (-17, -4),
                    (18, -4),
                    (0, 13),
                    (-5, -4),
                    (0, -11),
                    (7, -4),
                    (0, 13),
                ],
                0,
                3,
            );
        }
        Cloud | Corn => {
            for (x, y) in [(-13, 2), (-7, -6), (4, -7), (12, 0), (5, 6), (-6, 6)] {
                d.jewel((x, y), (8, 7));
            }
            if shape == Corn {
                d.oval((0, 2), (7, 6), 2);
                d.line((-2, 4), (4, 1), 1, 3);
            } else {
                d.line((-18, 1), (16, -4), 1, 1);
            }
        }
        Claw => {
            for x in [-12, 0, 12] {
                d.polygon(&[(x + 9, -14), (x + 2, 3), (x - 10, 14), (x - 3, 0)], 2);
                d.line((x + 5, -8), (x - 5, 8), 1, 1);
            }
        }
        Paw | Foot | Hoof => {
            if shape == Foot {
                d.polygon(
                    &[
                        (-18, -9),
                        (-6, -5),
                        (0, -12),
                        (6, -5),
                        (18, -9),
                        (4, 12),
                        (-4, 12),
                    ],
                    1,
                );
            }
            if shape == Hoof {
                d.oval((0, -1), (13, 13), 2);
                d.oval((0, 2), (8, 11), 0);
                d.line((-10, -6), (-10, 7), 1, 1);
                d.line((10, -6), (10, 7), 1, 1);
            } else {
                d.jewel((0, 6), (10, 7));
                for x in [-13_i32, -5, 5, 13] {
                    d.jewel((x, x.abs() / 2 - 11), (3, 4));
                }
            }
        }
        Paddle => {
            d.line((-21, 13), (6, -3), 2, 2);
            d.jewel((8, -5), (12, 8));
            for x in [0, 5, 10] {
                d.line((x, 0), (x + 8, -9), 1, 2);
            }
        }
        Floe | Rock | Mountain => {
            d.polygon(
                &[
                    (-21, 10),
                    (-17, -1),
                    (-10, -8),
                    (-6, -3),
                    (3, -14),
                    (9, -6),
                    (13, -8),
                    (21, 9),
                    (7, 13),
                ],
                2,
            );
            d.polygon(
                &[
                    (-16, 5),
                    (-10, -7),
                    (-8, -1),
                    (3, -13),
                    (8, -4),
                    (3, -6),
                    (-4, 6),
                ],
                1,
            );
            d.stroke(&[(-19, 8), (-4, 5), (1, 8), (18, 4)], 1, 3);
            if shape == Floe {
                d.line((-16, 3), (18, 1), 2, 1);
            }
            if shape == Rock {
                d.line((5, -5), (11, 6), 1, 3);
            }
        }
        Comb => {
            for (x, y) in [
                (-13, 0),
                (13, 0),
                (-6, -8),
                (6, -8),
                (-6, 8),
                (6, 8),
                (0, 0),
            ] {
                d.polygon(
                    &[
                        (x - 6, y),
                        (x - 3, y - 5),
                        (x + 3, y - 5),
                        (x + 6, y),
                        (x + 3, y + 6),
                        (x - 3, y + 6),
                    ],
                    2,
                );
                d.oval((x, y), (3, 3), 0);
                d.line((x - 3, y - 4), (x + 2, y - 4), 1, 1);
            }
        }
        Cone => {
            for i in 0..4 {
                let y = 5 * i - 10;
                let w = if i == 0 || i == 3 { 1 } else { 2 };
                for j in -w..=w {
                    let x = 6 * j;
                    d.oval((x, y), (4, 6), 3);
                    d.jewel((x, y), (3, 5));
                }
            }
            d.line((-7, 13), (6, 10), 1, 2);
        }
        Puck | Wheel | Spool => {
            if shape == Puck {
                d.oval((0, 4), (17, 6), 3);
                d.oval((0, 0), (17, 7), 2);
                d.jewel((0, -4), (17, 6));
                d.line((-12, 3), (-4, 5), 1, 1);
            } else {
                d.oval((0, 0), (14, 14), 2);
                d.oval((0, 0), (10, 10), 0);
                for (x, y) in [(12, 0), (0, 12), (8, 8), (-8, 8)] {
                    d.line((-x, -y), (x, y), 1, 1);
                }
                d.jewel((0, 0), (5, 5));
                if shape == Spool {
                    for y in [-6, -2, 2, 6] {
                        d.line((-12, y + 2), (12, y - 2), 1, 2);
                    }
                    d.line((10, 3), (22, 11), 1, 1);
                }
            }
        }
        Aurora | Thread | Ribbon => {
            let path = [(-21, 8), (-12, -4), (-4, -7), (4, 2), (10, 4), (20, -8)];
            d.stroke(&path, if shape == Thread { 1 } else { 3 }, 2);
            d.stroke(&path, 0, 1);
            if shape == Aurora {
                for (x, y) in path {
                    d.line((x, y + 3), (x, y + 7), 1, 1);
                    d.line((x, y - 2), (x, y - 5), 1, 2);
                }
            }
            if shape == Ribbon {
                d.stroke(
                    &[(-8, 6), (0, 0), (5, -9), (9, -7), (1, 8), (-8, 12), (-8, 6)],
                    1,
                    1,
                );
            }
        }
        Reverloon | Greytag => {
            d.polygon(&[(-21, 0), (-5, 3), (11, 0), (13, 7), (6, 11), (-9, 10)], 2);
            d.stroke(&[(8, 5), (11, -7), (16, -7)], 3, 3);
            d.line((15, -7), (22, -7), 1, 2);
            d.oval((12, -8), (1, 1), 1);
            if shape == Reverloon {
                for x in [-10, -5, 0, 5] {
                    d.line((x, 4), (x + 1, 6), 1, 1);
                }
            } else {
                d.polygon(&[(-2, 4), (-18, -12), (0, -6), (7, 4)], 1);
            }
        }
        Thundraze => {
            d.jewel((0, 0), (13, 12));
            for s in [-1, 1] {
                d.polygon(
                    &[
                        (s * 8, 0),
                        (s * 20, -4),
                        (s * 21, -12),
                        (s * 16, -7),
                        (s * 9, -6),
                    ],
                    1,
                );
                d.line((s * 5, -1), (s * 10, -3), 1, 3);
            }
            d.oval((0, 8), (8, 6), 3);
            d.oval((-4, 7), (1, 1), 1);
            d.oval((4, 7), (1, 1), 1);
        }
        Rune => {
            d.polygon(
                &[(-13, -8), (1, -14), (13, -8), (13, 8), (0, 14), (-13, 8)],
                2,
            );
            d.stroke(&[(-7, 6), (-7, -6), (6, 6), (6, -6), (-6, 3)], 1, 1);
        }
        Rice => {
            d.line((-15, 13), (11, -10), 1, 2);
            for i in 0..4 {
                let x = i * 6 - 10;
                let y = 6 - 5 * i;
                d.jewel((x, y - 4), (2, 4));
                d.jewel((x + 6, y + 3), (4, 2));
            }
        }
        Canoe => {
            d.polygon(
                &[
                    (-22, -7),
                    (-10, 0),
                    (9, -1),
                    (22, -9),
                    (15, 6),
                    (9, 9),
                    (-12, 9),
                ],
                2,
            );
            d.stroke(&[(-19, -3), (-12, 3), (11, 3), (19, -4)], 1, 1);
            d.line((-11, 12), (8, -13), 1, 3);
            d.oval((-9, 9), (5, 4), 1);
        }
        Skate => {
            d.polygon(
                &[
                    (-14, -12),
                    (-3, -12),
                    (1, -4),
                    (13, -1),
                    (18, 4),
                    (12, 7),
                    (-15, 6),
                ],
                2,
            );
            for y in [-7, -3, 1] {
                d.line((-9, y), (-2, y), 1, 1);
            }
            d.stroke(&[(-16, 10), (12, 10), (19, 6)], 1, 1);
        }
        Bell | Lantern => {
            d.jewel((0, 10), (4, 4));
            d.oval((0, -10), (4, 4), 2);
            d.polygon(
                &[
                    (-15, 8),
                    (-10, 1),
                    (-8, -8),
                    (0, -11),
                    (8, -8),
                    (10, 1),
                    (15, 8),
                ],
                2,
            );
            d.line((-6, -4), (-8, 3), 1, 1);
            d.line((-12, 6), (12, 6), 1, 1);
            if shape == Lantern {
                d.oval((0, -1), (6, 6), 1);
                d.line((-11, -8), (11, -8), 1, 3);
                d.line((-12, 8), (12, 8), 1, 3);
            }
        }
        Apple | Beet | Nut => {
            d.jewel((-4, 1), (10, 10));
            d.jewel((4, 1), (10, 10));
            d.line((0, -7), (3, -13), 1, 3);
            d.oval((-5, -11), (5, 2), 1);
            if shape == Beet {
                d.stroke(&[(-6, 7), (1, 13), (6, 12)], 1, 2);
            }
            if shape == Nut {
                d.oval((0, -5), (15, 5), 3);
                d.oval((0, -6), (14, 3), 1);
            }
        }
        Paper => {
            d.polygon(&[(-16, -10), (16, -13), (17, 3), (6, 13), (-13, 11)], 1);
            d.polygon(&[(5, 13), (5, 3), (17, 3)], 2);
            for y in [-5, 0, 5] {
                d.line((-9, y), (2, y - 1), 1, 2);
            }
        }
    }
    d
}
