//! Segmented bodies, jointed legs and wing venation.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, DARK, EARS, FEET, HEAD, INK, LEFT_FOOT, LEFT_HIND, LIGHT, Model, Planform, Point,
    RIGHT_FOOT, RIGHT_HIND, WHITE, WINGS, blade,
};

// Sweep continuous abdominal rings back from the thorax. A family-specific
// profile controls the bulge and pigment on each side of every segment.
fn abdomen(
    m: &mut Model,
    [front, rear]: [Point; 2],
    [width, height, arch]: [i32; 3],
    profile: impl Fn(f32, f32, f32) -> (f32, usize),
) {
    let [from, to] = [front, rear].map(|p| Vec3::from_array(p.map(|v| v as f32)));
    let colors = [WHITE, LIGHT, DARK, INK].map(|c| m.pigment(c));
    m.surface(BODY, "abdomen", [32, 36], |row, angle| {
        let t = row as f32 / 36.;
        let (up, x) = angle.sin_cos();
        let (girth, color) = profile(t, x, up);
        let r = (PI * t).sin().max(0.).sqrt() * girth;
        let center = from.lerp(to, t) + Vec3::Y * (4. * arch as f32 * t * (1. - t));
        let point = center + r * Vec3::new(x * width as f32, up * height as f32, 0.);
        (point, colors[color])
    });
}

fn legs(m: &mut Model, color: usize, height: i32, spread: i32) {
    legs_from(m, color, height, spread, [7, height - 3, 12]);
}

// The middle legs follow the opposite pair in a tripod gait. Insects with
// a high, narrow thorax need the upper segments to reach inside the chest
// even as the legs tuck back in flight.
fn legs_from(m: &mut Model, color: usize, height: i32, spread: i32, [x, y, z]: Point) {
    for (s, fore, middle, rear) in [
        (-1, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND),
        (1, RIGHT_FOOT, LEFT_FOOT, RIGHT_HIND),
    ] {
        for (i, joint) in [(-1, rear), (0, middle), (1, fore)] {
            let knee = [s * (spread - 8), height, i * 21];
            let toe = [s * spread, 4, i * 28];
            m.taper(joint, color, [s * x, y, i * z], knee, 5, 4);
            m.ball(joint, color, knee, [5; 3]);
            m.ball(joint, INK, [knee[0] + 4 * s, height, knee[2]], [2, 3, 3]);
            m.taper(joint, color, knee, toe, 4, 2);
            m.tilt(joint, color, toe, [4, 4, 6], [0, s * i * 24, 0]);
            for claw in [-1, 1] {
                m.taper(
                    joint,
                    color,
                    [toe[0], 5, toe[2] + 2],
                    [toe[0] + 3 * claw, 1, toe[2] + 9],
                    2,
                    0,
                );
            }
        }
    }
}

fn feelers(m: &mut Model, stalk: usize, bulb: usize, [x, y, z]: Point, h: i32) {
    for (s, ear) in EARS {
        m.hinge(ear, [x * s, y, z]);
        let bend = [s * (x + 6), y + h - 3, z + 3];
        let end = [s * (x + 13), y + h, z + 9];
        m.taper(ear, stalk, [x * s, y, z], bend, 3, 2);
        m.ball(ear, stalk, bend, [3; 3]);
        m.taper(ear, stalk, bend, end, 2, 2);
        m.ball(ear, bulb, end, [5; 3]);
        m.ball(ear, WHITE, [end[0] - 2, end[1] + 2, end[2] + 3], [2; 3]);
    }
}

pub(super) fn bee(m: &mut Model, name: &str) {
    let worker = name == "rustlebee";
    let queen = name == "rivetqueen";
    let width = if queen { 32 } else { 24 };
    let span = if queen {
        78
    } else if worker {
        57
    } else {
        65
    };
    // The rusty patch sits within the yellow band between two dark
    // ridges. In later stages it becomes an exposed plate on either side.
    abdomen(
        m,
        [[0, 39, 20], [0, 32, -55]],
        [width, width, 4],
        |t, x, up| {
            let band = t + 0.042 * up;
            let seam = (0.22..0.38).contains(&band) || (0.57..0.72).contains(&band);
            let patch = (0.38..0.59).contains(&t) && x.abs() > 0.74 && up > 0.;
            let pigment = if seam && !patch || t > 0.91 {
                DARK
            } else {
                LIGHT
            };
            let ridge = if seam { 0.065 } else { 0. };
            (0.93 + 0.15 * t + ridge, pigment)
        },
    );
    m.taper(BODY, DARK, [0, 36, -45], [0, 27, -66], 8, 0);
    m.ball(BODY, DARK, [0, 46, 11], [23, 22, 24]);
    m.ball(
        BODY,
        if worker { LIGHT } else { WHITE },
        [0, 53, 15],
        [26, 19, 25],
    );
    m.ball(HEAD, DARK, [0, 60, 30], [21, 19, 20]);
    m.ball(
        HEAD,
        if worker { WHITE } else { DARK },
        [0, 51, 43],
        [14, 10, 8],
    );
    let jaw = m.jaw([0, 48, 42]);
    m.ball(jaw, INK, [0, 48, 50], [7, 3, 3]);
    m.ball(
        jaw,
        if worker { WHITE } else { DARK },
        [0, 45, 48],
        [7, 3, 5],
    );
    let (lid, _) = m.eye_joints(HEAD, 61, 7);
    m.pair(lid, WHITE, [10, 61, 46], [7, 10, 4]);
    m.eyes(HEAD, [0, 61, 49], 10, 7);
    feelers(m, DARK, LIGHT, [7, 72, 28], 19);
    if queen {
        m.taper(HEAD, LIGHT, [0, 72, 36], [0, 95, 41], 10, 0);
        m.ball(HEAD, WHITE, [0, 79, 44], [3, 4, 2]);
    }
    for (s, arm, tip) in WINGS {
        m.brow(
            [s * 10, if worker { 71 } else { 69 }, 44],
            if queen { LIGHT } else { DARK },
            [8, 3, 5],
            if worker { s * 5 } else { s * 22 },
        );
        if worker {
            m.tilt(HEAD, LIGHT, [s * 15, 53, 43], [5, 3, 4], [0, s * 21, 0]);
            for i in 0..3 {
                m.leaf(
                    BODY,
                    LIGHT,
                    [s * 12, 62, 19],
                    [s * (28 - 3 * i), 55 - 7 * i, 25],
                    7,
                    7,
                );
            }
        } else {
            m.taper(jaw, LIGHT, [s * 10, 47, 45], [s * 5, 42, 54], 4, 1);
        }
        // The worker has two small rounded wings. The outer pair grows
        // a narrow seam of wax as the abdomen gains its riveted plates.
        m.hinge(arm, [s * 12, 48, 2]);
        m.hinge(tip, [s * span * 2 / 3, 63, -14]);
        let seam = |t: f32, u: f32| {
            if !worker && (u.abs() < 0.12 && t < 0.72 || (t - 0.55 - 0.23 * u).abs() < 0.033) {
                LIGHT
            } else {
                WHITE
            }
        };
        let rise = if worker {
            87
        } else if queen {
            94
        } else {
            90
        };
        blade(
            m,
            arm,
            [[s * 8, 48, 2], [s * (span - 13), rise, -17]],
            [if worker { 13 } else { 16 }, 5],
            [-s * 4, 5, 1],
            Planform::Paddle,
            seam,
        );
        blade(
            m,
            tip,
            [
                [s * 10, 46, 2],
                [
                    s * span,
                    if queen { 66 } else { 61 },
                    if worker { -23 } else { -31 },
                ],
            ],
            [11, 5],
            [s * 5, 7, 1],
            Planform::Paddle,
            seam,
        );
        m.tilt(
            BODY,
            LIGHT,
            [s * (width - 1), 42, -16],
            [5, 12, 12],
            [9, 0, s * 23],
        );
        if worker {
            m.leaf(HEAD, LIGHT, [s * 4, 70, 44], [s * 15, 75, 27], 4, 4);
            m.ball(BODY, WHITE, [s * 16, 57, 5], [10, 10, 13]);
            m.ball(
                LEFT_FOOT + usize::from(s > 0),
                LIGHT,
                [22 * s, 20, 21],
                [6, 7, 6],
            );
        } else {
            m.leaf(
                HEAD,
                if queen { LIGHT } else { WHITE },
                [0, 63, 50],
                [s * 19, 75, 35],
                5,
                5,
            );
            m.tilt(
                HEAD,
                LIGHT,
                [s * 19, 62, 30],
                [5, 12, 11],
                [0, s * 16, s * 8],
            );
            m.ball(HEAD, WHITE, [s * 22, 65, 34], [3; 3]);
            m.tilt(BODY, DARK, [s * 12, 44, -44], [9, 11, 7], [0, s * 16, 0]);
            m.ball(BODY, WHITE, [s * 12, 46, -50], [3; 3]);
            let hand = [s * 31, 29, 41];
            m.taper(BODY, DARK, [s * 13, 45, 15], hand, 7, 6);
            m.ball(BODY, DARK, hand, [11, 10, 12]);
            m.tilt(BODY, LIGHT, [s * 30, 32, 46], [12, 6, 8], [23, 0, s * 12]);
            m.ball(BODY, WHITE, [s * 29, 35, 51], [3; 3]);
            for i in [-1, 1] {
                m.taper(
                    BODY,
                    LIGHT,
                    [s * 31 + i * 7, 31, 43],
                    [s * 31 + i * 5, 21, 60],
                    5,
                    1,
                );
            }
            for i in -1..=1 {
                m.ball(
                    BODY,
                    WHITE,
                    [s * (width + 3 - 2 * i * i), 38 + i * 6, -14 + i * 10],
                    [4; 3],
                );
            }
        }
        if queen {
            m.taper(HEAD, LIGHT, [s * 11, 75, 32], [s * 17, 90, 37], 6, 1);
            m.tilt(BODY, DARK, [s * 22, 44, -28], [15, 20, 18], [0, 0, -s * 30]);
            m.tilt(
                BODY,
                LIGHT,
                [s * 23, 45, -40],
                [11, 14, 7],
                [0, -s * 17, -s * 30],
            );
            m.ball(BODY, WHITE, [s * 23, 48, -46], [4, 4, 3]);
        }
    }
    legs_from(m, DARK, 22, width + 7, [7, 36, 12]);
}

pub(super) fn mayfly(m: &mut Model, name: &str) {
    let adult = name == "hatchrush";
    let y = if adult { 30 } else { 28 };
    m.ball(BODY, LIGHT, [0, y, -2], [14, 13, 24]);
    m.ball(HEAD, LIGHT, [0, y + 4, 20], [16, 14, 15]);
    m.tilt(BODY, DARK, [0, y + 7, -2], [16, 12, 19], [12, 0, 0]);
    m.tilt(BODY, LIGHT, [0, y + 12, -4], [12, 9, 16], [12, 0, 0]);
    m.pair(HEAD, DARK, [11, y + 5, 28], [8, 10, 8]);
    m.eyes(HEAD, [0, y + 5, 35], 11, 7);
    let jaw = m.jaw([0, y, 28]);
    m.tilt(jaw, DARK, [0, y - 1, 35], [7, 3, 4], [10, 0, 0]);
    m.tilt(jaw, LIGHT, [0, y - 3, 34], [6, 3, 5], [10, 0, 0]);
    m.tilt(HEAD, LIGHT, [0, y + 5, 34], [5, 8, 4], [10, 0, 0]);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 7, y + 7, 26]);
        m.taper(ear, DARK, [s * 7, y + 7, 26], [s * 21, y + 24, 36], 3, 2);
        m.taper(ear, DARK, [s * 20, y + 23, 35], [s * 32, y + 25, 43], 2, 0);
        m.leaf(HEAD, LIGHT, [s * 4, y + 11, 32], [s * 22, y + 11, 19], 5, 4);
    }
    abdomen(m, [[0, y, -4], [0, y - 5, -56]], [10, 10, 2], |t, _, _| {
        let plates = (4. * PI * t).sin().abs();
        let r = (1.26 - 0.72 * t) * (0.92 + 0.12 * plates);
        (r, if plates < 0.45 { DARK } else { LIGHT })
    });
    for (s, arm, tip) in WINGS {
        let end = if adult {
            [s * 44, 110, -25]
        } else {
            [s * 30, 53, -29]
        };
        let [x, h, z] = end;
        // Dark cross veins split the upright fly into translucent cells.
        let mesh = |t: f32, u: f32| {
            let branch = (5. * t - u.abs() * 0.7).fract().abs();
            if u.abs() > 0.85 || u.abs() < 0.12 || branch < 0.13 {
                DARK
            } else if t > 0.67 {
                WHITE
            } else {
                LIGHT
            }
        };
        blade(
            m,
            arm,
            [[s * 3, y - 3, 4], end],
            [if adult { 21 } else { 10 }, 5],
            [-s * 6, 3, 0],
            Planform::Sail,
            mesh,
        );
        blade(
            m,
            tip,
            [
                [s * 4, y, 2],
                [x + if adult { 19 } else { 9 } * s, h - 24, z - 9],
            ],
            [12, 5],
            [0, 5, 3],
            Planform::Sail,
            mesh,
        );
        m.leaf(jaw, DARK, [s * 4, y, 33], [s * 14, y - 4, 41], 3, 3);
        if adult {
            for i in 0..4 {
                let edge = [x - s * 4 * i, h - 8 * i - 6, z + 3 * i];
                blade(
                    m,
                    tip,
                    [
                        [edge[0] - s * 12, edge[1] - 12, edge[2] + 1],
                        [edge[0] + s * 12, edge[1] + 4, edge[2]],
                    ],
                    [4, 3],
                    [0, 2, 1],
                    Planform::Sickle,
                    |t, _| if t > 0.74 { DARK } else { LIGHT },
                );
            }
        }
        let fork = [s * 21, y - 2, -78];
        m.taper(BODY, DARK, [0, y - 5, -48], fork, 3, 2);
        m.ball(BODY, DARK, fork, [3; 3]);
        let thread = [s * 34, y + 29, -106];
        m.taper(BODY, DARK, fork, thread, 3, 2);
        m.taper(
            BODY,
            DARK,
            [s * 33, y + 27, -104],
            [s * 40, y + 47, -108],
            3,
            0,
        );
        m.leaf(
            BODY,
            LIGHT,
            [s * 17, y - 3, -72],
            [s * 28, y + 9, -92],
            3,
            3,
        );
    }
    legs_from(m, DARK, 22, 25, [5, y, 10]);
}

pub(super) fn mosquito(m: &mut Model, name: &str) {
    let vampire = name == "skeeterex";
    let giant = name == "mosquitan";
    let width = if giant {
        29
    } else if vampire {
        21
    } else {
        13
    };
    let span = if giant || vampire { 76 } else { 54 };
    abdomen(
        m,
        [[0, 47, 9], [0, 22, -63]],
        [width, width, 1],
        |t, x, up| {
            let pleat = if giant {
                (PI * (4. * t + 0.23 * up)).sin().abs()
            } else {
                (PI * (2.45 * t - 0.15)).sin().abs()
            };
            let highlight = (0.62..0.78).contains(&t) && (x + 0.50).abs() < 0.19 && up > 0.;
            let color = if highlight {
                WHITE
            } else if pleat < 0.42 && (t < 0.76 || giant && t < 0.88) {
                DARK
            } else {
                LIGHT
            };
            let swell = if giant {
                0.86 + 0.32 * t
            } else {
                0.81 + 0.36 * t
            };
            let r = if giant {
                swell + 0.09 * (1. - pleat)
            } else {
                swell
            };
            (r, color)
        },
    );
    m.ball(BODY, DARK, [0, 49, 5], [18, 22, 22]);
    if giant {
        // The hunched pump keeps a strip of its acid-green bladder visible
        // between each pair of overlapping purple bellows.
        m.tilt(BODY, DARK, [0, 58, -3], [23, 22, 25], [22, 0, 0]);
        m.tilt(BODY, LIGHT, [0, 74, -6], [10, 7, 17], [24, 0, 0]);
    }
    let face = if vampire || giant { DARK } else { LIGHT };
    m.ball(HEAD, face, [0, 63, 23], [17, 17, 16]);
    let (lid, _) = m.eye_joints(HEAD, 63, 6);
    m.pair(lid, WHITE, [10, 63, 34], [7, 9, 5]);
    m.eyes(HEAD, [0, 63, 38], 10, 6);
    let end = [0, 32, if giant { 98 } else { 75 }];
    let jaw = m.jaw([0, 57, 32]);
    m.ball(jaw, face, [0, 55, 36], [7, 6, 6]);
    m.taper(jaw, DARK, [0, 57, 31], end, 5, 0);
    m.taper(jaw, INK, [0, 55, 34], end, 3, 0);
    m.taper(jaw, LIGHT, [0, 59, 34], [0, 49, 55], 3, 1);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 5, 71, 21]);
        m.taper(ear, DARK, [s * 5, 71, 21], [s * 17, 94, 30], 3, 1);
        for i in 0..3 {
            m.leaf(
                ear,
                if giant { LIGHT } else { DARK },
                [s * (8 + 3 * i), 77 + 5 * i, 23 + 2 * i],
                [s * (15 + 3 * i), 80 + 5 * i, 18 + i * 2],
                2,
                2,
            );
        }
        m.taper(jaw, face, [s * 4, 55, 34], [s * 7, 47, 48], 3, 0);
        m.leaf(BODY, DARK, [s * 6, 59, 9], [s * 24, 41, 12], 7, 6);
        if vampire || giant {
            m.brow([s * 9, 69, 36], face, [10, 3, 4], s * 29);
            m.taper(HEAD, WHITE, [s * 7, 53, 35], [s * 6, 45, 41], 3, 0);
            m.leaf(ear, LIGHT, [s * 5, 73, 22], [s * 18, 94, 32], 3, 2);
        }
        if giant {
            m.tilt(HEAD, LIGHT, [s * 15, 57, 28], [5, 3, 7], [12, s * 24, 0]);
            m.leaf(BODY, DARK, [s * 11, 70, 2], [s * 24, 83, -22], 8, 6);
            m.leaf(BODY, LIGHT, [s * 12, 64, 9], [s * 24, 34, 12], 6, 7);
        }
        if vampire {
            m.leaf(HEAD, DARK, [0, 48, 11], [s * 39, 81, 4], 11, 7);
            m.leaf(HEAD, LIGHT, [0, 49, 14], [s * 34, 77, 11], 7, 5);
        }
    }
    for (s, arm, tip) in WINGS {
        let outer = [
            s * span,
            if vampire {
                25
            } else if giant {
                79
            } else {
                94
            },
            -34,
        ];
        let elbow = [s * 36, 66, -5];
        if vampire {
            m.taper(arm, DARK, [s * 9, 50, 4], elbow, 9, 7);
            blade(
                m,
                tip,
                [[s * 15, 55, 2], outer],
                [21, 8],
                [s * 8, 19, 0],
                Planform::Sickle,
                |t, u| {
                    if u.abs() > 0.75 || t > 0.75 {
                        DARK
                    } else {
                        LIGHT
                    }
                },
            );
            m.taper(arm, DARK, elbow, [s * 56, 48, -14], 7, 5);
            for i in 0..2 {
                let root = [s * (13 + 16 * i), 53, 3];
                let edge = [s * (41 + 20 * i), if i == 0 { 12 } else { 18 }, -10];
                blade(
                    m,
                    tip,
                    [root, edge],
                    [13, 5],
                    [s * 5, 3, 0],
                    Planform::Sickle,
                    |t, u| {
                        if u.abs() > 0.79 || t > 0.86 || u.abs() < 0.11 {
                            DARK
                        } else {
                            LIGHT
                        }
                    },
                );
            }
        } else {
            let vein = |t: f32, u: f32| {
                if u.abs() > 0.92 || u.abs() < 0.12 && t < 0.55 {
                    DARK
                } else if (t - u.abs() * 0.21 - 0.38).abs() < 0.04 {
                    LIGHT
                } else {
                    WHITE
                }
            };
            blade(
                m,
                arm,
                [[s * 4, 43, 0], outer],
                [if giant { 21 } else { 11 }, 5],
                [0, 6, 1],
                Planform::Paddle,
                vein,
            );
            blade(
                m,
                tip,
                [[s * 7, 44, -4], [s * span, 57, -43]],
                [if giant { 13 } else { 8 }, 5],
                [0, 2, 1],
                Planform::Paddle,
                vein,
            );
        }
    }
    legs(m, DARK, 37, if giant { 39 } else { 29 });
}

pub(super) fn wriggler(m: &mut Model, name: &str) {
    if name == "wrigglet" {
        for (i, (y, z)) in [(23, 13), (19, -2), (25, -18), (38, -31), (54, -33)]
            .into_iter()
            .enumerate()
        {
            let r = 21 - i as i32 * 2;
            let angle = [0, 16, 42, 79, 105][i];
            m.tilt(BODY, LIGHT, [0, y, z], [r, r - 1, r + 3], [angle, 0, 0]);
            let (dy, dz) = [(0, 6), (-2, 6), (-4, 5), (-6, 2), (-6, -1)][i];
            m.tilt(BODY, DARK, [0, y + dy, z + dz], [r, r, 3], [angle, 0, 0]);
            if i > 1 {
                m.tilt(
                    BODY,
                    WHITE,
                    [-r / 2, y + 6, z - 3 * r / 4],
                    [4, 3, 3],
                    [0, -21, 0],
                );
                m.pair(BODY, DARK, [r - 1, y + 3, z], [4, 4, 3]);
            }
        }
        m.taper(BODY, DARK, [0, 54, -33], [0, 72, -29], 6, 4);
        m.taper(BODY, LIGHT, [0, 70, -30], [0, 81, -24], 4, 8);
        m.tilt(BODY, DARK, [0, 81, -24], [8, 3, 8], [23, 0, 0]);
        m.tilt(BODY, INK, [0, 83, -23], [5, 2, 5], [23, 0, 0]);
        m.ball(HEAD, DARK, [0, 33, 27], [20, 19, 20]);
        let jaw = m.jaw([0, 23, 34]);
        m.ball(jaw, INK, [0, 24, 42], [7, 5, 4]);
        m.tilt(jaw, LIGHT, [0, 20, 39], [9, 4, 6], [23, 0, 0]);
        let (lid, _) = m.eye_joints(HEAD, 33, 6);
        m.pair(lid, WHITE, [11, 33, 42], [6, 9, 4]);
        m.eyes(HEAD, [0, 33, 45], 11, 6);
        for (s, ear) in EARS {
            m.hinge(ear, [s * 8, 44, 29]);
            m.taper(jaw, DARK, [s * 8, 22, 37], [s * 11, 15, 49], 4, 1);
            m.leaf(HEAD, LIGHT, [s * 4, 22, 44], [s * 15, 19, 35], 3, 4);
            m.taper(ear, DARK, [s * 8, 44, 29], [s * 17, 55, 39], 3, 1);
            m.brow([s * 10, 41, 40], LIGHT, [7, 2, 3], s * 6);
        }
    } else {
        m.tilt(BODY, DARK, [0, 47, -4], [26, 38, 28], [13, 0, 0]);
        // The curled larval tail remains visible under the wing cases.
        abdomen(m, [[0, 16, 9], [0, 30, -34]], [19, 14, 3], |t, _, _| {
            let pleat = (PI * 3. * t).sin().abs();
            (
                1.1 - 0.35 * t + 0.1 * pleat,
                if pleat < 0.36 { DARK } else { LIGHT },
            )
        });
        m.ball(HEAD, DARK, [0, 62, 15], [22, 22, 19]);
        let (lid, _) = m.eye_joints(HEAD, 62, 6);
        m.pair(lid, WHITE, [11, 62, 29], [7, 9, 4]);
        m.eyes(HEAD, [0, 62, 33], 11, 6);
        m.tilt(HEAD, LIGHT, [0, 52, 30], [12, 4, 4], [10, 0, 0]);
        m.tilt(HEAD, DARK, [0, 55, 31], [8, 2, 3], [10, 0, 0]);
        for i in 0..3 {
            m.ball(BODY, LIGHT, [0, 24 + 10 * i, 15], [15 + i * 2, 10, 13]);
            m.tilt(
                BODY,
                LIGHT,
                [0, 21 + 9 * i, -19],
                [15 + i * 2, 7, 10],
                [-15, 0, 0],
            );
        }
        for (s, ear) in EARS {
            m.hinge(ear, [s * 8, 73, 2]);
            m.leaf(HEAD, DARK, [s * 6, 70, 25], [s * 23, 64, 14], 6, 5);
            m.leaf(HEAD, LIGHT, [s * 5, 52, 28], [s * 23, 57, 12], 4, 4);
            m.taper(ear, LIGHT, [s * 8, 73, 2], [s * 17, 99, 7], 4, 8);
            m.tilt(ear, LIGHT, [s * 17, 99, 7], [9, 5, 9], [24, 0, -s * 16]);
            m.tilt(ear, DARK, [s * 18, 102, 9], [6, 3, 6], [24, 0, -s * 16]);
        }
        for (s, arm, _) in WINGS {
            m.leaf(arm, DARK, [s * 7, 79, 11], [s * 24, 6, 14], 13, 12);
            blade(
                m,
                arm,
                [[s * 6, 81, -5], [s * 12, 12, -14]],
                [16, 10],
                [s * 15, 3, -13],
                Planform::Sickle,
                |t, u| {
                    if u.abs() > 0.87 {
                        INK
                    } else if t < 0.31 && u.abs() < 0.39 {
                        LIGHT
                    } else {
                        DARK
                    }
                },
            );
            m.leaf(BODY, WHITE, [s * 7, 77, -19], [s * 15, 59, -25], 3, 4);
        }
        m.pair(LEFT_FOOT, DARK, [10, 11, 5], [10, 10, 14]);
    }
}

pub(super) fn skipper(m: &mut Model, name: &str) {
    if name == "dakotaskip" {
        m.ball(BODY, DARK, [0, 43, -3], [15, 23, 21]);
        m.ball(BODY, LIGHT, [0, 54, 7], [19, 13, 20]);
        m.ball(HEAD, LIGHT, [0, 68, 12], [19; 3]);
        m.pair(HEAD, DARK, [12, 68, 21], [9, 12, 7]);
        m.eyes(HEAD, [0, 68, 26], 11, 9);
        let jaw = m.jaw([0, 60, 22]);
        // The nectar tube curls back beneath the face.
        m.taper(jaw, DARK, [0, 61, 25], [0, 53, 33], 3, 2);
        m.taper(jaw, DARK, [0, 54, 32], [0, 56, 39], 2, 2);
        m.taper(jaw, DARK, [0, 56, 39], [0, 60, 37], 2, 1);
        feelers(m, DARK, LIGHT, [6, 77, 11], 23);
        for (s, arm, tip) in WINGS {
            m.leaf(HEAD, WHITE, [s * 4, 60, 22], [s * 22, 63, 8], 6, 5);
            m.brow([s * 9, 77, 23], LIGHT, [8, 3, 4], -s * 11);
            m.taper(arm, DARK, [s * 7, 51, -1], [s * 41, 59, -9], 9, 11);
            m.leaf(BODY, WHITE, [s * 3, 61, 21], [s * 19, 42, 15], 7, 6);
            m.leaf(BODY, LIGHT, [s * 5, 60, -8], [s * 11, 33, -22], 9, 6);
            for (x, y, bow) in [(80, 105, 7), (64, 9, -3)] {
                // Each wing carries a white courier arrow, with a dark
                // submarginal line that continues around the leading edge.
                let plan = if y > 50 {
                    Planform::Sail
                } else {
                    Planform::Paddle
                };
                blade(
                    m,
                    tip,
                    [[s * 6, 48, 0], [s * x, y, -23]],
                    [if y > 50 { 24 } else { 20 }, 7],
                    [s * 4, bow, 2],
                    plan,
                    |t, u| {
                        let chevron = t + 0.27 * u.abs();
                        if u.abs() > 0.9 || !(0.19..=0.92).contains(&t) {
                            DARK
                        } else if (0.68..0.84).contains(&chevron) {
                            WHITE
                        } else if chevron > 0.86 || t < 0.38 && u.abs() < 0.2 {
                            DARK
                        } else {
                            LIGHT
                        }
                    },
                );
            }
        }
        legs_from(m, DARK, 26, 21, [4, 43, 5]);
    } else if name == "silksod" {
        m.ball(BODY, DARK, [0, 43, -2], [32, 39, 28]);
        m.ball(HEAD, DARK, [0, 54, 11], [24, 19, 18]);
        let (lid, _) = m.eye_joints(HEAD, 54, 6);
        m.pair(lid, WHITE, [10, 54, 26], [7, 8, 5]);
        m.eyes(HEAD, [0, 54, 31], 10, 6);
        for s in [-1, 1] {
            m.brow([s * 10, 61, 26], LIGHT, [9, 3, 5], -s * 14);
            m.leaf(HEAD, WHITE, [s * 6, 61, 26], [s * 16, 73, 22], 3, 3);
            m.leaf(HEAD, LIGHT, [s * 17, 54, 22], [s * 27, 66, 9], 6, 5);
        }
        for i in 0..3 {
            m.tilt(BODY, LIGHT, [0, 15 + i * 13, 8], [32, 11, 23], [0, 0, 13]);
        }
        // Interleave the folded sod over the hood and around the back.
        for s in [-1, 1] {
            blade(
                m,
                HEAD,
                [[-s * 25, 50, 11], [5, 92, -3]],
                [17, 15],
                [s * 3, 4, 5],
                Planform::Sickle,
                |_, u| {
                    if u.abs() > 0.72 { DARK } else { LIGHT }
                },
            );
            m.leaf(HEAD, LIGHT, [-s * 24, 54, 15], [s * 13, 81, 10], 10, 10);
        }
        blade(
            m,
            HEAD,
            [[-14, 60, 0], [12, 102, -12]],
            [19, 14],
            [-4, 4, 3],
            Planform::Sickle,
            |_, u| if u.abs() > 0.81 { DARK } else { LIGHT },
        );
        m.leaf(HEAD, WHITE, [-19, 69, 15], [8, 96, -6], 3, 4);
        for i in 0..3 {
            let h = 19 + i * 18;
            m.tilt(BODY, LIGHT, [0, h + 4, -15], [32, 11, 15], [0, 0, -19]);
            for z in [-1, 1] {
                m.taper(BODY, WHITE, [8, h, z * 29], [19, h + 6, z * 23], 2, 2);
                m.taper(BODY, WHITE, [8, h + 6, z * 29], [19, h, z * 23], 2, 2);
            }
        }
        for (s, foot) in FEET {
            let toe = [s * 16, 9, 0];
            m.taper(foot, DARK, [s * 8, 43, 0], toe, 7, 6);
            m.ball(foot, DARK, toe, [9, 9, 11]);
        }
    } else {
        abdomen(m, [[0, 25, 26], [0, 33, -41]], [20, 19, 1], |t, x, up| {
            let groove = (PI * (3.2 * t + 0.12 * up)).sin().abs();
            let spot = x.abs() > 0.89 && groove > 0.9;
            (
                0.92 + 0.11 * groove,
                if groove < 0.31 || spot { DARK } else { LIGHT },
            )
        });
        m.leaf(BODY, DARK, [0, 23, -27], [0, 55, -41], 10, 8);
        m.leaf(BODY, LIGHT, [0, 32, -32], [0, 51, -37], 5, 4);
        m.ball(HEAD, LIGHT, [0, 40, 22], [22; 3]);
        m.eyes(HEAD, [0, 41, 41], 11, 7);
        m.ball(HEAD, WHITE, [0, 30, 39], [15, 8, 7]);
        let jaw = m.jaw([0, 28, 35]);
        m.ball(jaw, INK, [0, 27, 43], [10, 6, 5]);
        m.ball(jaw, LIGHT, [0, 24, 46], [6, 3, 3]);
        m.ball(jaw, DARK, [0, 21, 41], [9, 4, 6]);
        m.leaf(HEAD, DARK, [0, 54, 22], [0, 76, 8], 6, 4);
        for (s, ear) in EARS {
            m.hinge(ear, [s * 4, 54, 16]);
            m.brow([s * 10, 49, 39], LIGHT, [8, 3, 4], -s * 9);
            blade(
                m,
                ear,
                [[s * 4, 54, 16], [s * 17, 76, 4]],
                [7, 4],
                [s * 3, 0, 0],
                Planform::Sickle,
                |_, u| if u.abs() < 0.22 { LIGHT } else { DARK },
            );
            m.taper(jaw, DARK, [s * 12, 28, 40], [s * 4, 22, 52], 6, 1);
            m.leaf(HEAD, LIGHT, [s * 2, 56, 34], [s * 16, 60, 20], 6, 5);
        }
        m.pair(LEFT_FOOT, DARK, [14, 9, 13], [7, 9, 9]);
        m.pair(LEFT_HIND, DARK, [14, 11, -19], [8, 11, 9]);
        // The prolegs extend into the belly past the narrow grooves.
        // Their upper rings follow the abdomen during recoil while the
        // rounded pads stay planted.
        for (s, fore, rear) in [(-1, LEFT_FOOT, LEFT_HIND), (1, RIGHT_FOOT, RIGHT_HIND)] {
            m.taper(fore, DARK, [s * 6, 28, 7], [s * 14, 10, 13], 6, 5);
            m.taper(rear, DARK, [s * 7, 30, -15], [s * 14, 12, -19], 7, 6);
        }
    }
}

pub(super) fn hopper(m: &mut Model, name: &str) {
    let fan = name == "windhopper";
    m.tilt(BODY, DARK, [0, 36, -6], [17, 15, 36], [8, 0, 0]);
    m.ball(HEAD, LIGHT, [0, 49, 25], [18, 21, 19]);
    m.pair(HEAD, DARK, [12, 50, 36], [9, 13, 7]);
    m.eyes(HEAD, [0, 50, 42], 12, 9);
    let jaw = m.jaw([0, 40, 34]);
    m.ball(jaw, DARK, [0, 38, 40], [8, 4, 5]);
    m.ball(jaw, LIGHT, [0, 35, 40], [7, 4, 5]);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 6, 57, 24]);
        m.leaf(jaw, DARK, [s * 11, 38, 34], [s * 6, 30, 46], 5, 4);
        m.brow(
            [s * 11, 61, 38],
            LIGHT,
            [8, 3, 5],
            s * if fan { 18 } else { 4 },
        );
        // Bury the antenna bases in the crown so the head can dip on
        // landing while the feelers are still trailing behind it.
        m.ball(HEAD, LIGHT, [s * 7, 64, 24], [6, 7, 7]);
        m.taper(ear, DARK, [s * 6, 51, 24], [s * 12, 84, 18], 4, 2);
        m.taper(ear, DARK, [s * 11, 81, 19], [s * 8, 97, 2], 3, 0);
        m.leaf(HEAD, LIGHT, [s * 9, 59, 41], [s * 18, 64, 27], 4, 5);
    }
    abdomen(m, [[0, 43, 18], [0, 42, -60]], [16, 13, 1], |t, x, _| {
        let band = (PI * 5. * t).sin().abs();
        (
            1.22 - 0.63 * t,
            if x.abs() > 0.7 || band < 0.28 {
                DARK
            } else {
                LIGHT
            },
        )
    });
    for (s, arm, tip) in WINGS {
        let pivot = [s * 16, 41, 0];
        m.ball(arm, LIGHT, pivot, [11; 3]);
        m.ball(arm, DARK, [s * 22, 41, 6], [6; 3]);
        m.ball(arm, LIGHT, [s * 24, 42, 10], [3; 3]);
        if fan {
            for i in 0..4 {
                let end = [s * (29 + 12 * i), 96 - i * i * 4, -17 - i * 6];
                blade(
                    m,
                    tip,
                    [pivot, end],
                    [12, 6],
                    [s * 5, 2, 0],
                    Planform::Fan,
                    |t, u| {
                        if u.abs() > 0.87 || t > 0.88 || u.abs() < 0.13 && t < 0.55 {
                            DARK
                        } else if i == 2 && t > 0.70 {
                            WHITE
                        } else {
                            LIGHT
                        }
                    },
                );
            }
        } else {
            blade(
                m,
                arm,
                [[s * 6, 42, 10], [s * 20, 31, -58]],
                [11, 7],
                [s * 4, 7, 0],
                Planform::Sickle,
                |t, u| {
                    if u.abs() > 0.84 || u.abs() < 0.18 && t < 0.68 {
                        DARK
                    } else {
                        LIGHT
                    }
                },
            );
        }
    }
    for (s, fore, rear) in [(-1, LEFT_FOOT, LEFT_HIND), (1, RIGHT_FOOT, RIGHT_HIND)] {
        m.taper(fore, DARK, [s * 6, 37, 9], [s * 22, 4, 23], 5, 4);
        let knee = [s * 31, 51, -28];
        m.taper(rear, LIGHT, [s * 11, 28, -7], knee, 10, 6);
        m.taper(rear, DARK, [s * 17, 32, -18], [s * 33, 55, -31], 4, 3);
        m.taper(rear, LIGHT, [s * 33, 45, -29], [s * 36, 21, -38], 6, 4);
        m.taper(rear, DARK, knee, [s * 37, 4, -39], 5, 4);
        m.ball(rear, LIGHT, knee, [7; 3]);
        m.ball(rear, DARK, [s * 35, 51, -30], [5; 3]);
        m.ball(rear, LIGHT, [s * 38, 52, -30], [3; 3]);
        // The tibial spurs fold with the planted rear leg on takeoff.
        for i in 0..3 {
            m.taper(
                rear,
                DARK,
                [s * 34, 35 - 8 * i, -32 - 3 * i],
                [s * 40, 41 - 8 * i, -42 - 3 * i],
                3,
                0,
            );
        }
        m.ball(fore, DARK, [s * 22, 4, 24], [6, 4, 8]);
        m.ball(rear, DARK, [s * 37, 4, -39], [6, 4, 9]);
    }
}

pub(super) fn caddis(m: &mut Model, name: &str) {
    if name == "tesslarv" {
        m.tilt(BODY, DARK, [0, 37, -7], [22, 22, 31], [-28, 0, 0]);
        for i in -1..=1 {
            for j in -1..=1 {
                let color = if i == j { DARK } else { LIGHT };
                let p = [16 * i, 54 - 8 * i32::abs(i) - 11 * j, -11 + 15 * j];
                // The case rises toward the rear. Overlapping river stones
                // sit at different angles rather than forming a regular grid.
                let turn = [-32, 18 * i, 22 * i - 10 * j];
                let size = 14 - i32::abs(j);
                m.tilt(BODY, INK, p, [size + 1, 10, 14], turn);
                m.tilt(
                    BODY,
                    color,
                    [p[0] + 2 * i, p[1] + 2, p[2] + j * 2],
                    [size, 10, 14],
                    turn,
                );
                if i != 0 {
                    m.tilt(
                        BODY,
                        if i == j { LIGHT } else { DARK },
                        [i * 22, p[1] - 15, p[2]],
                        [9, 10, 11],
                        [-17, 0, i * 23],
                    );
                }
            }
        }
        m.tilt(BODY, LIGHT, [0, 38, -35], [15, 14, 9], [-18, 4, 12]);
        m.tilt(BODY, DARK, [0, 54, -38], [12, 8, 6], [-21, 0, 0]);
        let jaw = m.jaw([0, 23, 25]);
        m.ball(jaw, LIGHT, [0, 19, 32], [10, 5, 6]);
        m.ball(jaw, DARK, [0, 20, 37], [6, 3, 3]);
        for (s, ear) in EARS {
            m.hinge(ear, [s * 7, 36, 22]);
            m.taper(ear, DARK, [s * 7, 36, 22], [s * 17, 55, 33], 3, 1);
            m.taper(jaw, DARK, [s * 7, 22, 31], [s * 15, 16, 44], 4, 1);
            m.leaf(HEAD, LIGHT, [s * 3, 39, 31], [s * 18, 40, 13], 5, 5);
        }
        m.ball(HEAD, DARK, [0, 28, 19], [17; 3]);
        let (lid, _) = m.eye_joints(HEAD, 30, 6);
        m.pair(lid, WHITE, [9, 30, 32], [6, 8, 5]);
        m.eyes(HEAD, [0, 30, 37], 9, 6);
        legs(m, DARK, 22, 26);
    } else {
        m.ball(BODY, LIGHT, [0, 43, 0], [14, 25, 20]);
        m.ball(HEAD, LIGHT, [0, 56, 18], [15; 3]);
        let (lid, _) = m.eye_joints(HEAD, 57, 7);
        m.pair(lid, WHITE, [8, 57, 28], [7, 9, 4]);
        m.eyes(HEAD, [0, 57, 32], 8, 7);
        m.tilt(HEAD, DARK, [0, 48, 29], [6, 3, 5], [11, 0, 0]);
        m.tilt(HEAD, WHITE, [0, 46, 29], [5, 2, 4], [11, 0, 0]);
        feelers(m, DARK, WHITE, [4, 66, 15], 15);
        for (s, arm, tip) in WINGS {
            m.brow([s * 8, 65, 27], LIGHT, [7, 3, 4], s * 12);
            m.leaf(HEAD, WHITE, [s * 5, 50, 28], [s * 20, 48, 16], 6, 4);
            // Dark seams divide the tiled canopy on both faces. Stagger
            // the diagonal joints between the short and long panels.
            m.ball(arm, DARK, [s * 16, 50, 1], [10, 13, 11]);
            m.leaf(BODY, DARK, [s * 8, 53, -4], [s * 7, 23, -18], 8, 7);
            for (x, y, color) in [
                (36, 105, LIGHT),
                (75, 86, DARK),
                (95, 38, LIGHT),
                (61, 19, DARK),
            ] {
                let a = [s * x, y, -20];
                let inset = if color == LIGHT { DARK } else { LIGHT };
                blade(
                    m,
                    tip,
                    [[s * 7, 45, 2], a],
                    [22, 8],
                    [s * 4, 4, 2],
                    Planform::Sail,
                    |t, u| {
                        let tile = t + 0.20 * u * s as f32;
                        if u.abs() > 0.89 || t > 0.94 || (tile - 0.49).abs() < 0.036 {
                            INK
                        } else if (tile - 0.77).abs() < 0.05 || u.abs() < 0.10 && t < 0.37 {
                            WHITE
                        } else if !(0.49..=0.77).contains(&tile) {
                            inset
                        } else {
                            color
                        }
                    },
                );
            }
        }
        legs_from(m, DARK, 22, 26, [4, 43, 5]);
    }
}

pub(super) fn ant(m: &mut Model, name: &str) {
    let guard = name == "barricant";
    let r = if guard { 31 } else { 20 };
    m.ball(BODY, DARK, [0, 32, 1], [18, 17, 26]);
    // A single droplet narrows at the waist. Its far end curls up as
    // it fills, and the white reflections follow the actual surface.
    abdomen(
        m,
        [[0, 31, -7], [0, 49 + r, -44 - r]],
        [r, r, if guard { -6 } else { -2 }],
        |t, x, up| {
            let shine = (0.43..0.61).contains(&t) && (x + 0.41).abs() < 0.2 && up > 0.;
            // The upturned tip presents the underside of the drop from
            // behind. Give the rear flank its own reflected highlight.
            let reflection = (0.66..0.83).contains(&t) && (x - 0.79).abs() < 0.12 && up < 0.;
            let glint = (0.81..0.9).contains(&t) && (x - 0.38).abs() < 0.11 && up < 0.;
            let pigment = if shine || reflection || glint {
                WHITE
            } else if t < 0.18 || up < -0.81 && t < 0.53 {
                DARK
            } else {
                LIGHT
            };
            let falloff = 1.24 - 0.33 * t - 0.77 * t.powi(5);
            (falloff, pigment)
        },
    );
    m.ball(HEAD, DARK, [0, 41, 28], [19, 18, 20]);
    let (lid, _) = m.eye_joints(HEAD, 42, 6);
    m.pair(lid, WHITE, [11, 42, 43], [7, 8, 5]);
    m.eyes(HEAD, [0, 42, 48], 11, 6);
    let jaw = m.jaw([0, 32, 36]);
    m.ball(jaw, INK, [0, 31, 42], [9, 5, 7]);
    m.ball(jaw, DARK, [0, 28, 42], [9, 4, 8]);
    // Keep the stalks rooted inside the skull through the full attack lean.
    feelers(m, DARK, LIGHT, [6, 47, 25], 24);
    for s in [-1, 1] {
        let tooth = if guard { 74 } else { 58 };
        m.tilt(HEAD, LIGHT, [s * 15, 33, 38], [4, 3, 5], [0, s * 25, 0]);
        m.taper(jaw, LIGHT, [s * 10, 32, 38], [s * 15, 26, tooth - 8], 6, 8);
        m.taper(
            jaw,
            LIGHT,
            [s * 15, 26, tooth - 8],
            [s * 4, 33, tooth],
            7,
            1,
        );
        m.brow(
            [s * 11, 50, 42],
            if guard { LIGHT } else { DARK },
            [10, 3, 5],
            s * if guard { 21 } else { -6 },
        );
        if guard {
            m.tilt(jaw, DARK, [s * 15, 30, 58], [5, 3, 11], [4, s * 9, 0]);
            m.taper(jaw, LIGHT, [s * 12, 27, 56], [s * 5, 30, 62], 4, 1);
            m.leaf(HEAD, DARK, [s * 14, 41, 32], [s * 25, 55, 21], 7, 6);
        }
    }
    // The guard braces its hooked forelegs out to either side of the gate.
    // Its middle pair plants forward beneath the mandibles.
    for (s, fore, middle, rear) in [
        (-1, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND),
        (1, RIGHT_FOOT, LEFT_FOOT, RIGHT_HIND),
    ] {
        for (z, joint) in [(-1, rear), (0, middle), (1, fore)] {
            let span = if guard { 44 + 6 * z } else { 29 };
            let knee = [s * (span - 9), 28 + 4 * z, z * 22];
            let toe = [s * span, 4, z * 31 + 3];
            let radius = if guard { 6 } else { 4 };
            m.taper(joint, DARK, [s * 8, 30, z * 12], knee, radius + 1, radius);
            m.ball(joint, DARK, knee, [radius + 1; 3]);
            m.taper(joint, DARK, knee, toe, radius, 3);
            m.tilt(joint, DARK, toe, [6, 4, 8], [0, -s * 29, 0]);
        }
    }
}

pub(super) fn dragonfly(m: &mut Model, name: &str) {
    let adult = name == "rimefoil";
    m.ball(BODY, DARK, [0, 33, 0], [14, 14, 21]);
    m.ball(HEAD, DARK, [0, 35, 20], [20, 13, 15]);
    m.tilt(HEAD, LIGHT, [0, 35, 31], [10, 10, 7], [-15, 0, 0]);
    m.ball(HEAD, WHITE, [0, 38, 37], [4, 5, 2]);
    m.pair(HEAD, LIGHT, [15, 36, 27], [10, 13, 10]);
    m.eyes(HEAD, [0, 37, 35], 15, 9);
    let jaw = m.jaw([0, 29, 29]);
    m.ball(jaw, INK, [0, 29, 34], [9, 4, 6]);
    m.ball(jaw, LIGHT, [0, 26, 34], [8, 4, 6]);
    for (s, crest) in EARS {
        m.hinge(crest, [s * 3, 40, 18]);
        m.brow(
            [s * 14, 46, 32],
            LIGHT,
            [9, 3, 5],
            s * if adult { 22 } else { -7 },
        );
        m.leaf(HEAD, DARK, [s * 14, 44, 26], [s * 24, 52, 5], 6, 5);
        m.taper(jaw, WHITE, [s * 8, 28, 34], [s * 6, 25, 42], 3, 1);
        m.leaf(crest, LIGHT, [s * 3, 40, 18], [s * 10, 58, 1], 6, 5);
        m.leaf(crest, WHITE, [s * 3, 42, 21], [s * 10, 58, 4], 4, 4);
    }
    abdomen(
        m,
        [[0, 33, 2], [0, if adult { 76 } else { 48 }, -79]],
        [11, 10, if adult { -7 } else { 1 }],
        |t, _, up| {
            let segment = (PI * (5. * t + 0.08 * up)).sin().abs();
            let shell = if segment < 0.45 || up < -0.61 {
                DARK
            } else {
                LIGHT
            };
            (1.34 - 0.86 * t + 0.08 * segment, shell)
        },
    );
    let tail = if adult { 69 } else { 45 };
    for s in [-1, 1] {
        blade(
            m,
            BODY,
            [[0, tail - 4, -59], [s * 13, tail + 13, -94]],
            [7, 4],
            [s * 3, 0, 0],
            Planform::Sickle,
            |_, u| {
                if u.abs() > 0.79 { DARK } else { LIGHT }
            },
        );
    }
    for (s, arm, tip) in WINGS {
        let span = if adult { 92 } else { 33 };
        let h = if adult { 83 } else { 48 };
        for i in 0..2 {
            let a = [s * 7, 36, 9 - 15 * i];
            let end = [s * (span - 9 * i), h - i * 25, -18 - 30 * i];
            m.ball(arm, LIGHT, a, [7; 3]);
            let joint = if adult { tip } else { arm };
            let width = if adult { 16 } else { 10 };
            blade(
                m,
                joint,
                [a, end],
                [width, 5],
                [s * 3, 11 - i * 4, 0],
                if adult {
                    Planform::Sail
                } else {
                    Planform::Paddle
                },
                |t, u| {
                    if u.abs() > 0.91 || t < 0.18 || (t - 0.83).abs() < 0.06 && u.abs() > 0.57 {
                        DARK
                    } else if !adult
                        || u.abs() < 0.16
                        || u.abs() > 0.74
                        || (t - 0.52 - 0.18 * u.abs()).abs() < 0.036
                    {
                        LIGHT
                    } else {
                        WHITE
                    }
                },
            );
        }
    }
    if adult {
        legs_from(m, DARK, 26, 31, [4, 34, 5]);
    } else {
        legs(m, DARK, 26, 31);
    }
    m.pair(LEFT_FOOT, LIGHT, [31, 4, 30], [5, 4, 15]);
    m.pair(LEFT_HIND, LIGHT, [31, 4, -27], [5, 4, 15]);
    for (s, front, middle, rear) in [
        (-1, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND),
        (1, RIGHT_FOOT, LEFT_FOOT, RIGHT_HIND),
    ] {
        for (joint, z) in [(front, 28), (middle, 0), (rear, -28)] {
            m.taper(joint, LIGHT, [s * 30, 8, z], [s * 35, 2, z + 14], 5, 1);
            m.tilt(joint, LIGHT, [s * 31, 3, z], [5, 3, 14], [0, s * 11, 0]);
            m.tilt(
                joint,
                if adult { WHITE } else { DARK },
                [s * 31, 2, z + 1],
                [3, 2, 17],
                [0, s * 11, 0],
            );
        }
    }
}
