//! Hooves, crests and antlers above the prairie and marsh.

use bevy::prelude::Vec3;

use super::super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, RIGHT_CREST, WHITE};
use super::LEGS;

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "sodcalf" => bison(m, 0),
        "rumblehide" => bison(m, 1),
        "thundraze" => bison(m, 2),
        "babehemoth" => ox(m),
        "wadebud" => moose(m, 0),
        "rakehorn" => moose(m, 1),
        "marshrack" => moose(m, 2),
        "velvawn" => deer(m, false),
        "shedstag" => deer(m, true),
        _ => return false,
    }
    true
}

fn hoof(m: &mut Model, joint: usize, color: usize, x: i32, z: i32, r: i32) {
    // Splay each half of the hoof around the central cleft. Keep a
    // rounded heel behind it and a flat contact at the front.
    let pigment = m.pigment(color);
    let size = r as f32;
    m.taper(
        joint,
        color,
        [x, 2 * r, z],
        [x, r / 2, z + 1],
        r * 2 / 3,
        r * 3 / 4,
    );
    for s in [-1., 1.] {
        m.surface(joint, "hoof", [14, 10], |i, a| {
            let t = i as f32 / 10.;
            let rim = (9. * t.min(1. - t)).min(1.);
            let (f, u) = a.sin_cos();
            let spread = 0.41 + 0.11 * f;
            let p = Vec3::new(
                x as f32 + size * (s * spread + rim * u * (0.51 - 0.14 * t)),
                size * 1.2 * t,
                z as f32 + size * (0.4 - 0.25 * t + f * rim * (1.1 - 0.25 * t)),
            );
            (p, pigment * (1. - 0.21 * (-s * u).max(0.) * rim))
        });
    }
}

fn bison(m: &mut Model, stage: i32) {
    let hump = 5 * stage;
    let coat = if stage == 2 { DARK } else { LIGHT };
    let fore = 26 + stage * 3;
    let back = -22 - stage * 5;
    m.ball(BODY, coat, [0, 45, 0], [29, 28, 40 + hump]);
    m.ball(BODY, DARK, [0, 55, 12], [32 + stage, 26 + hump, 30]);
    m.ball(BODY, coat, [0, 52, fore], [32, 30, 23]);
    let brush = m.brush([0, 52, back - 7]);
    // The brush emerges below the hump in a low arc. Spread the locks
    // into a fork as the lightning pattern develops.
    super::plume(
        m,
        brush,
        [coat, DARK],
        [
            [0, 52, back - 4],
            [1, 51, back - 20],
            [10, 36, back - 28],
            [16, 48, back - 33],
        ],
        [6, 5],
        Vec3::X,
    );
    super::plume(
        m,
        brush,
        [DARK, coat],
        [
            [7, 45, back - 24],
            [16, 38, back - 30],
            [21, 56, back - 35],
            [19 + 4 * stage, 62, back - 35],
        ],
        [7, 7],
        Vec3::Z,
    );
    if stage > 0 {
        // A second tuft catches the lightning color on the final form.
        super::plume(
            m,
            brush,
            [DARK, LIGHT],
            [
                [9, 45, back - 28],
                [14, 46, back - 34],
                [10, 57, back - 39],
                [8, 63 + stage * 3, back - 33],
            ],
            [5, 5],
            Vec3::X,
        );
    }
    for (s, front, hind) in LEGS {
        for (joint, z, x) in [(front, fore - 4, 21), (hind, back, 19)] {
            super::leg(
                m,
                joint,
                coat,
                [s * x, 44, z],
                [s * (x + 4), 12, z - 4],
                [13, 9],
            );
            hoof(m, joint, DARK, s * (x + 4), z - 4, 11);
        }
        m.taper(
            BODY,
            DARK,
            [s * 18, 39, fore],
            [s * 21, 19, fore + 7],
            11,
            0,
        );
        m.leaf(
            HEAD,
            coat,
            [s * 19, 59, fore + 15],
            [s * 39, 58, fore + 11],
            7,
            6,
        );
        let horn = 27 + stage * 10;
        let ivory = if stage == 2 { LIGHT } else { WHITE };
        super::plume(
            m,
            HEAD,
            [ivory, WHITE],
            [
                [s * 16, 60, fore + 15],
                [s * (horn + 12), 65, fore + 20],
                [s * (horn + 6), 71 + stage * 10, fore + 15],
                [s * (horn - 4), 79 + stage * 10, fore + 11],
            ],
            [8, 9],
            Vec3::Z,
        );
        for i in 0..=stage + 1 {
            let z = fore + 5 - i * 11;
            super::plume(
                m,
                BODY,
                [coat, DARK],
                [
                    [s * 17, 72, z],
                    [s * 34, 72, z],
                    [s * 34, 46, z - 3],
                    [s * 37, 31 - i * 3, z - 6],
                ],
                [10, 10],
                Vec3::Z,
            );
        }
    }
    super::head(
        m,
        super::Skull::Horned,
        coat,
        [0, 53, fore + 15],
        [26, 25, 24],
    );
    m.ball(HEAD, DARK, [0, 43, fore + 31], [17, 11, 13]);
    super::chin(m, DARK, [38, fore + 43], 12);
    m.pair(HEAD, INK, [7, 46, fore + 42], [4, 3, 3]);
    if stage == 0 {
        m.eyes(HEAD, [0, 56, fore + 36], 12, 6);
        for x in [-13, 0, 13] {
            m.ball(HEAD, LIGHT, [x, 72, fore + 22], [13, 13, 15]);
        }
        m.tilt(HEAD, LIGHT, [0, 69, fore + 34], [9, 12, 8], [0, 0, -30]);
    } else {
        super::glare(m, [13, 55, fore + 36], 6, coat);
        m.taper(HEAD, DARK, [0, 39, fore + 20], [0, 14, fore + 24], 14, 1);
        for row in 0..3 {
            let z = 26 - row * 13;
            m.tilt(
                BODY,
                DARK,
                [0, 65 + hump + row * 2, z],
                [33, 17, 11],
                [22, 0, 0],
            );
        }
    }
    if stage == 2 {
        // Broken lightning encircles the high part of the hump.
        let [gold, umber] = [LIGHT, DARK].map(|i| m.pigment(i));
        super::coat(m, BODY, [0, 69, 11], [36, 28, 40], |p| {
            let band = p.y - 0.36 * p.z - 0.24 * (p.x.abs() * 6.).sin();
            let flash = (1.5 - 7. * (band - 0.40).abs()).clamp(0., 1.);
            umber.lerp(gold, flash)
        });
    }
    if stage == 2 {
        // Raised lightning running up both faces of the hump.
        for s in [-1, 1] {
            m.taper(
                HEAD,
                LIGHT,
                [s * 18, 69, fore + 32],
                [0, 63, fore + 38],
                5,
                2,
            );
            for step in 0..2 {
                let z = 29 - step * 17;
                m.taper(BODY, LIGHT, [s * 27, 72, z + 4], [s * 21, 89, z - 6], 5, 2);
                m.taper(BODY, LIGHT, [s * 22, 89, z - 6], [s * 28, 72, z - 9], 4, 2);
                m.ball(BODY, LIGHT, [s * 30, 76, z], [4, 5, 4]);
            }
        }
    }
}

fn ox(m: &mut Model) {
    m.ball(BODY, LIGHT, [0, 45, -7], [36, 31, 51]);
    m.ball(BODY, WHITE, [0, 60, 14], [42, 33, 39]);
    let brush = m.brush([0, 44, -44]);
    m.taper(brush, LIGHT, [0, 44, -44], [12, 50, -75], 7, 4);
    for i in -1..=1 {
        super::plume(
            m,
            brush,
            [WHITE, WHITE],
            [
                [9, 45, -68],
                [15 + 7 * i, 54, -82],
                [21 + 10 * i, 66, -77],
                [12 + 11 * i, 79 - i * i * 10, -69 + 9 * i],
            ],
            [8, 9],
            Vec3::X,
        );
    }
    for (s, front, hind) in LEGS {
        for (joint, z) in [(front, 22), (hind, -34)] {
            super::leg(
                m,
                joint,
                LIGHT,
                [s * 24, 48, z],
                [s * 31, 11, z - 6],
                [17, 10],
            );
            hoof(m, joint, WHITE, s * 31, z - 6, 12);
        }
        m.leaf(BODY, WHITE, [s * 23, 65, 25], [s * 43, 23, 10], 16, 11);
        m.leaf(BODY, WHITE, [s * 20, 74, 6], [s * 44, 44, -19], 17, 12);
        m.leaf(BODY, WHITE, [s * 17, 77, -6], [s * 39, 63, -40], 13, 11);
        m.leaf(HEAD, LIGHT, [s * 22, 67, 43], [s * 44, 55, 38], 7, 5);
        super::plume(
            m,
            HEAD,
            [WHITE, WHITE],
            [
                [s * 14, 63, 43],
                [s * 38, 70, 52],
                [s * 58, 71, 44],
                [s * 45, 108, 32],
            ],
            [10, 12],
            Vec3::Z,
        );
        for i in 0..3 {
            let z = 18 - i * 16;
            super::plume(
                m,
                BODY,
                [WHITE, WHITE],
                [
                    [s * 16, 82, z + 11],
                    [s * 40, 89, z + 6],
                    [s * 47, 57, z],
                    [s * 43, 23 + i * 7, z - 7],
                ],
                [12, 10],
                Vec3::Z,
            );
        }
    }
    super::head(m, super::Skull::Horned, LIGHT, [0, 56, 42], [29, 26, 25]);
    m.ball(HEAD, DARK, [0, 42, 59], [19, 13, 16]);
    super::chin(m, DARK, [36, 73], 14);
    m.pair(HEAD, INK, [7, 44, 73], [4, 3, 2]);
    super::glare(m, [14, 58, 63], 6, DARK);
    m.tilt(HEAD, WHITE, [0, 79, 47], [16, 12, 16], [0, 0, 0]);
    m.taper(HEAD, WHITE, [6, 80, 54], [-9, 64, 65], 11, 0);
    m.taper(HEAD, WHITE, [0, 39, 53], [0, 15, 39], 13, 1);
}

fn moose(m: &mut Model, stage: i32) {
    let leg = if stage == 0 { LIGHT } else { DARK };
    let fore = 18 + stage * 4;
    let length = 34 + stage * 6;
    m.ball(
        BODY,
        LIGHT,
        [0, 50, 0],
        [22 + stage * 3, 21 + stage * 2, length],
    );
    m.ball(BODY, leg, [0, 51, fore], [24, 25, 23]);
    m.taper(BODY, LIGHT, [0, 50, fore], [0, 74, fore + 5], 21, 16);
    let brush = m.brush([0, 54, 7 - length]);
    m.tilt(brush, LIGHT, [0, 55, -length], [8, 7, 11], [18, 0, 0]);
    for (s, front, hind) in LEGS {
        for (joint, z, x) in [(front, fore, 16), (hind, -fore, 15)] {
            super::leg(
                m,
                joint,
                leg,
                [s * x, 50, z],
                [s * (x + 4), 8, z - 4],
                [9 + stage, 6 + stage],
            );
            hoof(m, joint, DARK, s * (x + 4), z - 4, 8 + stage * 2);
            if stage > 0 {
                m.leaf(
                    joint,
                    leg,
                    [s * (x + 3), 18, z - 4],
                    [s * (x + 14), 1, z + 4],
                    4,
                    6,
                );
            }
        }
        m.leaf(
            HEAD,
            LIGHT,
            [s * 14, 76, fore + 9],
            [s * 35, 81, fore],
            9,
            6,
        );
        m.leaf(
            HEAD,
            DARK,
            [s * 16, 76, fore + 14],
            [s * 31, 80, fore + 5],
            5,
            4,
        );
        m.leaf(
            BODY,
            LIGHT,
            [s * 10, 58, fore + 10],
            [s * 15, 29, fore + 23],
            9,
            7,
        );
    }
    // The reed mane and leaf-shaped dewlap lengthen into the mature rack.
    for s in [-1, 1] {
        for i in 0..=stage + 1 {
            let z = fore + 7 - i * 10;
            super::plume(
                m,
                BODY,
                [DARK, LIGHT],
                [
                    [s * 7, 66, z],
                    [s * 21, 77, z - 1],
                    [s * 29, 61, z - 9],
                    [s * 24, 43 + i * 3, z - 17],
                ],
                [7, 8],
                Vec3::Z,
            );
        }
    }
    let hide = if stage == 0 { LIGHT } else { DARK };
    let [green, bark] = [LIGHT, DARK].map(|i| m.pigment(i));
    super::coat(m, HEAD, [0, 72, fore + 12], [21, 18, 20], |p| {
        let blaze = ((0.27 + 0.3 * p.y - p.x.abs()) * 15.).clamp(0., 1.);
        if stage == 0 {
            green.lerp(bark, 0.52 * blaze)
        } else {
            bark.lerp(green, blaze)
        }
    });
    m.pair(HEAD, hide, [12, 64, fore + 20], [7, 8, 7]);
    m.tilt(HEAD, leg, [0, 61, fore + 27], [15, 14, 20], [27, 0, 0]);
    super::chin(m, hide, [48, fore + 43], 11);
    m.pair(HEAD, INK, [6, 59, fore + 44], [3, 2, 2]);
    m.eyes(HEAD, [0, 73, fore + 28], 11, 5);
    for (s, joint) in [(-1, CREST), (1, RIGHT_CREST)] {
        let palm = 19 + stage * 10;
        let y = 92 + stage * 4;
        m.taper(
            joint,
            DARK,
            [s * 10, 82, fore + 10],
            [s * palm, y, fore + 7],
            5,
            4 + stage,
        );
        if stage > 0 {
            m.tilt(
                joint,
                DARK,
                [s * palm, y, fore + 6],
                [9 + stage * 4, 8 + stage * 2, 7],
                [0, 0, s * 29],
            );
        }
        for i in 0..=stage + 1 {
            let x = palm + (i * 2 - stage - 1) * 4;
            let h = if i % 2 == 0 { 12 } else { 17 };
            m.taper(
                joint,
                DARK,
                [s * x, y - 3, fore + 6],
                [s * (x + i * 3), y + h, fore + 2],
                5,
                3,
            );
            m.ball(joint, DARK, [s * (x + i * 3), y + h, fore + 2], [3, 4, 3]);
            if stage < 2 {
                m.leaf(
                    joint,
                    LIGHT,
                    [s * x, y, fore + 8],
                    [s * (x + i * 4 + 2), y + h + 1, fore + 4],
                    4,
                    3,
                );
            } else {
                m.tilt(
                    joint,
                    LIGHT,
                    [s * x, y + 3, fore + 12],
                    [2, 6, 2],
                    [0, 0, -s * i * 5],
                );
            }
        }
    }
    if stage > 0 {
        m.taper(BODY, LIGHT, [0, 49, fore + 22], [0, 26, fore + 31], 11, 1);
        m.taper(BODY, DARK, [0, 52, fore + 19], [0, 29, fore + 29], 7, 1);
    }
}

fn deer(m: &mut Model, adult: bool) {
    let leg = if adult { DARK } else { LIGHT };
    let back = if adult { -34 } else { -23 };
    let brush = m.brush([0, 49, back - 6]);
    m.ball(BODY, LIGHT, [0, 48, -4], [20, 17, 17 - back]);
    m.taper(BODY, LIGHT, [0, 43, 19], [0, 75, 29], 16, 12);
    m.taper(BODY, WHITE, [0, 42, 29], [0, 69, 37], 9, 10);
    let [fur, leaf, cream] = [LIGHT, DARK, WHITE].map(|i| m.pigment(i));
    super::coat(m, HEAD, [0, 74, 34], [19, 18, 20], |p| {
        let marking = ((0.15 - (p.x.abs() - 0.48 + 0.32 * p.y).abs()) * 16.).clamp(0., 1.);
        fur.lerp(
            if adult { leaf } else { cream },
            marking * (p.z * 2.).clamp(0., 1.),
        )
    });
    m.ball(HEAD, WHITE, [0, 67, 49], [12, 8, 10]);
    m.eyes(HEAD, [0, 75, 50], 10, 5);
    super::nose(m, [70, 58], 5);
    super::chin(m, WHITE, [63, 58], 8);
    for (s, front, hind) in LEGS {
        for (joint, z) in [(front, 20), (hind, back)] {
            super::leg(m, joint, leg, [s * 12, 48, z], [s * 15, 7, z - 4], [7, 4]);
            hoof(m, joint, if adult { INK } else { DARK }, s * 15, z - 4, 6);
        }
        super::plume(
            m,
            HEAD,
            [leg, leg],
            [
                [s * 9, 78, 34],
                [s * 22, 84, 31],
                [s * 28, 93, 28],
                [s * 34, 104, 34],
            ],
            [10, 5],
            Vec3::Z.cross(Vec3::new(s as f32, 1., 0.)),
        );
        m.leaf(
            HEAD,
            if adult { LIGHT } else { DARK },
            [s * 10, 81, 38],
            [s * 30, 96, 35],
            5,
            3,
        );
        m.taper(HEAD, DARK, [s * 6, 85, 34], [s * 8, 98, 32], 4, 3);
        if adult {
            m.ball(HEAD, WHITE, [s * 8, 98, 32], [3, 1, 3]);
            m.leaf(
                brush,
                WHITE,
                [0, 47, back - 10],
                [s * 23, 74, back - 27],
                10,
                8,
            );
        } else {
            m.ball(HEAD, DARK, [s * 8, 97, 32], [5, 8, 5]);
            for (x, y, z) in [(17, 56, -12), (15, 50, -29), (14, 59, 5)] {
                m.ball(BODY, WHITE, [s * x, y, z], [4, 4, 4]);
            }
        }
    }
    m.tilt(
        brush,
        WHITE,
        [0, 60, back - 13],
        [9, if adult { 25 } else { 13 }, 9],
        [-30, 0, 0],
    );
    if adult {
        // Two separate guardian antlers hover beside the shoulders.
        for (s, joint) in [(-1, CREST), (1, RIGHT_CREST)] {
            super::plume(
                m,
                joint,
                [WHITE, WHITE],
                [
                    [s * 28, 41, 3],
                    [s * 33, 57, 4],
                    [s * 54, 56, 2],
                    [s * 56, 81, 3],
                ],
                [5, 6],
                Vec3::Z,
            );
            m.taper(joint, WHITE, [s * 49, 64, 4], [s * 59, 88, 0], 5, 3);
            m.taper(joint, WHITE, [s * 59, 85, 1], [s * 47, 99, -4], 4, 0);
            for (x, y) in [(44, 60), (52, 72)] {
                m.taper(joint, WHITE, [s * x, y, 4], [s * (x - 8), y + 17, 8], 4, 1);
            }
        }
    }
}
