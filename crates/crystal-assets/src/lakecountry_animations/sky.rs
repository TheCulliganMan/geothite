//! Four hand-posed cels for each of the sky, weather and field effects.

use super::drawing::Drawing;
use super::scene::Scene;

pub(super) fn draw(d: &mut Drawing, scene: Scene, phase: i32) {
    use Scene::*;
    let pose = phase as usize;
    match scene {
        Smoke => {
            // The corkscrew breaks into a separate puff as the coals flare.
            let sway = [0, 3, 1, -3][pose];
            let tip = [8, 12, 9, 5][pose];
            d.stroke(
                &[(-6, 8), (-8 + sway, 3), (-4 + sway, -1), (5, -3), (tip, -7)],
                3,
                2,
            );
            d.oval((tip - 1, -8), (6, 5), 2);
            d.oval((tip - 5, -9), (5, 4), 2);
            d.stroke(
                &[
                    (tip - 8, -9),
                    (tip - 4, -11),
                    (tip + 1, -10),
                    (tip + 2, -7),
                    (5, -3),
                    (-5 + sway, 0),
                    (-7 + sway, 3),
                ],
                1,
                1,
            );
            d.stroke(&[(tip - 5, -6), (tip - 2, -7), (tip - 3, -9)], 0, 3);
            d.oval((-9 + sway, -9 - phase), (4, 2), 2);
            d.oval((-11 + sway, -10 - phase), (2, 1), 1);
            for (x, y, r) in [(-13, 9, 5), (-3, 10, 6), (7, 9, 5)] {
                d.jewel((x, y), (r, 4));
                d.stroke(&[(x - 2, y + 2), (x, y), (x - 1, y - 2)], 0, 3);
            }
            d.polygon(
                &[
                    (0, 9),
                    (1, 3),
                    (5 + sway, -1),
                    (5, 4),
                    (10, 1 + phase),
                    (9, 7),
                    (6, 11),
                ],
                2,
            );
            d.line((4, 8), (5, 5), 1, 1);
            d.star((-18 + phase, 2 - phase * 3), 3, 4);
            d.star((17 + sway, 4 - phase * 2), 2, 3);
        }
        Buoy => {
            let y = [0, 1, 0, -1][pose];
            let x = [0, 2, 1, -2][pose];
            d.polygon(
                &[
                    (-11, 4 + y),
                    (-5 + x, -2 + y),
                    (5 + x, -2 + y),
                    (11, 4 + y),
                    (7, 10 + y),
                    (-7, 10 + y),
                ],
                2,
            );
            d.line((-8, 3 + y), (8, 3 + y), 1, 1);
            d.line((-10, 5 + y), (10, 5 + y), 1, 3);
            d.line((0, y), (x, -6 + y), 2, 3);
            d.jewel((x, -7 + y), (4, 4));
            if phase % 2 == 0 {
                d.star((x, -7 + y), 9, 6);
            }
            for side in [-1, 1] {
                let beam = side * (18 + phase);
                d.stroke(
                    &[
                        (x + side * 7, -5 + y),
                        (side * 14, -8 + y),
                        (side * 12, -4 + y),
                        (beam, -8 + y),
                    ],
                    1,
                    2,
                );
                d.line((x + side * 8, -12), (side * 15, -13), 0, 1);
            }
            d.stroke(
                &[
                    (-21, 8),
                    (-15, 11 - y),
                    (-8, 8 + y),
                    (0, 11 + y),
                    (9, 8),
                    (15, 11 + y),
                    (21, 9),
                ],
                2,
                2,
            );
            d.stroke(
                &[
                    (-20, 7),
                    (-15, 10 - y),
                    (-8, 7 + y),
                    (0, 10 + y),
                    (9, 7),
                    (15, 10 + y),
                    (21, 8),
                ],
                1,
                1,
            );
        }
        Sip => {
            let wing = [-13, -7, -4, -10][pose];
            let bob = [0, -1, 1, 2][pose];
            // The proboscis stays in the drop as the abdomen swells.
            for dx in [-9, -2, 4] {
                d.stroke(&[(0, bob), (dx - 3, 6 + bob), (dx - 7, 12)], 1, 3);
            }
            d.jewel((-10, 3 + bob), (8 + phase, 4 + phase / 2));
            for dx in [-15, -10, -5] {
                d.line((dx, 1 + bob), (dx + 2, 5 + bob), 1, 3);
            }
            for tip in [-17, -4] {
                d.polygon(
                    &[
                        (0, bob),
                        (tip - 4, wing + 4),
                        (tip - 3, wing),
                        (tip + 2, wing),
                        (tip + 5, wing + 4),
                        (3, -1 + bob),
                    ],
                    2,
                );
                d.line((tip, wing + 2), (0, -2 + bob), 1, 1);
            }
            d.oval((1, bob), (6, 4), 3);
            d.stroke(&[(6, bob), (10, -8 + bob), (14, -10 + bob)], 1, 3);
            d.jewel((7, -1 + bob), (5, 5));
            d.oval((9, -2 + bob), (2, 3), 3);
            d.oval((9, -3 + bob), (1, 1), 1);
            d.jewel((17, 9), (5 - phase, 5 - phase));
            d.line((9, 1 + bob), (17, 8), 1, 3);
            d.line((11, 1 + bob), (16, 5), 0, 1);
        }
        Serpent => {
            let y = [0, 2, 1, -1][pose];
            let crest = [-4, -1, 3, 0][pose];
            let bend = [7, 4, 6, 9][pose];
            let jaw = [6, 3, 1, 4][pose];
            // Wave the fins a beat behind the two bends of the neck.
            d.polygon(
                &[
                    (-21, 6),
                    (-19, -6 - y),
                    (-15, -2 + crest),
                    (-11, -10 + crest),
                    (-7, 1),
                    (-4, -4 + y),
                    (2, 5),
                    (-4, 10),
                ],
                2,
            );
            d.line((-12, -7 + crest), (-11, 1), 1, 1);
            let neck = [
                (-19, 4),
                (-14, crest),
                (-10, crest + 1),
                (-6, bend),
                (-1, bend + 1),
                (4, 1),
                (6, -4 + y),
            ];
            d.stroke(&neck, 4, 3);
            d.stroke(&neck, 3, 2);
            d.stroke(
                &[
                    (-19, 4),
                    (-14, crest + 1),
                    (-11, crest + 2),
                    (-6, bend + 2),
                    (0, bend + 2),
                    (5, 1),
                ],
                1,
                1,
            );
            d.polygon(
                &[
                    (4, 1 + y),
                    (-2, -5 + y),
                    (3, -5 + y),
                    (-1, -13),
                    (8, -8 + y),
                    (12, -12),
                    (14, -6 + y),
                    (21, -4 + y),
                    (21, y),
                    (11, -1 + y),
                    (18, jaw + y),
                    (10, jaw + y + 1),
                ],
                2,
            );
            d.stroke(&[(2, -10), (8, -6 + y), (13, -5 + y), (18, -4 + y)], 1, 1);
            d.line((9, -4 + y), (12, -3 + y), 1, 3);
            d.polygon(&[(15, -1 + y), (18, -1 + y), (16, 2 + y)], 1);
            d.stroke(&[(11, y), (6, 7 + y), (10, 11 + y), (17, 10 - y)], 1, 1);
        }
        Fence => {
            let drift = [0, 2, 4, 1][pose];
            for x in [-16, -8, 0, 8, 16] {
                let y = -8 + (x / 8) % 2;
                d.line((x, y), (x, 10), 2, 2);
                d.line((x - 1, y), (x - 1, 9), 0, 1);
                d.oval((x, y), (3, 2), 1);
            }
            for y in [-3, 5] {
                d.line((-20, y), (20, y), 2, 2);
                d.line((-20, y - 1), (20, y - 1), 1, 1);
                for x in [-16, 0, 16] {
                    d.oval((x, y + 1), (1, 1), 3);
                }
            }
            d.polygon(
                &[
                    (-22, 13),
                    (-17, 7),
                    (-12 + drift, 6),
                    (-4, 10),
                    (6, 8),
                    (14 - drift, 5),
                    (22, 12),
                    (17, 14),
                    (-16, 14),
                ],
                1,
            );
            d.stroke(&[(-17, 12), (-9 + drift, 10), (1, 12), (13, 9)], 1, 2);
            for x in [-16, -3, 10] {
                d.line((x + 3 * phase, -13), (x - 4 + 3 * phase, -10), 1, 1);
            }
        }
        Sun => {
            let turn = [0, 2, 4, 6][pose];
            // The petal tips advance one spoke per cycle.
            for (x, y) in [(0, -14), (8, -12), (15, -7), (17, 0), (15, 7), (8, 12)] {
                let u = (x * (16 - turn / 2) - y * turn) / 16;
                let v = (y * (16 - turn / 2) + x * turn) / 16;
                for s in [-1, 1] {
                    let (a, b) = (s * u, s * v);
                    d.polygon(
                        &[
                            (0, 0),
                            (a / 2 - b / 3, b / 2 + a / 4),
                            (a, b),
                            (a / 2 + b / 3, b / 2 - a / 4),
                        ],
                        2,
                    );
                    d.line((a / 3, b / 3), (a * 4 / 5, b * 4 / 5), 1, 1);
                }
            }
            d.oval((0, 0), (9, 8), 3);
            d.oval((0, 0), (7, 6), 2);
            for y in [-3, 0, 3] {
                for x in [-4, 0, 4] {
                    d.oval((x + y / 3, y), (1, 1), if y < 0 { 1 } else { 3 });
                }
            }
            for s in [-1, 1] {
                d.star((18 * s, (phase - 2) * 3 * s), 4, 4);
            }
        }
        Squall => {
            let wind = [-1, 1, 2, 0][pose];
            for i in 0..7 {
                let x = -16 + 6 * i;
                let y = 2 + (i * 5 + phase * 3) % 8;
                d.line((x, y), (x - 4, y + 4), 1, 2);
                d.line((x, y), (x - 2, y + 2), 0, 1);
            }
            for (x, y, r) in [(-13, -4, 7), (-5, -7, 9), (5, -6, 9), (13, -3, 7)] {
                d.oval((x + wind, y), (r, r - 2), 3);
                d.oval((x + wind - 1, y - 2), (r - 1, r - 4), 2);
            }
            d.stroke(
                &[
                    (-17 + wind, -6),
                    (-12 + wind, -8),
                    (-10, -8),
                    (-7, -12),
                    (-2, -12),
                    (3, -9),
                ],
                1,
                1,
            );
            if phase != 2 {
                let x = [0, 6, 0, -5][pose];
                d.polygon(
                    &[
                        (x, -4),
                        (x + 7, -4),
                        (x + 1, 3),
                        (x + 6, 3),
                        (x - 6, 14),
                        (x - 2, 6),
                        (x - 7, 6),
                    ],
                    1,
                );
            }
        }
        Rewind => {
            let curl = [5, 10, 16, 8][pose];
            let flip = [0, -3, -6, 2][pose];
            d.polygon(&[(-16, -8), (9, -13), (16, 8), (-10, 13)], 2);
            d.polygon(
                &[
                    (-14, -11),
                    (14, -11),
                    (14, 11 - curl),
                    (14 - curl, 11 + flip),
                    (-14, 11 + flip),
                ],
                1,
            );
            d.line((-13, -9), (13, -9), 1, 2);
            d.polygon(
                &[
                    (14, 11 - curl),
                    (14 - curl, 11 - curl),
                    (14 - curl, 11 + flip),
                ],
                2,
            );
            d.stroke(
                &[
                    (14 - curl, 10 + flip),
                    (14 - curl, 11 - curl),
                    (13, 11 - curl),
                ],
                0,
                3,
            );
            for x in [-1, 7] {
                d.polygon(&[(x - 9 - phase, 0), (x - phase, -6), (x - phase, 6)], 3);
            }
            d.line((-21, -5 + phase), (-17, -5 + phase), 1, 2);
            d.line((-20, 3 + phase), (-17, 3 + phase), 0, 1);
        }
        Talus => {
            // Split the ledge in staggered rows, then drop grit in the gaps.
            for (x, lean, top, shift) in [
                (-13, -6, -5, 1),
                (12, 7, -8, 3),
                (0, 2, -14, 0),
                (-6, -3, 0, 2),
                (7, 5, -2, 1),
            ] {
                let y = top + [0, 3, 7, 2][((phase + shift) % 4) as usize];
                let floor = if top < -4 { 9 } else { 13 };
                let tip = x + lean;
                d.polygon(
                    &[
                        (x - 8, floor),
                        (x - 5, y + 6),
                        (tip, y),
                        (x + 5, y + 5),
                        (x + 8, floor),
                    ],
                    3,
                );
                d.polygon(
                    &[
                        (x - 7, floor - 1),
                        (x - 4, y + 6),
                        (tip, y),
                        (x + 3, y + 5),
                        (x + 5, floor - 2),
                    ],
                    2,
                );
                d.polygon(
                    &[(x - 6, floor - 2), (x - 4, y + 6), (tip, y), (x, y + 8)],
                    1,
                );
                d.line((tip, y + 1), (x + 2, y + 6), 0, 1);
            }
            d.jewel((-10 - phase, -8 - phase), (2, 2));
            d.jewel((8 + phase, -12 + phase), (2, 2));
        }
        Chorus => {
            let rise = [0, -2, 0, 2][pose];
            d.oval((-9, -1), (12, 12), 2);
            d.oval((-10, -2), (10, 10), 1);
            d.oval((-5, -5), (11, 11), 0);
            for y in [-2, 2, 6] {
                d.stroke(
                    &[
                        (-10, y + 4),
                        (-4, y + rise),
                        (5, y - 1),
                        (12, y + 1),
                        (21, y - 3 - rise),
                    ],
                    0,
                    2,
                );
            }
            for (x, y) in [(-4, 5 + rise), (7, 8 - rise), (17, 2 + rise)] {
                d.line((x + 2, y), (x + 2, y - 11), 1, 3);
                d.line((x + 2, y - 11), (x + 4, y - 9), 1, 3);
                d.oval((x, y), (4, 3), 3);
                d.oval((x - 1, y - 1), (2, 1), 1);
            }
            d.star((3 + phase, -9), 4, 5);
        }
        _ => unreachable!(),
    }
}
