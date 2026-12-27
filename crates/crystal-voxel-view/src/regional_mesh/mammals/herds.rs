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
    let fore = 26 + stage * 3;
    let back = -22 - stage * 5;
    let coat = if stage == 2 { DARK } else { LIGHT };
    let name = ["sodcalf", "rumblehide", "thundraze"][stage as usize];
    // Original low rump, high shaggy shoulder, paired curved keratin horns,
    // cloven hooves and the mature golden lightning stripe are real
    // authored geometry. Native four-foot gait, brush and head remain.
    m.brush([0, 52, back - 7]);
    super::super::starter_sculpts::append(m, name);
    super::chin(m, DARK, [38, fore + 43], 12);
    m.pair(HEAD, INK, [7, 46, fore + 42], [4, 3, 3]);
    if stage == 0 {
        m.eyes(HEAD, [0, 56, fore + 36], 12, 6);
    } else {
        super::glare(m, [13, 55, fore + 36], 6, coat);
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
    let fore = 18 + stage * 4;
    let length = 34 + stage * 6;
    let name = ["wadebud", "rakehorn", "marshrack"][stage as usize];
    let hide = if stage == 0 { LIGHT } else { DARK };

    // Native body, root-hoof, scalloped antler and tail ownership stay
    // with the existing walking, charging and brow hinges.
    m.brush([0, 54, 7 - length]);
    super::super::starter_sculpts::append(m, name);
    // Retain independently moving gaze, brows, jaw and native nostrils.
    super::chin(m, hide, [52, fore + 42], 11);
    m.pair(HEAD, INK, [5, 61, fore + 40], [3, 2, 2]);
    let (lid, _) = m.eye_joints(HEAD, 74, 5);
    m.pair(lid, WHITE, [13, 74, fore + 27], [5, 6, 5]);
    m.eyes(HEAD, [0, 74, fore + 30], 13, 5);
    for s in [-1, 1] {
        m.brow([s * 13, 80, fore + 26], if stage == 0 { DARK } else { LIGHT }, [7, 2, 4], s * 10);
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
