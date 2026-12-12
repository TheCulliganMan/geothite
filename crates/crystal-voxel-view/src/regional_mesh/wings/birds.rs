//! Lake birds, prairie chickens and North Shore fliers.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, EARS, FEET, HEAD, INK, LEFT_FOOT, LIGHT, Model, Planform, RIGHT_CREST,
    WHITE, WINGS, blade, vane,
};

fn toes(m: &mut Model, color: usize, spacing: i32, depth: i32) {
    for (s, foot) in FEET {
        let x = s * spacing;
        m.taper(foot, color, [x, 31, depth - 5], [x, 6, depth], 6, 4);
        m.tilt(foot, color, [x, 6, depth + 2], [7, 5, 8], [0, s * 12, 0]);
        // The toe pads bear the weight. Short curved nails clear the
        // ground even where the middle digit extends past the others.
        for i in -1_i32..=1 {
            let reach = depth + 16 - 4 * i.abs();
            let pad = [x + 8 * i, 4, reach];
            m.taper(foot, color, [x, 6, depth], pad, 4, 3);
            m.tilt(foot, color, pad, [3, 4, 5], [-8, 24 * i, 0]);
            let nail = if color == LIGHT { DARK } else { INK };
            m.taper(
                foot,
                nail,
                [pad[0], 5, reach + 2],
                [pad[0] + 2 * i, 1, reach + 8],
                3,
                0,
            );
        }
        m.taper(foot, color, [x, 6, depth], [x, 3, depth - 10], 4, 2);
        m.taper(
            foot,
            INK,
            [x, 4, depth - 7],
            [x - 3 * s, 1, depth - 14],
            2,
            0,
        );
    }
}

// Sweep a ridged upper bill and a separately hinged lower mandible.
// The lower edge follows the curve up to the hook, leaving the tip free.
fn bill(m: &mut Model, color: usize, [y, z]: [i32; 2], [length, width, height, hook]: [i32; 4]) {
    let jaw = m.jaw([0, y - 1, z + 2]);
    let ink = m.pigment(INK);
    let shell = m.pigment(color);
    let ridge = shell.lerp(m.pigment(WHITE), 0.12);
    let reach = if hook >= 6 { 0.78 } else { 0.94 };
    for (joint, stop) in [(HEAD, 1.), (jaw, reach)] {
        m.surface(joint, "bill", [20, 14], |row, angle| {
            let t = row as f32 / 14.;
            let along = stop * t;
            let (down, x) = angle.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.62) * (1.26 - 0.73 * t);
            let depth = if joint == HEAD {
                if down < 0. {
                    1. + 0.19 * (1. - x.abs())
                } else {
                    0.16
                }
            } else if down > 0. {
                0.60
            } else {
                0.17
            };
            let edge = if joint == HEAD { down } else { -down };
            let pigment = if edge > 0.24 {
                ink
            } else if joint == HEAD && x.abs() < 0.22 {
                ridge
            } else {
                shell
            };
            let point = Vec3::new(
                width as f32 * r * x,
                y as f32
                    - hook as f32 * along.powi(4)
                    - down * height as f32 * depth * r
                    - if joint == HEAD { 0. } else { 1.8 },
                z as f32 + length as f32 * along,
            );
            (point, pigment)
        });
    }
    let nares = [width / 2, y + 4 * height / 5, z + 2 * length / 5];
    m.pair(HEAD, INK, nares, [1, 1, 2]);
}

pub(super) fn loon(m: &mut Model, name: &str) {
    let chick = name == "loobit";
    let echo = name == "reverloon";
    let y = if chick { 61 } else { 83 };
    let radius = if chick { 17 } else { 13 };
    let z = if chick { 18 } else { 25 };
    m.tilt(BODY, DARK, [0, 33, -6], [25, 21, 35], [12, 0, 0]);
    m.ball(BODY, LIGHT, [0, 30, 10], [23, 20, 26]);
    m.taper(BODY, DARK, [0, 37, 12], [0, y - 3, z], 16, 10);
    m.taper(BODY, WHITE, [0, 36, 22], [0, y - 5, z + 4], 12, 7);
    m.ball(HEAD, DARK, [0, y, z], [radius, radius - 2, radius + 2]);
    let reach = if chick { 28 } else { 39 };
    bill(m, DARK, [y - 2, z + 9], [reach, 6, 4, 0]);
    let (lid, _) = m.eye_joints(HEAD, y + 2, 5);
    m.pair(lid, WHITE, [radius - 6, y + 2, z + 10], [6, 6, 5]);
    m.eyes(HEAD, [0, y + 2, z + 14], radius - 6, 5);
    if chick {
        m.ball(BODY, LIGHT, [0, 38, 28], [24, 20, 20]);
        m.ball(BODY, WHITE, [-7, 47, 44], [7, 4, 3]);
        m.ball(BODY, WHITE, [-14, 42, 43], [2; 3]);
    } else {
        m.tilt(BODY, WHITE, [0, 68, 21], [13, 5, 12], [14, 0, 0]);
        m.tilt(BODY, DARK, [0, 72, 22], [13, 4, 12], [14, 0, 0]);
        // The throat is one inflated sac. The echo rings follow its
        // curvature into the white neck instead of projecting flat discs.
        let [blue, dark, white] = [LIGHT, DARK, WHITE].map(|index| m.pigment(index));
        m.surface(BODY, "resonator", [32, 26], |row, angle| {
            let t = row as f32 / 26.;
            let (vertical, horizontal) = angle.sin_cos();
            let radius = (PI * t).sin().max(0.).sqrt();
            let ring = ((t - 0.51) * 5. + 0.09 * vertical).max(0.);
            let crest = (PI * ring).cos().powi(4);
            let width = if echo { 22. } else { 19. };
            let point = Vec3::new(
                horizontal * radius * width,
                46. - vertical * radius * 21. + 5. * t,
                17. + 31. * t + 1.8 * radius * crest,
            );
            let ground = dark.lerp(blue, ((t - 0.46) * 3.).clamp(0., 1.));
            let color = if t < 0.51 {
                dark
            } else {
                ground.lerp(white, crest)
            };
            (point, color)
        });
    }
    for (s, arm, tip) in WINGS {
        m.brow(
            [s * (radius - 6), y + 7, z + 11],
            DARK,
            [6, 2, 4],
            s * if chick { 3 } else { 16 },
        );
        m.leaf(
            HEAD,
            LIGHT,
            [s * 6, y - 4, z + 11],
            [s * radius, y, z - 4],
            3,
            4,
        );
        m.tilt(arm, DARK, [19 * s, 38, -6], [11, 14, 26], [17, 0, 0]);
        if !echo {
            for i in 0..3 {
                blade(
                    m,
                    arm,
                    [
                        [s * 21, 39 + i * 4, 6],
                        [s * (33 - 3 * i), 23 + 6 * i, -39 - 3 * i],
                    ],
                    [8, 6],
                    [s * 6, 1, 0],
                    Planform::Paddle,
                    |t, u| {
                        if (0.46..0.65).contains(&t) && u.abs() < 0.55 {
                            WHITE
                        } else {
                            DARK
                        }
                    },
                );
            }
        }
        // Stagger the loon's white checks over the folded back, where
        // the throat rings are hidden from the player.
        for (x, y, z) in [
            (22, 51, -6),
            (26, 48, -16),
            (21, 48, -23),
            (26, 43, -24),
            (18, 43, -30),
            (15, 51, -16),
        ] {
            m.tilt(arm, WHITE, [s * x, y, z], [4, 3, 3], [14, 0, -s * 26]);
        }
        if !chick {
            m.leaf(arm, LIGHT, [s * 12, 43, -5], [s * 26, 26, -38], 6, 5);
            m.tilt(BODY, WHITE, [s * 10, 66, 16], [2, 6, 4], [18, 0, s * 18]);
            for i in -1..=1 {
                m.tilt(
                    BODY,
                    WHITE,
                    [s * 8 + i * 3, 63, 13 + s * i * 2],
                    [1, 5, 3],
                    [9, 0, s * 13],
                );
            }
        }
        for i in 0..3 {
            let end = if echo {
                [s * (49 + 7 * i), 86 - 19 * i, -24]
            } else {
                [s * (20 + 6 * i), 24 - i * 4, -39]
            };
            m.leaf(arm, DARK, [13 * s, 40, 8], end, 10, 9);
            m.ball(arm, WHITE, [28 * s, 41 - i * 2, 3 - i * 6], [3, 2, 3]);
            if echo {
                let [x, y, z] = end;
                blade(
                    m,
                    arm,
                    [[s * 12, 42, 0], [x + s * 10, y + 9, z]],
                    [15, 7],
                    [s * 16, 14, -9],
                    Planform::Sail,
                    |t, u| {
                        if t > 0.82 {
                            WHITE
                        } else if u.abs() > 0.8 || t > 0.68 {
                            LIGHT
                        } else {
                            DARK
                        }
                    },
                );
                m.leaf(
                    arm,
                    LIGHT,
                    [s * 16, 42, -9],
                    [x - s * 6, y - 3, z - 4],
                    5,
                    6,
                );
                m.leaf(
                    tip,
                    LIGHT,
                    [x / 2, (40 + y) / 2, -9],
                    [x + s * 11, y + 6, z - 3],
                    9,
                    6,
                );
                m.leaf(tip, WHITE, [x, y - 5, z], [x + s * 14, y + 11, z + 3], 5, 4);
            }
        }
        blade(
            m,
            BODY,
            [[s * 2, 34, -14], [s * 14, if chick { 27 } else { 34 }, -55]],
            [12, 7],
            [s * 5, 6, 0],
            Planform::Paddle,
            |t, u| {
                if t > 0.76 && u.abs() < 0.63 {
                    LIGHT
                } else {
                    DARK
                }
            },
        );
        if !chick {
            let root = [s * 7, 30, -33];
            let curl = [s * 14, 67, -68];
            // The rising outer plume curls back toward its own echo.
            for i in 0..=i32::from(echo) {
                vane(
                    m,
                    BODY,
                    root,
                    [curl[0], curl[1] - 10 * i, curl[2] + 6 * i],
                    [7, 5],
                    [s * (18 - 9 * i), 2, 0],
                    |t, u| {
                        if t > 0.85 {
                            WHITE
                        } else if u.abs() < 0.53 {
                            LIGHT
                        } else {
                            DARK
                        }
                    },
                );
            }
            m.taper(BODY, LIGHT, [s * 20, 63, -65], [s * 12, 66, -68], 4, 4);
            m.taper(BODY, LIGHT, [s * 13, 66, -68], [s * 7, 58, -68], 4, 1);
        }
    }
    for (s, foot) in FEET {
        m.taper(foot, DARK, [s * 10, 24, -1], [s * 11, 5, 4], 7, 5);
        m.tilt(foot, DARK, [s * 12, 4, 13], [10, 4, 11], [0, s * 13, 0]);
        for i in -1..=1 {
            m.taper(
                foot,
                DARK,
                [s * 11, 7, 5],
                [s * 14 + i * 8, 3, 26 - 3 * i * i],
                4,
                2,
            );
        }
    }
}

pub(super) fn duck(m: &mut Model, name: &str) {
    let baby = name == "tapduck";
    let runner = name == "dartduck";
    let plumage = if baby { LIGHT } else { DARK };
    let chest = if runner { WHITE } else { LIGHT };
    let stride = if baby {
        7
    } else if runner {
        17
    } else {
        23
    };
    m.tilt(BODY, plumage, [0, 37, 0], [19, 23, 23], [25, 0, 0]);
    m.ball(BODY, chest, [0, 36, 12], [16, 19, 15]);
    m.taper(BODY, plumage, [0, 42, 4], [0, 65, 17], 13, 10);
    m.ball(HEAD, LIGHT, [0, 68, 18], [21, 19, 20]);
    let (lid, _) = m.eye_joints(HEAD, 71, 6);
    m.pair(lid, WHITE, [10, 71, 33], [6, 7, 4]);
    m.eyes(HEAD, [0, 71, 37], 10, 6);
    m.tilt(HEAD, DARK, [0, 62, 40], [13, 5, 13], [5, 0, 0]);
    let jaw = m.jaw([0, 60, 32]);
    m.ball(jaw, INK, [0, 59, 42], [12, 2, 11]);
    m.ball(jaw, DARK, [0, 57, 39], [12, 3, 13]);
    m.ball(jaw, LIGHT, [0, 60, 46], [8, 1, 6]);
    m.pair(HEAD, INK, [5, 66, 43], [1, 1, 2]);
    if baby {
        m.tilt(HEAD, WHITE, [-10, 82, 26], [5, 3, 5], [26, -11, 19]);
        m.tilt(HEAD, WHITE, [-12, 79, 6], [5, 3, 5], [-28, 13, 21]);
        m.leaf(BODY, WHITE, [-9, 42, 23], [-11, 30, 20], 4, 4);
    } else {
        for s in [-1, 1] {
            // A pale cheek stripe runs behind the eye and up the nape.
            m.leaf(HEAD, WHITE, [s * 8, 68, 35], [s * 21, 72, 17], 4, 4);
            m.leaf(HEAD, WHITE, [s * 20, 71, 20], [s * 8, 76, -1], 5, 4);
            m.leaf(HEAD, DARK, [s * 7, 73, 35], [s * 23, 81, 18], 4, 4);
        }
        m.tilt(BODY, WHITE, [0, 53, 8], [14, 5, 14], [-18, 0, 0]);
        m.tilt(BODY, plumage, [0, 57, 10], [14, 4, 14], [-18, 0, 0]);
    }
    let digits = if baby {
        1
    } else if runner {
        2
    } else {
        4
    };
    for i in 0..digits {
        let d = 2 * i + 1 - digits;
        let h = 99 - 2 * i32::abs(d);
        let owner = if d <= 0 { CREST } else { RIGHT_CREST };
        // The crest stays joined at the forehead. Its tips open into
        // the one, two and four fingers of the tag signal.
        let tip = [d * 6, h + 7, if baby { 6 } else { -8 }];
        blade(
            m,
            owner,
            [[d * 2, 77, 18], tip],
            [6, 6],
            [-d, 3, 4],
            Planform::Paddle,
            |t, u| {
                if (0.56..0.82).contains(&t) && u.abs() < 0.31 {
                    WHITE
                } else {
                    LIGHT
                }
            },
        );
    }
    for (s, arm, tip) in WINGS {
        m.brow(
            [s * 11, if baby { 80 } else { 78 }, 32],
            if baby { LIGHT } else { DARK },
            [8, 2, 4],
            s * if baby { 1 } else { 18 },
        );
        m.leaf(HEAD, LIGHT, [s * 9, 64, 31], [s * 23, 61, 14], 7, 6);
        m.tilt(HEAD, LIGHT, [s * 13, 66, 30], [9, 6, 6], [0, s * 25, 0]);
        let wrist = if baby {
            [28 * s, 44, 13]
        } else {
            [31 * s, 45 + s * 5, -s * 18]
        };
        m.taper(arm, plumage, [10 * s, 42, 0], wrist, 10, 6);
        m.leaf(
            arm,
            chest,
            [s * 8, 44, 0],
            [wrist[0], wrist[1] - 11, wrist[2] - 3],
            8,
            8,
        );
        m.ball(arm, LIGHT, wrist, [10, 10, 9]);
        for i in 0..3 {
            let x = wrist[0] - (5 + i * 3) * s;
            let z = wrist[2] * (4 - i) / 5;
            m.leaf(
                arm,
                plumage,
                [s * 11, 47, 0],
                [x, wrist[1] - 11 - 3 * i, z - 9],
                7,
                6,
            );
        }
        m.taper(
            arm,
            LIGHT,
            wrist,
            [wrist[0] - s * 4, wrist[1] + 12, wrist[2] + 7],
            6,
            3,
        );
        if !baby {
            m.leaf(
                arm,
                WHITE,
                [s * 11, 47, 0],
                [wrist[0], wrist[1] + 4, wrist[2]],
                5,
                8,
            );
        }
        for i in -1..=1 {
            let edge = [
                wrist[0] + s * (16 - 3 * i * i),
                wrist[1] + 10 * i,
                wrist[2] - s * 5,
            ];
            m.taper(
                tip,
                LIGHT,
                [wrist[0], wrist[1] + i * 4, wrist[2]],
                edge,
                6,
                4,
            );
            m.ball(tip, LIGHT, edge, [4; 3]);
        }
        let plume = [
            s * if baby { 14 } else { 24 },
            if baby { 55 } else { 59 },
            -35 - stride / 2,
        ];
        blade(
            m,
            BODY,
            [[0, 30, -10], plume],
            [11, 7],
            [s * 4, -6, -4],
            Planform::Fan,
            |t, u| {
                if t > 0.80 && !baby {
                    WHITE
                } else if u.abs() < 0.5 {
                    LIGHT
                } else {
                    plumage
                }
            },
        );
    }
    m.leaf(BODY, chest, [0, 35, -16], [0, 62, -34], 7, 6);
    for (s, foot) in FEET {
        let kick = -s * stride;
        let lift = if s > 0 { stride / 2 } else { 0 };
        let ankle = [s * (11 + stride / 4), 7 + lift, kick];
        m.taper(foot, DARK, [s * 9, 30, 0], ankle, 8, 4);
        m.tilt(
            foot,
            DARK,
            [ankle[0], 5 + lift, kick + 8],
            [11, 5, 15],
            [0, 11 * s, 0],
        );
        for i in -1..=1 {
            m.ball(
                foot,
                DARK,
                [ankle[0] + 7 * i, 4 + lift, kick + 18 - 3 * i * i],
                [5, 4, 7],
            );
        }
    }
}

pub(super) fn grouse(m: &mut Model, name: &str) {
    let chick = name == "pipboom";
    let adult = name == "prairondo";
    let fan = if chick {
        2
    } else if adult {
        5
    } else {
        3
    };
    let height = if adult {
        111
    } else if chick {
        66
    } else {
        89
    };
    let pouch = if chick {
        11
    } else if adult {
        22
    } else {
        17
    };
    for i in -fan..=fan {
        let edge = i32::abs(i);
        let y = height - edge * edge * 2;
        let x = i * if adult { 14 } else { 12 };
        // Rounded, barred rectrices overlap near the rump, then spread
        // out into a fan. The pale quills converge on the tail base.
        blade(
            m,
            BODY,
            [[i * 2, 21, -12], [x, y, -49 + 3 * edge]],
            [15, 7],
            [2 * i, 4, -7],
            Planform::Fan,
            |t, u| {
                if u.abs() > 0.92 || (0.71..0.80).contains(&(t + u.abs() * 0.053)) {
                    INK
                } else if t > 0.56 || u.abs() < 0.18 {
                    LIGHT
                } else {
                    DARK
                }
            },
        );
    }
    m.ball(BODY, DARK, [0, 37, 0], [26, 24, 25]);
    m.ball(BODY, LIGHT, [0, 33, 7], [23, 20, 24]);
    m.ball(
        HEAD,
        if chick { LIGHT } else { DARK },
        [0, 66, 14],
        [21, 19, 20],
    );
    m.pair(HEAD, LIGHT, [10, 68, 26], [11, 10, 8]);
    let (lid, _) = m.eye_joints(HEAD, 68, 6);
    m.pair(lid, WHITE, [10, 68, 31], [6, 7, 4]);
    m.eyes(HEAD, [0, 68, 35], 10, 6);
    bill(m, DARK, [61, 29], [19, 9, 6, 4]);
    for (s, ear) in EARS {
        let h = if chick { 87 } else { 99 };
        m.hinge(ear, [s * 8, 74, 7]);
        m.brow(
            [s * 10, 74, 32],
            if chick { LIGHT } else { DARK },
            [8, 3, 4],
            if chick { s * 4 } else { s * 22 },
        );
        m.leaf(HEAD, LIGHT, [s * 8, 62, 29], [s * 24, 63, 9], 5, 5);
        m.leaf(HEAD, DARK, [s * 3, 77, 26], [s * 9, 83, 3], 4, 4);
        vane(
            m,
            ear,
            [8 * s, 69, 7],
            [27 * s, h, -15],
            [6, 5],
            [-s * 5, 4, 0],
            |_, u| if u.abs() < 0.22 { LIGHT } else { DARK },
        );
        if !chick {
            m.leaf(HEAD, DARK, [s * 2, 70, 34], [s * 25, 82, 19], 5, 4);
        }
    }
    for (s, arm, _) in WINGS {
        m.tilt(BODY, LIGHT, [s * 13, 25, 1], [10, 14, 13], [-9, 0, s * 8]);
        m.tilt(arm, DARK, [s * 22, 38, -6], [12, 16, 20], [17, 0, 0]);
        m.leaf(arm, WHITE, [s * 24, 48, -16], [s * 32, 18, -28], 7, 5);
        for i in 0..3 {
            m.leaf(
                arm,
                LIGHT,
                [s * 20, 51, 8],
                [s * (27 + 6 * i), 23 - i * 4, -15],
                7,
                5,
            );
        }
        m.ball(
            BODY,
            if chick { DARK } else { LIGHT },
            [(pouch + 3) * s, 43, 24],
            [pouch; 3],
        );
        m.ball(
            BODY,
            WHITE,
            [(pouch + 3) * s - 4, 43 + pouch / 2, 24 + pouch * 4 / 5],
            [4, 3, 3],
        );
        if !chick {
            m.ball(
                BODY,
                DARK,
                [(pouch + 3) * s, 43, 21],
                [pouch + 2, pouch + 2, pouch - 4],
            );
            m.leaf(BODY, WHITE, [s * 2, 22, 25], [s * 25, 25, 12], 6, 5);
        }
        if adult {
            m.leaf(BODY, DARK, [s * 12, 43, 24], [s * 25, 17, 22], 9, 6);
        }
    }
    toes(m, DARK, 12, 1);
}

pub(super) fn hawk(m: &mut Model, name: &str) {
    let adult = name == "silohawk";
    m.tilt(BODY, DARK, [0, 41, 0], [24, 28, 23], [17, 0, 0]);
    m.ball(BODY, LIGHT, [0, 40, 13], [18, 24, 15]);
    m.ball(HEAD, DARK, [0, 69, 14], [23, 19, 20]);
    let (lid, _) = m.eye_joints(HEAD, 69, 6);
    m.pair(lid, WHITE, [12, 69, 28], [7, 7, 5]);
    m.eyes(HEAD, [0, 69, 33], 12, 6);
    bill(m, LIGHT, [61, 27], [if adult { 25 } else { 21 }, 9, 8, 11]);
    if adult {
        // The mature grain guardian wears a mane of swept-back husks.
        for i in -2_i32..=2 {
            m.leaf(
                HEAD,
                DARK,
                [4 * i, 76, 16],
                [12 * i, 103 - 9 * i.abs(), -24],
                9,
                6,
            );
            m.leaf(BODY, DARK, [6 * i, 52, 20], [8 * i, 20, 24], 4, 3);
        }
    }
    for (s, ear) in EARS {
        m.hinge(ear, [s * 10, 76, 22]);
        m.brow(
            [s * 11, 75, 30],
            LIGHT,
            [10, 3, 5],
            s * if adult { 26 } else { 13 },
        );
        m.leaf(HEAD, LIGHT, [s * 7, 63, 28], [s * 27, 58, 13], 5, 5);
        m.leaf(HEAD, DARK, [s * 11, 64, 28], [s * 27, 54, 11], 6, 5);
        m.leaf(ear, LIGHT, [s * 3, 73, 32], [s * 30, 94, -5], 6, 5);
        m.leaf(HEAD, LIGHT, [s * 2, 70, 33], [s * 26, 79, 21], 4, 3);
        m.leaf(HEAD, LIGHT, [s * 19, 72, 19], [s * 9, 79, -7], 5, 4);
        m.leaf(HEAD, DARK, [s * 16, 63, 25], [s * 29, 57, -4], 9, 7);
        m.leaf(BODY, LIGHT, [s * 12, 46, -17], [s * 26, 28, -25], 6, 6);
    }
    for (s, arm, tip) in WINGS {
        let span = if adult { 98 } else { 38 };
        // Slotted coverts sit over the quills, leaving the tips free.
        for i in 0..3 {
            let out = if adult { 36 + 10 * i } else { 27 + 5 * i };
            let lift = if adult { 12 } else { 0 };
            vane(
                m,
                arm,
                [s * (16 + 4 * i), 60 + i, 7],
                [s * out, 33 + lift + i * 3, 14 - 3 * i],
                [7, 6],
                [s * 3, 3, 3],
                |t, _| {
                    if t > 0.72 { LIGHT } else { DARK }
                },
            );
        }
        m.tilt(BODY, DARK, [s * 12, 21, 2], [10, 13, 10], [0, 0, s * 13]);
        m.leaf(BODY, LIGHT, [s * 9, 43, 25], [s * 16, 17, 14], 6, 5);
        m.tilt(arm, DARK, [s * 23, 47, 0], [14, 18, 21], [0, 0, s * 26]);
        blade(
            m,
            BODY,
            [[s * 5, 41, -4], [s * 21, if adult { 9 } else { 15 }, -46]],
            [13, 8],
            [s * 2, 2, -3],
            Planform::Fan,
            |t, u| {
                if (0.6..0.75).contains(&t) || u.abs() < 0.22 {
                    LIGHT
                } else {
                    DARK
                }
            },
        );
        if adult {
            // The arched leading edge overlaps the fan of long flight feathers.
            m.tilt(arm, DARK, [s * 42, 55, 2], [30, 13, 13], [0, 0, -s * 10]);
            for i in 0..3 {
                m.leaf(
                    arm,
                    LIGHT,
                    [s * (22 + i * 9), 63, -2],
                    [s * (46 + i * 9), 42, -11],
                    5,
                    5,
                );
            }
        } else {
            m.leaf(arm, LIGHT, [s * 14, 60, -7], [s * 36, 38, -21], 7, 7);
        }
        for i in 0..4 {
            let to = [
                s * (span - i * (span / 8)),
                if adult { 58 - i * 14 } else { 13 + i * 6 },
                -8 * i,
            ];
            let root = [13 * s, 64 - i * 4, 5];
            blade(
                m,
                arm,
                [root, to],
                [14, 8],
                [s * 8, if adult { 13 } else { 7 }, -7],
                Planform::Sickle,
                |t, u| {
                    if (t + 0.13 * u.abs() > 0.72 && t < 0.83) || u.abs() < 0.08 && t > 0.35 {
                        LIGHT
                    } else {
                        DARK
                    }
                },
            );
            m.leaf(
                tip,
                LIGHT,
                [
                    (root[0] + to[0]) / 2,
                    (root[1] + to[1]) / 2 + if adult { 7 } else { 3 },
                    6 - i * 4,
                ],
                [to[0], to[1] - 2, to[2]],
                8,
                5,
            );
        }
    }
    // A compass vane rises from the rump.
    let pivot = [32, 76, -52];
    m.taper(BODY, LIGHT, [0, 30, -10], [12, 44, -50], 8, 5);
    m.taper(BODY, LIGHT, [12, 44, -50], pivot, 5, 3);
    m.taper(BODY, LIGHT, [12, 76, -52], [57, 76, -52], 3, 3);
    for dy in [-9, 9] {
        m.taper(BODY, LIGHT, [21, 76, -52], [10, 76 + dy, -52], 4, 2);
        m.taper(BODY, LIGHT, [52, 76 + dy, -52], [69, 76, -52], 3, 2);
    }
    m.taper(BODY, LIGHT, [52, 76, -52], [71, 76, -52], 11, 0);
    m.ball(BODY, LIGHT, [32, 82, -52], [6; 3]);
    toes(m, LIGHT, 13, 4);
}

pub(super) fn canary(m: &mut Model) {
    m.ball(BODY, DARK, [0, 32, 0], [23, 25, 20]);
    m.ball(BODY, LIGHT, [0, 44, -2], [25, 20, 22]);
    m.tilt(BODY, LIGHT, [0, 41, -16], [17, 20, 8], [23, 0, 0]);
    m.ball(HEAD, LIGHT, [0, 62, 8], [24, 22, 22]);
    m.eyes(HEAD, [0, 66, 28], 11, 7);
    bill(m, DARK, [57, 23], [18, 9, 7, 2]);
    m.leaf(CREST, LIGHT, [-6, 74, 1], [-14, 102, -10], 8, 6);
    m.leaf(RIGHT_CREST, LIGHT, [1, 74, 3], [19, 96, -16], 8, 6);
    for (s, arm, tip) in WINGS {
        m.brow([s * 10, 74, 25], DARK, [8, 3, 4], -s * 6);
        m.tilt(
            HEAD,
            WHITE,
            [s * 17, 60, 22],
            [5, 3, 3],
            [0, s * 25, -s * 19],
        );
        m.leaf(HEAD, DARK, [s * 6, 74, 26], [s * 22, 72, 11], 4, 4);
        m.leaf(HEAD, LIGHT, [s * 15, 59, 16], [s * 34, 61, 1], 9, 8);
        m.ball(arm, LIGHT, [s * 24, 47, 4], [17, 17, 16]);
        m.ball(arm, WHITE, [s * 24 - 3, 54, 17], [5, 4, 3]);
        m.ball(arm, WHITE, [s * 24 + 3, 50, 20], [2; 3]);
        m.leaf(arm, DARK, [s * 16, 38, 15], [s * 41, 37, 2], 6, 5);
        m.tilt(arm, WHITE, [s * 29, 53, -9], [7, 4, 4], [0, 0, -s * 33]);
        m.leaf(arm, DARK, [s * 15, 44, -2], [s * 38, 24, -15], 9, 7);
        for i in 0..3 {
            blade(
                m,
                tip,
                [[24 * s, 48, 0], [s * (60 - i * 8), 31 - i * 8, -6 * i]],
                [10, 6],
                [s * 5, 5, -4],
                Planform::Paddle,
                |t, u| {
                    if i == 0 || t > 0.77 || u.abs() > 0.83 {
                        DARK
                    } else {
                        LIGHT
                    }
                },
            );
        }
    }
    // The tail zigzags like the light signal. Taper the outermost
    // fork away from its bend and carry the dark wing edge along it.
    let root = [0, 26, -11];
    let bend = [27, 49, -32];
    let fork = [15, 54, -39];
    m.taper(BODY, LIGHT, root, bend, 8, 5);
    m.taper(BODY, LIGHT, bend, fork, 6, 5);
    blade(
        m,
        BODY,
        [fork, [44, 86, -53]],
        [10, 5],
        [-4, 4, 0],
        Planform::Sickle,
        |_, u| {
            if u.abs() > 0.72 { DARK } else { LIGHT }
        },
    );
    m.ball(BODY, DARK, [0, 32, 16], [17, 17, 7]);
    m.ball(BODY, WHITE, [0, 32, 18], [14, 14, 6]);
    for (x, y) in [(-9, 36), (-5, 41), (0, 43), (5, 41), (9, 36)] {
        m.ball(BODY, DARK, [x, y, 22], [1, 2, 2]);
    }
    m.taper(BODY, DARK, [0, 30, 24], [6, 40, 23], 2, 1);
    m.ball(BODY, DARK, [0, 30, 24], [3; 3]);
    toes(m, LIGHT, 10, 1);
}

pub(super) fn owl(m: &mut Model, name: &str) {
    let chick = name == "owletch";
    let ghost = name == "gloamowl";
    let head = if chick { 32 } else { 27 };
    let y = if ghost { 59 } else { 69 };
    m.ball(BODY, DARK, [0, 37, -2], [26, 28, 23]);
    for i in 0..3 {
        m.ball(BODY, LIGHT, [0, 26 + 9 * i, 6], [20 + i, 9, 16 + i]);
        m.ball(BODY, WHITE, [0, 22 + 9 * i, 9], [17 + i, 6, 14 + i]);
    }
    m.ball(HEAD, LIGHT, [0, y, 12], [head + 3, 26, 23]);
    m.tilt(HEAD, DARK, [0, y - 4, 6], [head + 4, 20, 19], [19, 0, 0]);
    m.pair(HEAD, LIGHT, [head / 2, y, 26], [head / 2 + 3, 19, 10]);
    m.pair(HEAD, WHITE, [head / 2, y - 1, 28], [head / 2 + 1, 16, 9]);
    let (lid, _) = m.eye_joints(HEAD, y, if chick { 11 } else { 8 });
    m.pair(lid, WHITE, [head / 2, y, 31], [12, 14, 7]);
    m.eyes(HEAD, [0, y, 36], head / 2, if chick { 11 } else { 8 });
    bill(m, DARK, [y - 8, 31], [16, 6, 6, 9]);
    for (s, ear) in EARS {
        m.brow(
            [s * 13, y + if chick { 14 } else { 10 }, 35],
            if chick { WHITE } else { DARK },
            [11, 3, 4],
            s * if chick { -9 } else { 25 },
        );
        for i in 0..3 {
            m.leaf(
                HEAD,
                if i == 1 { LIGHT } else { WHITE },
                [s * (head - 9), y + 6 - i * 6, 29],
                [s * (head + 7 - 2 * i), y - 2 - i * 8, 13],
                6,
                5,
            );
        }
        // The white brow narrows to a V. Continue the barred pattern down
        // the nape to the short tail beneath the folded wings.
        m.leaf(HEAD, DARK, [0, y + 13, 32], [s * 25, y + 20, 11], 6, 6);
        m.leaf(HEAD, WHITE, [0, y + 11, 34], [s * 23, y + 23, 14], 4, 6);
        m.leaf(HEAD, DARK, [s * 2, y + 21, 26], [s * 21, y + 19, 2], 3, 4);
        m.leaf(HEAD, WHITE, [s * 3, y + 19, -5], [s * 18, y + 20, 2], 3, 4);
        for i in 0..2 {
            m.leaf(
                HEAD,
                LIGHT,
                [0, y + 10 - i * 11, -13],
                [s * (head - 2), y + 17 - i * 11, -1],
                5,
                5,
            );
            m.leaf(
                BODY,
                LIGHT,
                [0, 38 - i * 11, -23],
                [s * 22, 50 - i * 11, -14],
                5,
                5,
            );
        }
        blade(
            m,
            BODY,
            [[s * 5, 38, -11], [s * 18, 10, -36]],
            [11, 7],
            [s * 4, 1, -3],
            Planform::Fan,
            |t, _| {
                if (0.54..0.72).contains(&t) {
                    LIGHT
                } else {
                    DARK
                }
            },
        );
        if !chick {
            m.hinge(ear, [s * 12, y + 11, 4]);
            m.leaf(HEAD, DARK, [0, y + 1, 40], [29 * s, y + 20, 26], 6, 5);
            vane(
                m,
                ear,
                [s * 10, y + 5, 6],
                [s * 34, y + 28, -6],
                [8, 6],
                [s * 2, 4, 0],
                |t, u| {
                    if u.abs() < 0.45 && t < 0.85 {
                        LIGHT
                    } else {
                        DARK
                    }
                },
            );
        }
    }
    for (s, arm, tip) in WINGS {
        m.tilt(BODY, DARK, [s * 13, 21, 7], [12, 13, 12], [0, 0, s * 13]);
        for i in 0..3 {
            m.leaf(
                BODY,
                if i == 1 { LIGHT } else { DARK },
                [s * 6, 30, 11],
                [s * (9 + 5 * i), 10 + 3 * i, 15],
                5,
                4,
            );
        }
        if ghost {
            m.leaf(arm, DARK, [s * 10, 38, 0], [s * 81, 88, -10], 20, 10);
            m.leaf(arm, LIGHT, [s * 19, 41, -3], [s * 71, 88, -18], 9, 8);
            m.leaf(arm, LIGHT, [s * 27, 54, 8], [s * 77, 86, -7], 6, 6);
            for i in 0..4 {
                // Stagger the open slots between the branches of the wing.
                let root = [s * (44 - i * 5), 63 - i * 6, -6];
                let end = [s * (106 - i * 11), 70 - i * 19, -16 - i * 2];
                blade(
                    m,
                    tip,
                    [root, end],
                    [10, 7],
                    [s * 6, 15 - 2 * i, 0],
                    Planform::Sickle,
                    |t, u| {
                        if t > 0.78 || u.abs() < 0.24 {
                            DARK
                        } else {
                            LIGHT
                        }
                    },
                );
                m.taper(
                    tip,
                    DARK,
                    [end[0] - s * 9, end[1] + 4, end[2] + 2],
                    [end[0] - s * 5, end[1] - 9, end[2]],
                    5,
                    0,
                );
            }
        } else {
            m.tilt(arm, DARK, [s * 27, 39, 1], [15, 25, 16], [22, 0, s * 22]);
            m.leaf(arm, LIGHT, [s * 19, 55, -3], [s * 45, 29, -12], 11, 10);
            m.leaf(arm, DARK, [s * 21, 51, -8], [s * 42, 20, -16], 8, 8);
            for i in 0..3 {
                blade(
                    m,
                    tip,
                    [
                        [s * 25, 53, 11],
                        [
                            s * (if chick { 42 } else { 47 } - i * 6),
                            if chick { 24 - i * 4 } else { 19 - i * 5 },
                            6 - 4 * i,
                        ],
                    ],
                    [9, 7],
                    [s * 7, 3, 4],
                    Planform::Fan,
                    |t, _| {
                        if (0.5..0.65).contains(&t) || t > 0.85 {
                            DARK
                        } else {
                            LIGHT
                        }
                    },
                );
            }
        }
    }
    toes(m, DARK, 12, 7);
}

pub(super) fn swallow(m: &mut Model, name: &str) {
    let flying = name == "bankwing";
    m.tilt(BODY, DARK, [0, 38, -2], [23, 20, 32], [21, 0, 0]);
    m.ball(BODY, LIGHT, [0, 32, 7], [19, 18, 25]);
    m.ball(HEAD, DARK, [0, 59, 20], [22, 18, 19]);
    m.ball(HEAD, LIGHT, [0, 55, 26], [21, 12, 15]);
    m.pair(HEAD, DARK, [11, 61, 34], [10, 8, 6]);
    let (lid, _) = m.eye_joints(HEAD, 60, 6);
    m.pair(lid, WHITE, [11, 60, 36], [7, 7, 5]);
    m.tilt(BODY, DARK, [0, 44, 20], [20, 8, 13], [16, 0, 0]);
    m.eyes(HEAD, [0, 60, 41], 11, 6);
    bill(m, DARK, [53, 33], [if flying { 29 } else { 22 }, 8, 5, 2]);
    for (s, arm, tip) in WINGS {
        m.brow(
            [s * 11, 66, 38],
            DARK,
            [8, 3, 4],
            s * if flying { 22 } else { 5 },
        );
        m.leaf(HEAD, DARK, [s * 4, 70, 32], [s * 21, 76, 0], 6, 6);
        m.leaf(HEAD, LIGHT, [s * 10, 52, 37], [s * 29, 55, 20], 7, 6);
        for i in 0..3 {
            m.leaf(
                arm,
                DARK,
                [s * (17 + 3 * i), 49 + 3 * i, 4],
                [s * (30 + 4 * i), 31 + 3 * i, 8],
                6,
                6,
            );
        }
        m.leaf(HEAD, LIGHT, [7 * s, 63, 37], [21 * s, 67, 16], 3, 4);
        m.leaf(HEAD, LIGHT, [18 * s, 55, 28], [14 * s, 47, 7], 6, 5);
        let tail = if flying {
            [s * 35, 85, -74]
        } else {
            [s * 23, 62, -59]
        };
        blade(
            m,
            BODY,
            [[0, 31, -12], tail],
            [12, 7],
            [s * 7, -10, -5],
            Planform::Sickle,
            |t, u| {
                if u.abs() < 0.47 && t < 0.88 {
                    LIGHT
                } else {
                    DARK
                }
            },
        );
        let elbow = if flying {
            [s * 53, 79, -3]
        } else {
            [s * 27, 42, -8]
        };
        m.taper(arm, DARK, [s * 10, 38, 2], elbow, 13, 10);
        if flying {
            // The tunnel arch at the wing root frames the opening below it.
            m.tilt(arm, DARK, [s * 43, 64, 0], [29, 13, 14], [0, 0, s * 36]);
            m.tilt(arm, DARK, [s * 65, 70, -6], [25, 13, 13], [0, 0, -s * 26]);
            m.leaf(arm, INK, [s * 16, 39, 6], [s * 56, 72, 9], 7, 6);
            m.leaf(arm, INK, [s * 18, 39, -6], [s * 57, 72, -12], 7, 6);
            m.leaf(arm, LIGHT, [s * 48, 66, -12], [s * 85, 59, -16], 7, 8);
            m.leaf(arm, LIGHT, [s * 48, 67, 8], [s * 85, 59, 1], 7, 7);
        } else {
            m.tilt(arm, DARK, elbow, [14, 13, 17], [-12, 0, 0]);
        }
        for i in 0..4 {
            let end = if flying {
                [s * (105 - i * 8), 53 - 9 * i, -23]
            } else {
                [s * (40 - i * 5), 27 - i * 3, -29]
            };
            blade(
                m,
                tip,
                [[elbow[0] - i * 5 * s, elbow[1] - 3 * i, 0], end],
                [13, 7],
                [s * 7, 6, -4],
                Planform::Sickle,
                |t, u| {
                    if u.abs() < 0.48 && t > 0.44 {
                        LIGHT
                    } else {
                        DARK
                    }
                },
            );
            m.leaf(
                tip,
                LIGHT,
                [elbow[0] - i * 6 * s, elbow[1] - 4 * i, 6],
                [end[0], end[1] - 6, -19],
                8,
                5,
            );
            let shoulder = if flying {
                [s * (59 - i * 5), 71 - i * 4, -9]
            } else {
                [s * 22, 45, -16]
            };
            m.leaf(
                tip,
                LIGHT,
                shoulder,
                [end[0], end[1], end[2] - 3],
                if flying { 8 } else { 5 },
                5,
            );
        }
    }
    toes(m, DARK, 12, 7);
    // Bank excavators have longer curved claws than the burrow chicks.
    for (s, foot) in FEET {
        m.ball(foot, DARK, [s * 12, 6, 14], [11, 5, 10]);
        for toe in -1..=1 {
            let x = s * 12 + toe * 8;
            m.taper(
                foot,
                LIGHT,
                [x, 5, 17],
                [x + toe * 2, 1, if flying { 33 } else { 26 }],
                4,
                0,
            );
        }
    }
}

pub(super) fn bunting(m: &mut Model, name: &str) {
    let small = name == "snowpip";
    let spiral = name == "whitewhirl";
    let y = if small { 48 } else { 52 };
    m.ball(BODY, LIGHT, [0, 34, -3], [23, 23, 25]);
    m.ball(BODY, WHITE, [0, 32, 8], [21, 19, 20]);
    m.ball(HEAD, WHITE, [0, y, 10], [21, 19, 18]);
    m.tilt(HEAD, LIGHT, [0, y + 4, 1], [21, 14, 14], [-16, 0, 0]);
    m.tilt(HEAD, DARK, [0, y - 1, 0], [20, 8, 13], [-16, 0, 0]);
    m.tilt(HEAD, DARK, [0, y + 1, -4], [21, 13, 10], [-12, 0, 0]);
    m.tilt(HEAD, WHITE, [0, y + 12, 11], [17, 8, 16], [18, 0, 0]);
    m.eyes(HEAD, [0, y, 25], 11, 7);
    bill(m, DARK, [y - 6, 22], [17, 6, 5, 2]);
    if spiral {
        // The wind lifts the crown into the sweep of the raised wing.
        for i in 0..3 {
            let owner = if i == 0 { CREST } else { RIGHT_CREST };
            vane(
                m,
                owner,
                [i * 8 - 17, 57, 14],
                [16 + i * 14, 100 - 5 * i, -8],
                [9, 7],
                [-12, 15, -2],
                |t, u| {
                    if i == 1 || u.abs() > 0.85 && t < 0.61 {
                        LIGHT
                    } else {
                        WHITE
                    }
                },
            );
        }
    }
    for (s, arm, tip) in WINGS {
        m.brow(
            [s * 10, y + if small { 9 } else { 7 }, 25],
            if small { WHITE } else { DARK },
            [7, 2, 4],
            s * if small { 4 } else { 16 },
        );
        m.leaf(HEAD, WHITE, [s * 8, y - 7, 24], [s * 25, y - 4, 15], 6, 5);
        for i in 0..3 {
            m.leaf(
                BODY,
                if i == 2 { LIGHT } else { WHITE },
                [s * 9, 38, 16],
                [s * (12 + i * 4), 15 + 4 * i, 12],
                6,
                5,
            );
        }
        m.leaf(HEAD, DARK, [s * 5, y, 29], [s * 20, y + 6, 16], 3, 3);
        m.leaf(HEAD, LIGHT, [s * 13, y - 6, 25], [s * 25, y + 1, 9], 5, 4);
        m.leaf(HEAD, WHITE, [s * 5, y + 1, -11], [s * 17, y + 9, -5], 4, 5);
        if small {
            m.ball(arm, LIGHT, [s * 21, 32, -3], [12, 15, 15]);
            for i in 0..3 {
                blade(
                    m,
                    arm,
                    [[s * 19, 34, 7], [s * (39 - 3 * i), 46 - i * 11, -23]],
                    [9, 7],
                    [s * 6, 3, -1],
                    Planform::Paddle,
                    |t, u| {
                        if t > 0.6 || u.abs() < 0.37 {
                            WHITE
                        } else {
                            LIGHT
                        }
                    },
                );
            }
        } else {
            let up = if spiral { s } else { 1 };
            m.taper(
                arm,
                DARK,
                [s * 10, 36, 1],
                [s * 44, 42 + up * 18, -5],
                11,
                9,
            );
            for i in 0..4 {
                let start = [s * (20 + i * 5), 38 + i * up * 4, -2 * i];
                let edge = [
                    s * (43 + 11 * i),
                    44 + up * (if up < 0 { 41 - 9 * i } else { 56 - 12 * i }),
                    -24 + i * 5,
                ];
                let sweep = if spiral { 18 } else { 11 };
                blade(
                    m,
                    tip,
                    [start, edge],
                    [13, 7],
                    [s * sweep, -up * sweep, 4],
                    Planform::Sickle,
                    |t, u| {
                        if u.abs() > 0.87 || t < 0.18 {
                            DARK
                        } else if i % 2 == 0 && t < 0.89 || u.abs() > 0.63 {
                            LIGHT
                        } else {
                            WHITE
                        }
                    },
                );
            }
        }
        let tail = if spiral {
            41
        } else if small {
            15
        } else {
            24
        };
        blade(
            m,
            BODY,
            [[0, 31, -11], [s * tail, 42, if small { -39 } else { -53 }]],
            [11, 8],
            [s * 7, -4, 0],
            Planform::Paddle,
            |t, _| {
                if t > 0.78 {
                    WHITE
                } else if t > 0.57 {
                    DARK
                } else {
                    LIGHT
                }
            },
        );
        if spiral {
            // The two streamers twist in the same direction around the body.
            blade(
                m,
                BODY,
                [[s * 8, 35, -17], [s * 18, 47 - 36 * s, -67]],
                [14, 8],
                [s * 31, -8, -3],
                Planform::Sickle,
                |_, u| {
                    if u.abs() > 0.72 { LIGHT } else { WHITE }
                },
            );
        }
    }
    m.pair(LEFT_FOOT, LIGHT, [9, 17, 0], [8, 10, 9]);
    toes(m, DARK, 9, 2);
}
