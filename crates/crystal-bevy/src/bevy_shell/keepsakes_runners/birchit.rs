//! Birchit carries the broad end of its tail high as the forepaws land.
//! The short hind legs tuck under the belly, then kick back together.

use super::{Cel, Ink, LINE, Point, Step, track};

const HONEY: Ink = [239, 189, 99];
const BARK: Ink = [90, 57, 33];
const COAT: [Ink; 2] = [HONEY, BARK];

fn foot(step: Step, fore: bool, far: bool) -> Point {
    if step.airborne() {
        let keys: &[_] = match (fore, far) {
            (true, false) => &[
                (0, 3, -5),
                (12, 13, -9),
                (18, 16, -8),
                (24, 20, -7),
                (30, 17, -5),
                (37, 16, -4),
                (48, 10, 0),
            ],
            (true, true) => &[
                (0, 8, -3),
                (12, 9, -5),
                (23, 10, -4),
                (37, 12, -8),
                (48, 16, -4),
            ],
            (false, false) => &[
                (0, -9, 0),
                (12, -15, -4),
                (23, -17, -5),
                (37, -11, -6),
                (48, -4, -5),
            ],
            (false, true) => &[
                (0, -13, -4),
                (12, -8, -7),
                (23, -9, -5),
                (37, -6, -3),
                (48, -6, -2),
            ],
        };
        return track(step.flight, keys);
    }
    let keys = match (fore, far) {
        (true, false) => [
            (0, 10, 0),
            (6, 4, 0),
            (8, 2, -3),
            (11, 3, -5),
            (14, 8, -8),
            (17, 15, -6),
            (20, 13, -3),
            (22, 10, 0),
        ],
        (true, true) => [
            (0, 16, -4),
            (4, 14, 0),
            (9, 9, 0),
            (11, 8, -3),
            (14, 6, -4),
            (17, 8, -5),
            (20, 14, -7),
            (22, 16, -4),
        ],
        (false, false) => [
            (0, -4, -5),
            (3, -2, -3),
            (5, -3, 0),
            (11, -9, 0),
            (14, -14, -3),
            (17, -15, -6),
            (20, -9, -7),
            (22, -4, -5),
        ],
        (false, true) => [
            (0, -6, -2),
            (1, -7, 0),
            (6, -12, 0),
            (9, -15, -3),
            (11, -13, -4),
            (15, -7, -7),
            (19, -4, -5),
            (22, -6, -2),
        ],
    };
    track(step.phase, &keys)
}

// The base always meets the haunch. The paddle follows on its own track
// so that its tip is still rising as the front paws take the weight.
fn paddle(s: &mut Cel<'_>, rear: Point, step: Step) {
    let (x, y) = if step.airborne() {
        track(
            step.flight,
            &[
                (0, -18, -17),
                (10, -19, -15),
                (20, -19, -14),
                (30, -18, -17),
                (43, -17, -21),
                (48, -17, -21),
            ],
        )
    } else {
        track(
            step.phase,
            &[
                (0, -17, -21),
                (3, -16, -21),
                (6, -16, -20),
                (9, -17, -18),
                (11, -18, -17),
                (15, -19, -16),
                (17, -19, -17),
                (20, -18, -20),
                (22, -17, -21),
            ],
        )
    };
    let base = (rear.0 - 3, rear.1 + 1);
    for (r, c) in [(3, LINE), (2, BARK)] {
        s.stroke(base, (x + 2, y + 2), r, c);
    }
    // Draw two distinct broken bands in the birch bark. The wider,
    // foreshortened cel trails the body just after push-off.
    let board: &[&str] = if y <= -19 {
        &[
            "....#####",
            "..##bbbbb##",
            ".#bbbbbbbbb#",
            ".#bbwwwwwbb#",
            "#bbwwwwwwwb#",
            "#bwww###wwb#",
            "#bw###wwwwb#",
            "#bwwwwwwwwb#",
            ".#bwww###wb#",
            ".#bww##wwwb#",
            "..#bbwwwwbb#",
            "...#bbwwwwbb#",
            "....##bbbbbbb",
            "......####bb",
        ]
    } else if y <= -16 {
        &[
            "....#####",
            "..##bbbbb##",
            ".#bbbbbbbbb#",
            "#bbwwwwwwwbb#",
            "#bwwwwwwwwwb#",
            "#bww#####wwb#",
            "#bwwwwwwwwwb#",
            ".#bwwwwwwwwb#",
            ".#bwww####wbb",
            "..#bwwwwwwwbb",
            "...##bwwwwbbb",
            ".....##bbbbbb",
            ".......#####",
        ]
    } else {
        &[
            "..#######",
            ".#bbbbbbb###",
            "#bbwwwwwwbbb#",
            "#bwwwwwwwwwbb",
            "#bww##wwwwwwb",
            "#bwww##ww##wb",
            "#bwwwwwwww#bb",
            ".#bwwwwwwwbbb",
            ".##bbwwwbbbb#",
            "...#########",
        ]
    };
    s.stamp(x - 6, y - board.len() as i32 / 2, &COAT, board);
}

fn leg(s: &mut Cel<'_>, joint: Point, pad: Point, fore: bool, far: bool) {
    let (u, v) = pad;
    let (x, y) = joint;
    let elbow = if fore {
        ((x + u) / 2 - 2, (y + v) / 2 - 1)
    } else {
        ((x * 2 + u) / 3 + 2, y + 3)
    };
    let wrist = if fore {
        (u - 1 - (u - x) / 5, v - 3)
    } else {
        ((u + elbow.0) / 2 - 3, v - 4)
    };
    let coat = if far { BARK } else { HONEY };
    for (r, c) in [(2, LINE), (1, coat)] {
        s.stroke(joint, elbow, if fore { r + 1 } else { r + 2 }, c);
        s.stroke(elbow, wrist, r, c);
        s.stroke(wrist, (u, v - 2), r, c);
    }
    let paw: &[&str] = if v == 0 {
        &[".####", "#bbbb#", "#bbbbb#", ".#bb#b#", "..####"]
    } else if !fore && u < x {
        &["...###", "..#bbb#", ".#bbbb#", "#b#bb#", ".###"]
    } else if fore && u < x + 2 {
        &["..###", ".#bbb#", ".#bbb#", ".#b#b#", "..###"]
    } else {
        &[".####", "#bbbb##", "#bbbbbb#", ".#bb#bb#", "..#####"]
    };
    s.stamp(u - 3, v - 4, &COAT, paw);
}

fn face(s: &mut Cel<'_>, (x, y): Point, step: Step) {
    // The white crest bends back on the long jump. A brief squint above
    // the paired incisors gives way to a wide eye before touchdown.
    let rise = if step.airborne() {
        track(
            step.flight,
            &[
                (0, 0, 0),
                (12, -2, 1),
                (22, -2, 1),
                (27, -1, 0),
                (38, -1, 0),
                (48, 0, 0),
            ],
        )
    } else {
        (0, 0)
    };
    s.stamp(
        x + 6 + rise.0,
        y + rise.1,
        &COAT,
        &[
            "....###",
            ".####ww##",
            "#wwwwwwww#",
            ".#wwwwwww#",
            "..#wwwww#",
            "...#####",
        ],
    );
    s.stamp(
        x,
        y + 2,
        &COAT,
        &[
            "...###.#wwwww####",
            ".##bbb##wwww##bbb#",
            "#bbbbbb#awwww#bbb#",
            "#bb##bbaaaawwa#b#",
            "#bb#bbaaaaawaaaa#",
            "#bbbbaaaaaaaaaaaa#",
            "#baaaaaaaaaaaaaaa#",
            "#aaaaaaaaaww##baa#",
            "#aaaaaaaaaww##waaa#",
            "#aaaaaaaaaww###aaa##",
            "#aaaaaaaaawwbb#aa###",
            ".#aaaaaaaaaaaaa###a#",
            ".#aaaaaaaaaaaaaaaa#",
            "..##aaaaaaaaaw#wa#",
            "....###aaaa#ww#w#",
            ".......#####ww#w#",
            "...........#####",
        ],
    );
    if step.airborne() && (14..=24).contains(&step.flight) {
        s.stamp(x + 10, y + 9, &COAT, &["aaaaa", "baaaa", "a###a", "aaaaa"]);
    }
}

// The barrel rolls with the shoulders, with its lowest point over the
// weight-bearing paw. Use the same joint positions for both layers.
fn torso(s: &mut Cel<'_>, (x, y): Point, (u, v): Point) {
    for i in x - 7..=u + 5 {
        let center = track(i, &[(x, y, 0), (u, v, 0)]).0;
        let edge = (x - i).max(i - u).max(0);
        let radius = [7, 7, 7, 6, 6, 5, 4, 2][edge as usize];
        let top = center - radius;
        let belly = center + radius;
        for j in top..=belly {
            let ink = if i == x - 7 || i == u + 5 || j == top || j == belly {
                LINE
            } else if j >= belly - 2 {
                BARK
            } else {
                HONEY
            };
            s.dot(i, j, ink);
        }
    }
}

pub(super) fn draw(s: &mut Cel<'_>, step: Step) {
    let (rear, front, head) = if step.airborne() {
        let t = step.flight;
        (
            track(
                t,
                &[
                    (0, -6, -12),
                    (10, -7, -13),
                    (22, -7, -15),
                    (36, -6, -17),
                    (48, -6, -15),
                ],
            ),
            track(
                t,
                &[
                    (0, 5, -15),
                    (9, 6, -18),
                    (24, 6, -16),
                    (37, 5, -12),
                    (48, 5, -12),
                ],
            ),
            track(
                t,
                &[
                    (0, 0, -29),
                    (10, 1, -32),
                    (21, 2, -32),
                    (27, 2, -30),
                    (32, 2, -30),
                    (40, 1, -28),
                    (48, 0, -28),
                ],
            ),
        )
    } else {
        let t = step.phase;
        (
            track(
                t,
                &[
                    (0, -6, -15),
                    (3, -6, -13),
                    (6, -5, -12),
                    (9, -5, -11),
                    (11, -6, -12),
                    (16, -7, -15),
                    (19, -7, -16),
                    (21, -6, -15),
                    (22, -6, -15),
                ],
            ),
            track(
                t,
                &[
                    (0, 5, -12),
                    (3, 5, -10),
                    (6, 4, -11),
                    (9, 4, -13),
                    (11, 5, -15),
                    (16, 6, -16),
                    (18, 5, -15),
                    (22, 5, -12),
                ],
            ),
            track(
                t,
                &[
                    (0, 0, -28),
                    (4, 0, -27),
                    (8, 0, -27),
                    (11, 0, -29),
                    (15, 1, -30),
                    (17, 0, -30),
                    (18, 0, -29),
                    (21, 0, -29),
                    (22, 0, -28),
                ],
            ),
        )
    };
    paddle(s, rear, step);
    for far in [true, false] {
        leg(s, rear, foot(step, false, far), false, far);
        leg(s, front, foot(step, true, far), true, far);
        if far {
            torso(s, rear, front);
        }
    }
    s.stamp(
        rear.0 - 4,
        rear.1 - 4,
        &COAT,
        &[
            "..aaaaa",
            ".aaaaaaa",
            "aaaaaabba",
            "aaaaaaaab",
            "aaaaaaaab",
            ".aaaaaaa",
        ],
    );
    s.stroke((front.0 - 2, front.1 - 2), front, 2, HONEY);
    s.stroke(
        (front.0 - 1, front.1 - 4),
        (head.0 + 4, head.1 + 8),
        3,
        HONEY,
    );
    face(s, head, step);
}

#[cfg(test)]
mod tests {
    use super::super::{BASE, Runner, WIDTH};
    use super::{Cel, Step, draw, foot};
    use image::RgbaImage;

    #[test]
    fn gathered_stance_has_four_visible_paws() {
        let mut out = RgbaImage::new(WIDTH as u32, (BASE + 1) as u32);
        draw(
            &mut Cel {
                out: &mut out,
                x: WIDTH as i32 / 2,
                y: BASE,
            },
            Step::at(Runner::Birchit, 24 + 5),
        );
        let mut count = 0;
        let mut in_paw = false;
        for x in 0..out.width() {
            let planted = out.get_pixel(x, BASE as u32)[3] != 0;
            if planted && !in_paw {
                count += 1;
            }
            in_paw = planted;
        }
        assert_eq!(count, 4);
    }

    #[test]
    fn each_of_the_four_paws_has_a_fixed_contact_patch() {
        for (fore, far, start, end, first) in [
            (true, false, 0, 6, 10),
            (true, true, 4, 9, 14),
            (false, false, 5, 11, -3),
            (false, true, 1, 6, -7),
        ] {
            for t in start..=end {
                let step = Step::at(Runner::Birchit, 24 + t);
                assert_eq!(foot(step, fore, far), (first - (t - start), 0));
            }
        }
    }
}
