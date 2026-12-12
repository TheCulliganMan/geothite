//! Pouchid's gold slipper hangs below the face. The white hood curls
//! over the forehead and the long side petal streams behind the runner.
use super::{Cel, Ink, LINE, Point, Step, track};

const BLOOM: Ink = [255, 214, 99];
const LEAF: Ink = [49, 132, 57];
const INKS: [Ink; 2] = [BLOOM, LEAF];

fn toe(step: Step, far: bool) -> Point {
    if step.airborne() {
        let a = step.flight;
        if far {
            track(
                a,
                &[
                    (0, 9, -5),
                    (9, 11, -6),
                    (19, 7, -8),
                    (25, 2, -7),
                    (35, -8, -4),
                    (41, -11, -4),
                    (48, -11, -6),
                ],
            )
        } else {
            track(
                a,
                &[
                    (0, -5, 0),
                    (9, -11, -3),
                    (16, -10, -6),
                    (24, -4, -7),
                    (31, 5, -6),
                    (39, 10, -4),
                    (45, 8, -2),
                    (48, 5, 0),
                ],
            )
        }
    } else {
        let t = (step.phase + if far { 16 } else { 0 }) % 32;
        track(
            t,
            &[
                (0, 5, 0),
                (10, -5, 0),
                (13, -10, -2),
                (16, -12, -4),
                (18, -11, -4),
                (20, -8, -4),
                (22, -2, -4),
                (24, 6, -3),
                (26, 10, -3),
                (28, 11, -3),
                (30, 7, -2),
                (32, 5, 0),
            ],
        )
    }
}

fn root(s: &mut Cel<'_>, base: i32, (x, y): Point, far: bool) {
    // The root grows straight from the base of the slipper.
    let join = (x.clamp(-7, 6), base - 3);
    let heel = (x - x.signum(), y - 4);
    s.stroke(join, heel, 2, LINE);
    s.stroke(join, heel, 1, BLOOM);
    let tips = if far && y == 0 {
        &[
            "........", "..####..", ".#aaaa#.", "#aaaaaa#", "#aaa#a#.", ".#####..",
        ]
    } else if y == 0 {
        &[
            "..###...", ".#aaa#..", "#aaaaa##", "#aaaaaa#", "#aa#aa##", ".#####..",
        ]
    } else if x <= -5 {
        &[
            "...####.", ".##aaaa#", "#aaaaa##", "#a#aa#..", "##aa#...", "..##....",
        ]
    } else if x > 5 {
        &[
            "...###..", "..#aaa##", ".#aaaaa#", ".#aaa#a#", "..#aa##.", "...##...",
        ]
    } else {
        &[
            "..###...", ".#aaa#..", "#aaaaa#.", "#aa#aa#.", ".##aa#..", "...##...",
        ]
    };
    s.stamp(x - 3, y - 5, &INKS, tips);
    if y >= base + 3 {
        s.stroke((x - x.signum(), y - 5), (x, y - 3), 0, BLOOM);
    }
}

// The lip rolls out from a dark recess on either side of the face.
// A stripe of white follows the dip at the front of the pouch.
const SLIPPER: &[&str] = &[
    "..........#####....###",
    "........##bbbbb####bbb##",
    ".......#bbbbbb#####bbbbb#",
    "......#bbbbb##aaaaa##bbb##",
    "......#bbb##aaaaaaaaa##bww#",
    ".....#bbb#aaaaaaaaaaaaa#aww#",
    ".....#bb#aaaaaaaaaaaaaaa#aww#",
    "....###b#aaaaaaaaaaaaaaa##aww#",
    "....#bb##aaaaaaaaaaaaaaa#.#ww#",
    "...#bbb##aaaaaaaaaaaaaaa#..#w#",
    "...#bbbb#aaaaaaaaaaaaaaa#..##",
    "..#bbwbb##aaaaaaaaaaaaa####",
    "..#bwbbb#w#aaaaaaaaaaa###w#",
    ".#bwbbbb#ww###aaaaaaa##wwa#",
    ".#bbbbbbb#awwa#######awwaa#",
    "#bbbbbbbb#aaaawwwwwwwaaaaaa#",
    "#bbbbbbbbbaaaaaaaaaaaaaaaaaa#",
    "#bbbb#bbbbaaaaaaaaaaaaaaawwaa#",
    "#bbbb#bbbbaaaaaaaaaaaaaawwwaa#",
    ".#bbbb#bbbaaaaaaaaaaaawaaaaaa#",
    ".#bbbb#bbbbaaaaaaaaaaaaaaaaaa#",
    "..##bb#bbbbbaaaaaaaaaaaaaaaa#",
    "....###bbbbbbaaaaaaaaaaaaaa#",
    "......###bbbbbbaaaaaaaaaa##",
    ".........###bbbaaaaaaa###",
    "............##########",
];

const PETAL: &[&str] = &[
    "...........####",
    ".........##wwww##",
    "......###wwwaaaww#",
    "....##wwwaaaaww##",
    "...#wwaawwww###",
    "..#wawww####",
    ".#waww##",
    "#www##",
    "#ww#",
    "#w#",
    "##",
];

// Keep both eyes, the smile and the white lip markings together as
// the pouch leans. Pouchid squints once at the top of the long jump.
fn face(s: &mut Cel<'_>, x: i32, y: i32, flight: i32) {
    let eyes = if (19..=26).contains(&flight) {
        [".##....##.", "#..#..#..#", ".........."]
    } else {
        [".##....##.", ".##....##.", ".##....##."]
    };
    s.stamp(x, y, &INKS, &eyes);
    s.stamp(x - 2, y + 4, &INKS, &["ww...####.ww", "......##...."]);
}

fn hood(s: &mut Cel<'_>, x: i32, y: i32, curl: i32) {
    let petals = if curl < 0 {
        &[
            ".........#######",
            ".......##wwwwwww###",
            "......#wwwaaawwwwww##",
            ".....#wwaawwwaawwwwww#",
            "....#wwaawwwwwwaaaaww#",
            "...#wwaawww####wwwwww#",
            "..#wwaaww##bbbb######",
            ".#wwaaww#bbbbbb#",
            ".#wwaww#bbbbbb#",
            ".#wwww#",
            "#wwww#",
            "#www#",
            "#ww#",
            "#w#",
            "##",
        ]
    } else if curl > 0 {
        &[
            ".......########",
            ".....##wwwwwwww##",
            "....#wwwwaaawwwww##",
            "...#wwwaawwwaawwwww#",
            "...#wwaawwwwwwaawwww#",
            "..#wwaawww###wwaawww#",
            ".#wwaaww##bbb##wwaww#",
            ".#wwaww#bbbbbbb##www#",
            "#wwwaw#bbbbbbb#..#ww#",
            "#wwww#............###",
            "#www#",
            "#ww#",
            "#ww#",
            "#w#",
            "##",
        ]
    } else {
        &[
            "........#######",
            "......##wwwwwww##",
            ".....#wwwwaaawwww##",
            "....#wwwaawwwaawwww#",
            "...#wwwaawwwwwwaawww#",
            "..#wwwaawww####wwawww#",
            "..#wwaaww##bbbb##wwww#",
            ".#wwaaww#bbbbbbbb###w#",
            ".#wwaww#bbbbbb#....##",
            "#wwww##",
            "#www#",
            "#www#",
            "#ww#",
            "#w#",
            "##",
        ]
    };
    s.stamp(x - 9, y - 32, &INKS, petals);
}

fn posture(step: Step) -> Point {
    if step.airborne() {
        track(
            step.flight,
            &[
                (0, -7, 1),
                (9, -9, 0),
                (19, -10, -1),
                (29, -10, 0),
                (40, -9, 1),
                (48, -6, 1),
            ],
        )
    } else {
        track(
            step.phase % 16,
            &[
                (0, -6, 1),
                (3, -4, 2),
                (6, -5, 2),
                (10, -7, 1),
                (13, -8, 0),
                (16, -6, 1),
            ],
        )
    }
}

pub(super) fn draw(s: &mut Cel<'_>, step: Step) {
    let (base, lean) = posture(step);
    // Keep one unbroken gold vein as the white hood trails and folds.
    let curl = if step.airborne() {
        match step.flight {
            6..=27 => -1,
            39.. => 1,
            _ => 0,
        }
    } else {
        match step.phase % 16 {
            4..=5 | 9..=12 => 0,
            6..=8 => -1,
            _ => 1,
        }
    };
    for far in [true, false] {
        root(s, base, toe(step, far), far);
    }
    s.stamp(lean - 19 + curl, base - 25 + curl, &INKS, PETAL);
    for (i, &row) in SLIPPER.iter().enumerate() {
        let shift = if i < 19 {
            lean
        } else if i < 23 {
            lean / 2
        } else {
            0
        };
        s.stamp(-14 + shift, base - 25 + i as i32, &INKS, &[row]);
    }
    // On contact the head dips behind the lip before the hood settles.
    let dip = i32::from(base >= -5);
    face(s, lean - 1, base - 20 + dip, step.flight);
    hood(s, lean, base - 1 + dip, curl);
}

#[cfg(test)]
mod tests {
    use super::super::{Runner, Runners, WHITE};
    use super::{LINE, Step, posture, toe};
    use image::RgbaImage;

    #[test]
    fn alternate_roots_stay_still_until_push_off() {
        for i in 0..=10 {
            for (offset, far) in [(0, false), (16, true)] {
                assert_eq!(
                    toe(Step::at(Runner::Pouchid, 24 + i + offset), far),
                    (5 - i, 0)
                );
            }
        }
    }

    #[test]
    fn both_views_keep_the_face_above_the_slipper_and_the_roots_planted() {
        let models = Runners::new();
        for d in -24..56 {
            let step = Step::at(Runner::Pouchid, d);
            let (base, lean) = posture(step);
            let eyes = base - 20 + i32::from(base >= -5);
            for view in [None, Some(&models)] {
                let mut pixels = RgbaImage::new(160, 144);
                step.draw_on(&mut pixels, 80, view);
                let color = |x: i32, y: i32| {
                    pixels
                        .get_pixel((80 + x) as u32, (120 - step.lift() + y) as u32)
                        .0
                };
                let ink = |x, y| color(x, y)[..3] == LINE;
                for x in [lean, lean + 6] {
                    assert!(!ink(x - 1, eyes) && !ink(x + 2, eyes), "eye width at {d}");
                    assert!(ink(x, eyes) && ink(x + 1, eyes), "eye at {d}");
                    assert_eq!(ink(x, eyes + 2), !(19..=26).contains(&step.flight));
                }
                assert!((2..=5).all(|dx| ink(lean + dx, eyes + 4)), "smile at {d}");
                assert_eq!(color(lean + 3, base - 10)[..3], WHITE, "rim at {d}");
                if !step.airborne() && step.phase % 16 <= 10 {
                    let x = 5 - step.phase % 16;
                    assert!((-2..=2).all(|dx| ink(x + dx, 0)), "root at {d}");
                }
            }
        }
    }
}
