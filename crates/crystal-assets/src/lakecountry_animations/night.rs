//! Four poses for the second set of Lake Country effects.

use super::drawing::Drawing;
use super::scene::Scene;

pub(super) fn draw(d: &mut Drawing, scene: Scene, phase: i32) {
    use Scene::*;
    let frame = phase as usize;
    let sway = [0, 1, 0, -1][frame];
    match scene {
        Owl => {
            // The face stays fixed as the wings fold below the hood.
            let tip = [-13, -4, 6, -1][frame];
            for s in [-1, 1] {
                d.polygon(
                    &[
                        (s * 6, -3),
                        (s * 15, tip + 2),
                        (s * 22, tip),
                        (s * 20, tip + 5),
                        (s * 16, tip + 6),
                        (s * 18, tip + 8),
                        (s * 10, 9),
                        (s * 5, 6),
                    ],
                    2,
                );
                d.stroke(&[(s * 9, 0), (s * 15, tip + 4), (s * 20, tip + 2)], 1, 1);
                d.line((s * 10, 6), (s * 16, tip + 5), 0, 3);
            }
            d.polygon(
                &[
                    (-9, 1),
                    (9, 1),
                    (7, 9),
                    (3 + sway, 7),
                    (2 * sway, 14),
                    (-4, 8),
                    (-8 + sway, 12),
                ],
                2,
            );
            d.oval((0, -2), (11, 10), 3);
            for s in [-1, 1] {
                d.polygon(&[(s * 11, -14), (s, -8), (s * 10, -2)], 3);
                d.oval((s * 5, -2), (5, 6), 2);
                d.oval((s * 5, -1), (4, 4), 1);
                d.oval((s * 5, -1), (2, 3), 3);
                d.line((s * 5 - 1, -2), (s * 5, -3), 0, 1);
                d.line((s, -5), (s * 9, -8 + sway), 1, 3);
            }
            d.polygon(&[(-2, 2), (2, 2), (0, 6)], 1);
        }
        Decoy => {
            let reach = [5, 1, -3, 0][frame];
            let tail = [-5, -8, -5, 0][frame];
            d.stroke(&[(-5, 2), (-14, 1), (-18, tail)], 4, 2);
            d.line((-18, tail), (-14, tail - 3), 3, 3);
            d.line((-15, -2), (-18, 2), 1, 3);
            d.line((-10, -2), (-11, 4), 1, 3);
            d.oval((-3, 2 + sway), (11, 6), 3);
            d.line((-15, 10), (-7, 4), 2, 2);
            d.line((4, 5), (12 + reach, 9 - sway), 3, 2);
            d.line((9 + reach, 7 - sway), (12 + reach, 7 - sway), 1, 1);
            let y = -3 + sway;
            for x in [1, 13] {
                d.oval((x, y - 6), (4, 4), 3);
                d.oval((x, y - 6), (2, 2), 1);
            }
            d.oval((8, y), (11, 8), 2);
            d.polygon(&[(-4, y), (7, y + 2), (21, y), (15, y + 6), (8, y + 7)], 1);
            d.stroke(&[(-2, y - 2), (8, y + 1), (17, y - 2)], 3, 3);
            for x in [5, 14] {
                d.line((x - 1, y - 1), (x + 1, y), 1, 1);
            }
            d.oval((12, y + 4), (2, 1), 3);
        }
        Sod => {
            // Split the root mat along a stepped fracture. Pebbles lag behind.
            for s in [-1, 1] {
                let x = s * phase;
                let y = s * sway;
                d.polygon(
                    &[
                        (x, -6 + y),
                        (s * 17 + x, -5 + y),
                        (s * 15 + x, 1 + y),
                        (s * 11 + x, 7 + y),
                        (s * 6 + x, 6 + y),
                        (s * 2 + x, 10 + y),
                        (x + s, 4 + y),
                        (x + 4 * s, y),
                    ],
                    2,
                );
                d.polygon(
                    &[
                        (x, -2 + y),
                        (x + s * 15, -2 + y),
                        (x + 9 * s, 2 + y),
                        (x + 4 * s, y),
                    ],
                    3,
                );
                for i in 0..3 {
                    let a = x + s * (3 + i * 6);
                    let b = -11 + y + (i + phase) % 3;
                    d.polygon(&[(a - 4, -3 + y), (a + s, b), (a + 3, -3 + y)], 2);
                    d.line((a, -5 + y), (a + s * (sway + 1), b), 1, 1);
                }
                d.line((x + s, -4 + y), (x + s * 16, -4 + y), 1, 1);
                d.line((x + 7 * s, 3 + y), (x + 10 * s, 2 + y), 0, 1);
                d.jewel((s * (16 + phase), 5 + phase * 2), (2, 2));
                d.oval((s * (9 + phase), 9 + phase), (2, 1), 3);
            }
        }
        Gust => {
            // Narrow the funnel off centre and turn the highlights with it.
            for i in 0..4 {
                let y = -10 + 7 * i;
                let x = (2 - i) * sway - i;
                let w = 18 - 4 * i;
                d.oval((x, y), (w, 4 - i / 2), 2);
                d.oval((x, y - 1), (w - 4, 1), 0);
                let offset = [0, 1, 0, -1][(frame + i as usize) % 4] * w / 2;
                d.line(
                    (x + offset - w / 4, y + 2),
                    (x + offset + w / 4, y + 1),
                    1,
                    1,
                );
            }
            let x = [0, -6, -9, 3][frame];
            d.polygon(
                &[
                    (x - 3, 9),
                    (x + 1, 1),
                    (x + 9, -6),
                    (x + 18, -7),
                    (x + 15, -1),
                    (x + 9, 0),
                    (x + 12, 1),
                    (x + 7, 5),
                ],
                3,
            );
            d.line((x, 6), (x + 14, -5), 2, 1);
            d.line((x - 6, 11), (x + 10, -2), 0, 2);
        }
        Sonar => {
            let tip = [-12, -5, 3, -4][frame];
            for s in [-1, 1] {
                d.polygon(
                    &[
                        (s * 3, -2),
                        (s * 9, tip + 1),
                        (s * 16, tip),
                        (s * 14, tip + 6),
                        (s * 11, tip + 5),
                        (s * 9, 6),
                        (s * 6, 4),
                        (s * 4, 8),
                    ],
                    3,
                );
                d.stroke(&[(s * 5, 0), (s * 10, tip + 3), (s * 14, tip + 1)], 1, 2);
                d.line((s * 10, tip + 3), (s * 9, 4), 0, 1);
                d.polygon(&[(s, -3), (s * 6, -11), (s * 6, 1)], 2);
                let r = 15 + phase;
                d.stroke(
                    &[(s * r, -6), (s * (r + 3), 0), (s * (r + 3), 6), (s * r, 11)],
                    1,
                    1,
                );
            }
            d.oval((0, 1), (6, 6), 3);
            for s in [-1, 1] {
                d.line((s * 4, -2), (s * 2, -1), 1, 1);
            }
            d.oval((0, 4), (2, 1 + phase % 2), 2);
            d.stroke(&[(-6, 10), (0, 12), (6, 10)], 1, 1);
        }
        Dew => {
            let x = sway * 5;
            d.stroke(&[(-20, 10), (-14, -6), (-6, -12), (0, -11), (x, -7)], 1, 2);
            d.polygon(&[(-15, 2), (-22, -6), (-21, -12), (-16, -9)], 2);
            d.line((-19, -9), (-16, -4), 1, 1);
            d.polygon(
                &[
                    (x - 11, 6),
                    (x - 7, -1),
                    (x - 6, -7),
                    (x, -10),
                    (x + 6, -7),
                    (x + 7, -1),
                    (x + 11, 6),
                    (x + 3, 4),
                    (x, 7),
                    (x - 4, 4),
                ],
                2,
            );
            d.stroke(&[(x - 7, 3), (x - 4, -5), (x - 1, -7)], 1, 1);
            d.line((x + 4, -4), (x + 6, 2), 1, 3);
            d.jewel((x, 9 + phase % 2), (3, 4));
            d.star((16, -7 + sway), 4 + phase % 2, 5);
            d.line((16, 6), (20, 8 + sway), 1, 1);
        }
        Sap => {
            let y = sway * 2;
            d.polygon(
                &[
                    (-19, -5 + y),
                    (-11, -12 + y),
                    (1, -10 + y),
                    (10, y),
                    (0, 6 + y),
                    (-14, 5 + y),
                ],
                2,
            );
            for x in [-14, -6] {
                d.line((x, -8 + y), (x + 5, 4 + y), 2, 3);
            }
            d.line((-11, -9 + y), (-5, -9 + y), 1, 1);
            d.polygon(
                &[(2, 5 + y), (4, -7 + y), (13, -3 + y), (22, -7 + y), (15, y)],
                3,
            );
            d.stroke(&[(5, -4 + y), (13, -1 + y), (19, -4 + y)], 1, 1);
            let drop = 5 + phase * 2;
            d.line((13, y), (13, drop), 1, 2);
            d.jewel((13, drop), (3, 3));
            d.jewel((-4, 9 + sway * 2), (2, 3));
        }
        Tag => {
            let gap = [0, 4, 7, 3][frame];
            for s in [-1, 1] {
                let x = s * (gap + 7);
                d.polygon(&[(s * 22, -4), (x, -7), (x, 7), (s * 22, 10)], 2);
                d.line((s * 20, -3), (s * 20, 8), 1, 1);
                d.oval((x, 1), (7, 9), 3);
                for i in 0..3 {
                    let y = -5 + i * 5;
                    d.oval((x - s * 2, y), (5, 2), 2);
                    d.line((x - s * 5, y), (x - s * 4, y - 1), 1, 1);
                }
                d.line((x + s * 4, -6), (x + s * 3, 1), 2, 2);
                d.line((x + s * 4, -6), (x + s * 4, -3), 1, 1);
            }
            if phase <= 1 {
                d.star((0, -4), 7 - phase * 3, 10 - phase * 3);
                d.line((0, 8), (0, 12), 1, 1);
            }
        }
        Stack => {
            d.oval((0, 9), (21, 4), 1);
            for i in 0..3 {
                let y = 6 - i * (5 + sway);
                let x = (i - 1) * sway * 2;
                d.oval((x, y + 1), (16, 5), 3);
                d.oval((x, y - 1), (16, 5), 2);
                d.stroke(
                    &[(x - 13, y), (x - 8, y + 2), (x, y + 3), (x + 9, y + 2)],
                    1,
                    1,
                );
            }
            let y = -5 - 2 * sway;
            d.oval((0, y), (11, 3), 3);
            for (x, h) in [(-9, 2 + phase), (5, 5 + phase * 2), (10, 1 - phase)] {
                d.line((x, y), (x, h), 2, 3);
                d.line((x - 1, y + 1), (x - 1, h - 1), 0, 2);
            }
            d.polygon(&[(-7, y - 2), (-1, y - 6), (6, y - 4), (1, y)], 1);
            d.line((-6, y - 1), (0, y + 1), 1, 2);
        }
        Rod => {
            let bend = [0, 3, 7, 4][frame];
            let x = 16 - sway * 3;
            d.stroke(
                &[
                    (-20, 12),
                    (-9, -5),
                    (0, -12),
                    (9, -11 + bend / 2),
                    (15, -6 + bend),
                ],
                1,
                2,
            );
            d.line((-8, -6), (0, -12), 0, 1);
            d.line((-20, 12), (-14, 4), 2, 3);
            d.jewel((-9, 7), (5, 5));
            d.oval((-9, 7), (2, 2), 3);
            d.line((-9, 7), (-5 + sway, 10), 1, 1);
            d.line((15, -6 + bend), (x, 7), 0, 3);
            d.jewel((x, 1 + bend / 2), (3, 3));
            d.stroke(
                &[(x, 6), (x, 10), (x - 3, 13), (x - 7, 12), (x - 8, 7)],
                1,
                2,
            );
            d.polygon(&[(x - 10, 9), (x - 9, 4), (x - 5, 8)], 1);
        }
        _ => unreachable!(),
    }
}
