//! Kindlit's sprint. Keep the eyes level as the shoulder blades rise and
//! fall, gather the spine over the planted feet and open up on the bound.
use super::{Cel, Ink, LINE, Point, Step, WHITE, track};

const COAT: Ink = [239, 173, 99];
const CHARCOAL: Ink = [66, 57, 66];
const INKS: [Ink; 2] = [COAT, CHARCOAL];

// Track the bottom of each paw in trail coordinates. A paw moves one
// pixel back for each pixel of travel while it bears weight.
fn pad(step: Step, fore: bool, far: bool) -> Point {
    if step.airborne() {
        let path: &[_] = match (fore, far) {
            (true, false) => &[
                (0, 14, -8),
                (8, 19, -11),
                (16, 20, -10),
                (23, 19, -8),
                (30, 12, -5),
                (36, 10, -4),
                (42, 15, -4),
                (48, 11, 0),
            ],
            (true, true) => &[
                (0, 9, -7),
                (10, 11, -6),
                (17, 10, -5),
                (27, 14, -4),
                (35, 18, -7),
                (40, 20, -7),
                (44, 19, -6),
                (48, 19, -7),
            ],
            (false, false) => &[
                (0, -10, 0),
                (8, -18, -5),
                (17, -21, -9),
                (25, -20, -10),
                (35, -11, -7),
                (41, -13, -6),
                (48, -18, -7),
            ],
            (false, true) => &[
                (0, -20, -6),
                (10, -11, -3),
                (18, -10, -4),
                (25, -11, -5),
                (34, -18, -8),
                (39, -19, -8),
                (48, -8, -3),
            ],
        };
        return track(step.flight, path);
    }
    if fore {
        let t = (step.phase + if far { 27 } else { 0 }) % 32;
        track(
            t,
            &[
                (0, 11, 0),
                (10, 1, 0),
                (12, 3, -4),
                (15, 7, -6),
                (18, 9, -7),
                (21, 12, -9),
                (23, 14, -8),
                (27, 19, -7),
                (29, 17, -4),
                (32, 11, 0),
            ],
        )
    } else if far {
        // The far hock swings below the recovering leg, then sweeps
        // behind the tail at push-off. Leave its planted track intact.
        track(
            step.phase,
            &[
                (0, -8, -3),
                (3, -4, -4),
                (6, 0, -3),
                (8, 0, 0),
                (18, -10, 0),
                (21, -17, -4),
                (23, -20, -6),
                (25, -20, -7),
                (28, -12, -4),
                (32, -8, -3),
            ],
        )
    } else {
        let t = step.phase;
        track(
            t,
            &[
                (0, -18, -7),
                (3, -16, -10),
                (5, -12, -10),
                (9, -6, -8),
                (11, -1, -5),
                (13, 0, 0),
                (23, -10, 0),
                (26, -16, -4),
                (28, -18, -8),
                (30, -20, -9),
                (32, -18, -7),
            ],
        )
    }
}

// Broad charcoal snowshoes. Flex the toes under the wrist in recovery,
// fan them forward to reach and flatten the sole when it takes weight.
fn paw(s: &mut Cel<'_>, (x, y): Point, fore: bool, far: bool, stretch: i32) {
    let rows: &[&str] = if far {
        &[".#####", "#bbbbb#", "#bbbbbb#", "#bbb#bb#", ".######"]
    } else if y == 0 {
        &[
            "..#####",
            ".#bbbbb##",
            "#bbbbbbbb#",
            "#bbbb#bb#b#",
            "#bbb#bbb#b#",
            ".#########",
        ]
    } else if !fore && stretch < -3 {
        &[
            "...#####",
            "..#bbbbb#",
            ".#bbbbbb#",
            "#bbbbbbb#",
            "#bb#bbb#",
            "#b#bbb#",
            ".#####",
        ]
    } else if fore && stretch < 3 {
        &[
            ".#####",
            "#bbbbb#",
            "#bbbbbb#",
            "#bb#bb#b#",
            "#bb#bb#b#",
            ".#######",
        ]
    } else {
        &[
            "..####",
            ".#bbbb##",
            "#bbbbbbb#",
            "#bbbb#bbb#",
            ".#bbb#b#b#",
            "..#######",
        ]
    };
    let left = if far {
        3
    } else if y == 0 {
        5
    } else if fore && stretch < 3 {
        3
    } else {
        4
    };
    s.stamp(x - left, y + 1 - rows.len() as i32, &INKS, rows);
}

fn leg(s: &mut Cel<'_>, root: Point, toe: Point, fore: bool, far: bool) {
    let (x, y) = root;
    let (u, v) = toe;
    let tucked = (12 + y - v).clamp(0, 6);
    let knee = if fore {
        ((x + u) / 2 - 1 - tucked / 3, (y + v - 2) / 2)
    } else {
        (x + 2 + (u - x) / 3, y + 3)
    };
    let heel = if fore {
        (u - 1 - (u - x) / 5, v - 4)
    } else {
        ((knee.0 + u) / 2 - 4, (knee.1 + v) / 2 - 1)
    };
    let fur = if far { CHARCOAL } else { COAT };
    for (r, c) in [(3, LINE), (2, fur)] {
        s.stroke(root, knee, if fore || far { r + 1 } else { r + 2 }, c);
        s.stroke(knee, heel, r, if r == 2 { COAT } else { c });
        s.stroke(heel, (u, v - 3), r, if r == 3 { LINE } else { CHARCOAL });
    }
    paw(s, toe, fore, far, u - x);
}

fn body(s: &mut Cel<'_>, hip: Point, shoulder: Point, arch: i32) {
    let (x, y) = hip;
    let (u, v) = shoulder;
    let rise = (x + u) / 2;
    // The lower edge rises at the waist and drops again at the bib.
    for i in x - 5..=u + 4 {
        let edge = (x - i).max(i - u).max(0);
        let mid = (y + v) / 2 - arch;
        let spine = track(i, &[(x, y, 0), (rise, mid, 0), (u, v, 0)]).0;
        let top = spine - 7 + [0, 0, 0, 1, 2, 4][edge as usize];
        let belly = spine + track(i, &[(x, 6, 0), (rise, 6, 0), (u, 7, 0)]).0
            - [0, 0, 0, 1, 2, 4][edge as usize];
        for j in top..=belly {
            let c = if j == top || j == belly || i == x - 5 || i == u + 4 {
                LINE
            } else if i >= u - 3 && j >= v - 1 {
                WHITE
            } else {
                COAT
            };
            s.dot(i, j, c);
        }
    }
}

fn tail(s: &mut Cel<'_>, hip: Point, step: Step) {
    let (sweep, rise) = if step.airborne() {
        track(
            step.flight,
            &[
                (0, -1, 0),
                (9, -2, 2),
                (19, -2, 2),
                (32, 0, -1),
                (40, 1, -4),
                (48, 0, -2),
            ],
        )
    } else {
        track(
            step.phase,
            &[
                (0, 0, -2),
                (7, 1, -4),
                (14, 0, -3),
                (22, -1, 0),
                (27, -1, 1),
                (32, 0, -2),
            ],
        )
    };
    s.stroke((hip.0 - 7, hip.1 - 4 + rise), hip, 3, LINE);
    s.stamp(
        hip.0 - 11 + sweep,
        hip.1 - 11 + rise,
        &INKS,
        &[
            "...#####",
            ".##bbbbb#",
            "#bbbbbbbb#",
            "#bbbbbbbbb#",
            "#bbbbbbbaa#",
            "#bbbbbaaaa#",
            ".#bbbaaaaa#",
            "..#baaaaaa#",
            "...###aaa#",
            "......###",
        ],
    );
}

// Each tip wavers independently. The shorter cel leans farther back
// into the wind. The black ear cuts into the flame at the same point
// on all four cels, including when the ear folds on the long leap.
fn flame(s: &mut Cel<'_>, x: i32, y: i32, phase: i32) {
    const FIRE: [Ink; 3] = [[189, 49, 24], [255, 105, 44], [255, 223, 88]];
    let tongue: &[&str] = match phase.rem_euclid(4) {
        0 => &[
            "..aaa",
            "...aba",
            "...abba",
            "..aabbba",
            "..abbbba..a",
            "...abbbaaab",
            "....abbcbba",
            "....abcccba",
            ".....abc#ba",
            ".....ab##a",
            "......###",
        ],
        1 => &[
            ".aaa",
            "..aba",
            "...abba",
            "a..abbaa",
            ".aaabbbba",
            "..abbbbbaa",
            "...abbbcbba",
            "....abcccba",
            ".....abc#ba",
            ".....ab##a",
            "......###",
        ],
        2 => &[
            "....",
            "aaa",
            ".aaba",
            "...abbaa",
            "...abbbbaa",
            "...abbbbba",
            "....abbcbba",
            ".....abccba",
            ".....abc#ba",
            ".....ab##a",
            "......###",
        ],
        _ => &[
            ".....",
            "..aa",
            "...aba",
            "...abba",
            "...abbba..a",
            "....abbbaab",
            "....abbcbba",
            "....abcccba",
            ".....abc#ba",
            ".....ab##a",
            "......###",
        ],
    };
    s.stamp(x - 7, y - 10, &FIRE, tongue);
}

fn face(s: &mut Cel<'_>, (x, y): Point, step: Step) {
    // Two extra flickers during the leap leave the phase continuous
    // when the front foot touches down.
    let tick = if step.airborne() {
        23 + step.flight * 41 / 48
    } else {
        step.phase
    };
    let lean = if step.airborne() {
        track(
            step.flight,
            &[(0, 0, 0), (9, -3, 1), (25, -4, 2), (39, -2, 0), (48, 0, 0)],
        )
    } else {
        (0, 0)
    };
    s.stamp(
        x + 12,
        y - 4,
        &INKS,
        &[
            "...##", "..####", ".#bb###", "#bb#ww#", "#bbwww#", ".#bwww#", "..#bbw#", "...####",
        ],
    );
    flame(s, x + 16 + lean.0 / 2, y - 3, tick / 4 + 2);
    // Wide white mask under the near eye and two points on the cheek.
    // Keep a four-pixel muzzle and a short upturn to the closed mouth.
    s.stamp(
        x,
        y,
        &INKS,
        &[
            ".......#######",
            ".....##aaaaaaa##",
            "...##aaaaaaaaaaa#",
            "..#aaaaaaaaaaaaaa#",
            "..#aaaaaaaaaaaaaaa#",
            ".#aaaaaaaaaawwwaawa#",
            "#baaaaaaaa####wwawa#",
            ".#aaaaaaw#www##wwww#",
            "..#aaaaw#www#w#wwww##",
            ".#baawww#www###wwwwa##",
            "#aaawwwwwwww#a#www##aa#",
            ".#aawwwwwwwwwwwwww###w#",
            "..#aaawwwwwwwwwwwwwww#",
            ".#aaaawwwwww#wwwwwww#",
            "..###aawwwwww#######",
            ".....##wwwwwwwwwww#",
            ".......wwww#######",
        ],
    );
    if lean.0 <= -2 {
        s.stamp(
            x - 4,
            y - 3 + lean.1,
            &INKS,
            &[
                "######",
                ".#bbbb###",
                ".#bwwbbbb##",
                "..#wwwwwbbb#",
                "...#wwwwbbaa",
                "...##wwbbaaa",
                ".....#baaaa",
                "......##aa",
            ],
        );
    } else {
        s.stamp(
            x - 1,
            y - 5 + lean.1,
            &INKS,
            &[
                "..###",
                ".##bb##",
                ".#bbbbb#",
                "#b#w#bbb#",
                "#bww#bbb#",
                "#bwwwbbb#",
                "#bwww#bb#",
                "#bwwwwba",
                ".#bwwbaa",
                "..##aaa",
            ],
        );
    }
    flame(s, x + 2 + lean.0, y - 4 + lean.1, (tick + 2) / 4);
}

pub(super) fn draw(s: &mut Cel<'_>, step: Step) {
    let p = step.phase;
    let (hip, shoulder, arch) = if step.airborne() {
        let a = step.flight;
        (
            track(
                a,
                &[
                    (0, -9, -13),
                    (10, -11, -15),
                    (22, -11, -17),
                    (34, -8, -17),
                    (41, -9, -18),
                    (48, -9, -17),
                ],
            ),
            track(
                a,
                &[
                    (0, 6, -18),
                    (10, 7, -19),
                    (20, 7, -17),
                    (31, 5, -15),
                    (43, 5, -13),
                    (48, 5, -13),
                ],
            ),
            track(
                a,
                &[(0, 0, 0), (20, 0, 0), (32, 2, 0), (39, 2, 0), (48, 0, 0)],
            )
            .0,
        )
    } else {
        (
            track(
                p,
                &[
                    (0, -9, -17),
                    (5, -9, -16),
                    (9, -8, -15),
                    (13, -9, -14),
                    (17, -9, -12),
                    (20, -9, -12),
                    (23, -9, -13),
                    (28, -10, -17),
                    (30, -10, -17),
                    (32, -9, -17),
                ],
            ),
            track(
                p,
                &[
                    (0, 5, -13),
                    (4, 5, -11),
                    (8, 5, -12),
                    (13, 5, -14),
                    (17, 5, -15),
                    (20, 5, -16),
                    (23, 6, -18),
                    (27, 7, -16),
                    (30, 6, -14),
                    (32, 5, -13),
                ],
            ),
            track(
                p,
                &[(0, 0, 0), (5, 1, 0), (12, 2, 0), (17, 2, 0), (23, 0, 0)],
            )
            .0,
        )
    };
    let ((x, y), (u, v)) = (hip, shoulder);
    leg(s, hip, pad(step, false, true), false, true);
    leg(s, shoulder, pad(step, true, true), true, true);
    tail(s, hip, step);
    body(s, hip, shoulder, arch);
    leg(s, hip, pad(step, false, false), false, false);
    leg(s, shoulder, pad(step, true, false), true, false);
    // Break the inner outlines where the limbs join the torso.
    s.stroke((x - 2, y - 2), (x + 2, y + 1), 3, COAT);
    s.stroke((x + 1, y - 3), (x + 3, y - 1), 2, COAT);
    // Short charcoal creases describe the turn of the hip.
    s.stamp(x, y - 1, &INKS, &[".b..", ".bb.", "bbb.", ".b#.", "..#."]);
    s.stroke((u - 2, v - 1), (u, v + 1), 2, COAT);
    s.stamp(u - 6, v, &INKS, &["..bbba", ".bbbba", "bbbaaa"]);
    // Hold the gaze on a separate arc. The chest absorbs touchdown.
    let head = if step.airborne() {
        track(
            step.flight,
            &[
                (0, 1, -31),
                (10, 3, -32),
                (23, 3, -31),
                (33, 2, -29),
                (40, 1, -28),
                (48, 1, -28),
            ],
        )
    } else {
        track(
            p,
            &[
                (0, 1, -28),
                (4, 1, -27),
                (10, 0, -28),
                (15, 0, -29),
                (19, 1, -30),
                (23, 1, -31),
                (25, 2, -31),
                (26, 2, -30),
                (27, 1, -30),
                (29, 1, -29),
                (31, 1, -29),
                (32, 1, -28),
            ],
        )
    };
    // The white bib rides the breastbone under the jaw. Leave its
    // lower edge visible over the upper arm in full extension.
    s.stamp(
        u - 3,
        v - 2,
        &INKS,
        &[
            ".wwwwwwww#",
            ".wwwwwwwww#",
            ".wwwwwwwwww#",
            ".wwwwwwwwww#",
            ".bwwwwwwww#",
            "..#wwwwww#",
            "...#wwww#",
            "....#ww#",
            ".....##",
        ],
    );
    face(s, (head.0, head.1 - 1), step);
}

#[cfg(test)]
mod tests {
    use super::super::Runner;
    use super::{Step, pad};
    #[test]
    fn planted_pads_follow_the_trail() {
        for (fore, start, x) in [(true, 0, 11), (false, 13, 0)] {
            for i in 0..=10 {
                let step = Step::at(Runner::Kindlit, 24 + start + i);
                assert_eq!(pad(step, fore, false), (x - i, 0));
                let other = Step::at(Runner::Kindlit, 24 + start + i + if fore { 5 } else { -5 });
                assert_eq!(pad(other, fore, true), (x - i, 0));
            }
        }
    }
}
