//! Lake, fairground and Iron Range silhouettes.
use super::drawing::Drawing;
use super::scene::Scene;

pub(super) fn draw(d: &mut Drawing, scene: Scene, phase: i32) {
    use Scene::*;
    let sway = [0, 1, 0, -1][phase as usize];
    let lift = [0, 1, 2, 1][phase as usize];
    match scene {
        Shoal => {
            // A forked tail folds edge-on, then flashes its pale underside.
            let tip = -20 + 2 * lift;
            let y = 4 * sway;
            d.polygon(&[(tip, y - 8), (-7, 0), (tip, y + 9), (-17, y)], 2);
            d.stroke(&[(tip + 2, y - 5), (-10, 0), (tip + 2, y + 5)], 0, 1);
            d.polygon(&[(-7, -4), (-10, -11 + lift), (6, -6), (1, 0)], 2);
            d.polygon(&[(-2, 4), (-6, 10 - lift), (6, 6), (9, 1)], 2);
            d.polygon(&[(-13, 0), (0, -6), (9, -6), (20, 0), (9, 6), (2, 7)], 2);
            d.polygon(&[(-10, 1), (18, 0), (8, 5), (2, 5)], 1);
            d.stroke(&[(-10, 0), (2, -2 + sway), (8, -1)], 0, 3);
            d.stroke(&[(8, -4), (6, 0), (8, 4)], 0, 3);
            d.oval((12, -1), (3, 3), 1);
            d.oval((13, -1), (2, 2), 3);
            d.oval((13, -2), (0, 0), 1);
            d.star((-9 + 6 * phase, -10), 4, 4);
        }
        Skip => {
            // The striped pebble exposes its banded face as it tumbles.
            let h = 4 + lift * 3;
            d.oval((0, 2), (16, h), 3);
            d.oval((0, 0), (16, h), 2);
            d.oval((-2, -2), (13, h - 2), 1);
            d.stroke(&[(-13, -1), (-4, 2 * sway), (4, -h + 2), (11, -3)], 1, 2);
            d.line((-6, 3), (10, 2 - lift), 0, 3);
            for i in [-1, 1] {
                d.stroke(
                    &[(i * 6, 11), (i * 18, 10 - lift), (i * 21, 5 - lift)],
                    1,
                    2,
                );
                d.oval((i * 19, -3 + i * sway * 4), (1, 2), 1);
            }
        }
        Kiln => {
            // Flame tongues stretch back behind the swinging heel.
            for i in [-1, 0, 1] {
                let y = i * 6;
                let x = -20 + 3 * ((phase + i + 1) % 3);
                d.polygon(&[(x, y * 2), (-3, y - 4), (3, y + 3), (-16, y + 3)], 2);
                d.line((x + 4, y), (1, y + 3), 1, 1);
            }
            let toe = 4 - lift * 3;
            d.polygon(
                &[
                    (-6, -11),
                    (6, -13),
                    (7, -1),
                    (16, toe - 4),
                    (21, toe),
                    (20, toe + 5),
                    (-4, 11),
                ],
                2,
            );
            d.stroke(&[(-4, 8), (18, toe + 3), (20, toe)], 2, 3);
            d.stroke(&[(-4, 7), (17, toe + 2)], 1, 1);
            d.stroke(&[(-4, -9), (4, -10), (6, -3), (12, toe - 3)], 1, 1);
            for y in [-6, -3, 0] {
                d.line((1, y + 2), (6, y), 0, 3);
            }
            d.star((15, toe - 3), 6, 5);
        }
        Storm => {
            // A raised shoe discharges two forks when it plants.
            let y = -4 - 2 * lift;
            d.oval((0, 0), (13, 12), 2);
            d.oval((0, -2), (10, 10), 1);
            d.oval((0, -3), (7, 9), 0);
            d.line((-6, -10), (6, -10), 4, 0);
            for i in [-1, 1] {
                d.line((i * 10, -8), (i * 10, -5), 3, 2);
                for (x, h) in [(10, -5), (10, 1), (7, 6)] {
                    d.oval((i * x, h), (1, 1), 3);
                }
                d.stroke(
                    &[
                        (i * 13, y),
                        (i * 20, y - 3),
                        (i * 16, 2),
                        (i * 21, 2),
                        (i * (15 + sway), 11),
                    ],
                    1,
                    2,
                );
            }
            d.polygon(
                &[
                    (1, -13),
                    (-6, 1),
                    (0, -1),
                    (-3, 8),
                    (6, y),
                    (0, y + 1),
                    (5, -13),
                ],
                2,
            );
            d.line((2, -11), (-2, -3), 0, 1);
        }
        Bur => {
            // Alternating rows of hooked spines unfold around the seed.
            for (x, y) in [(0, 12_i32), (9, 10), (16, 5), (17, -3), (12, -9), (4, -11)] {
                for sign in [-1, 1] {
                    let x = sign * x;
                    let tip = (x + sign * lift, y + y.signum() * lift);
                    d.polygon(&[(x / 2 - 4, y / 2), tip, (x / 2 + 4, y / 2 + 3)], 2);
                    d.line(tip, (tip.0 + sign * 2, tip.1 - 1), 0, 1);
                }
            }
            d.jewel((0, 0), (10, 9));
            for i in [-1, 0, 1] {
                let x = i * 5;
                d.stroke(&[(x - 2, -4), (x, -2 + sway), (x + 2, -5)], 0, 3);
                d.stroke(&[(x - 2, 1), (x, 4 + sway), (x + 2, 1)], 0, 3);
            }
        }
        Hatch => {
            // Veined mayfly wings and three long tail threads.
            for trail in [-1, 0, 1] {
                d.stroke(
                    &[(-7, 4), (-16, 6 + sway * 2), (-22, 5 + trail * 6 + sway)],
                    0,
                    2,
                );
            }
            for i in [-1, 1] {
                let x = 3 + i * (13 - 3 * lift);
                let y = -12 + 4 * lift;
                d.polygon(
                    &[
                        (1, 2),
                        (x - i * 6, y - 2),
                        (x, y),
                        (x + 2 * i, y + 6),
                        (6, 3),
                    ],
                    1,
                );
                d.stroke(
                    &[
                        (1, 1),
                        (x - i * 6, y - 2),
                        (x, y),
                        (x + 2 * i, y + 6),
                        (6, 3),
                    ],
                    0,
                    2,
                );
                d.line((4, 1), (x, y + 1), 0, 2);
                d.stroke(&[(6, 2), (8 + i * 6, 7), (10 + i * 8, 10 + sway)], 0, 3);
            }
            d.line((-11, 4), (9, 1), 2, 2);
            d.line((-9, 3), (8, 0), 0, 1);
            d.jewel((10, 1), (4, 4));
            d.oval((12, 0), (1, 2), 3);
            d.line((13, 0), (20, -4 + sway), 0, 3);
        }
        Curd => {
            let squash = 2 * lift;
            for (x, y, w, h) in [(-7, 3, 9, 8), (-2, -3, 10, 9), (7, 1, 8, 9)] {
                d.oval((x, y + lift), (w + squash, h - squash), 2);
            }
            d.stroke(
                &[
                    (-12, 1 + lift),
                    (-7, -5 + squash),
                    (0, -7 + squash),
                    (6, -3 + lift),
                ],
                2,
                1,
            );
            for (x, y) in [(-8, 6), (1, 1), (7, 6), (10, 0)] {
                d.oval((x + sway, y + lift), (1, 1), 3);
            }
            d.star((15 + lift, -8), 5, 5);
            d.star((-17, -7 + sway), 3, 3);
        }
        Ore => {
            for sign in [-1, 1] {
                let y = sign * (11 - 3 * lift);
                d.polygon(
                    &[
                        (-20, y),
                        (-8, y + sign * 3),
                        (18, y),
                        (13, y - sign * 4),
                        (-16, y - sign * 3),
                    ],
                    2,
                );
                d.line((-13, y), (12, y - sign), 0, 1);
                for x in [-13_i32, -4, 5, 14] {
                    let tip = y - sign * if x.abs() > 10 { 12 } else { 8 };
                    d.polygon(&[(x - 4, y), (x + 3, y), (x + sign * 2, tip)], 1);
                    d.line((x + 3, y), (x + sign * 2, tip), 0, 3);
                }
            }
            d.star((-15 + phase * 10, -8 + lift), 5, 6);
        }
        Spike => {
            d.polygon(&[(-14, 2), (13, -10), (22, -9), (16, -3), (-12, 10)], 2);
            d.stroke(&[(-12, 4), (12, -6), (20, -9)], 1, 1);
            d.line((-8, 6), (15, -5), 0, 3);
            d.polygon(&[(-21, 0), (-12, -4), (-6, 9), (-15, 14)], 2);
            d.line((-18, 1), (-13, 10), 1, 1);
            d.line((-16, 0), (-12, -2), 0, 3);
            for i in [0, 1] {
                let x = -11 + 7 * phase - 6 * i;
                d.star((x, -x / 2 - 4), 5 - i, 6 - 2 * i);
            }
        }
        Rink => {
            // Boards come apart at the seam under the puck.
            for sign in [-1, 1] {
                let x = sign * (11 + lift);
                d.polygon(&[(x - 8, -10), (x + 8, -10), (x + 8, 7), (x - 8, 7)], 1);
                for y in [-10, 6] {
                    d.line((x - 8, y), (x + 8, y), 1, 2);
                }
                d.stroke(&[(x - 8, -9), (x - 8, 6), (x + 8, 6), (x + 8, -9)], 0, 3);
                d.stroke(
                    &[
                        (x - 8 * sign, 3),
                        (x, -4),
                        (x - 2 * sign, -6),
                        (x + 6 * sign, -12),
                    ],
                    0,
                    3,
                );
                d.line((x, -4), (x + 6 * sign, -3), 0, 2);
            }
            let y = 3 + sway;
            d.oval((0, y + 3), (12, 6), 3);
            d.oval((0, y), (12, 5), 2);
            d.oval((0, y), (9, 4), 3);
            d.line((-6, y + 1), (3, y - 2), 1, 1);
            d.star((6 * sway, -6), 6, 7);
        }
        _ => unreachable!("lake cel"),
    }
}
