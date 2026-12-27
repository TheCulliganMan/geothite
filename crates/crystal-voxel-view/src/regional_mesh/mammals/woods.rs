//! Wolves, cliff bears, branch martens, and the hooked quills of the pine forest.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::super::{BODY, DARK, HEAD, INK, LIGHT, Model, WHITE};
use super::LEGS;

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "crookit" => marten(m, false),
        "crookveil" => marten(m, true),
        "cubluff" => bear(m, false),
        "talursa" => bear(m, true),
        "trailpup" => trail_wolf(m, 0),
        "pathfang" => trail_wolf(m, 1),
        "waywolf" => trail_wolf(m, 2),
        "verdigrim" => copper_wolf(m),
        "bristub" => porcupine(m, false),
        "latchquill" => porcupine(m, true),
        _ => return false,
    }
    true
}

fn marten(m: &mut Model, adult: bool) {
    let gap = if adult { 37 } else { 24 };
    let neck = if adult { 38 } else { 49 };
    let r = if adult { 17 } else { 20 };
    let face = if adult { DARK } else { LIGHT };
    // A continuous branch with two bends and a single split at the tip.
    m.taper(BODY, face, [0, 41, gap], [0, 57, 0], r, r);
    m.taper(BODY, face, [0, 57, 0], [0, 41, -gap], r, r);
    m.ball(BODY, LIGHT, [0, 61, 0], [r, r - 3, r]);
    m.ball(BODY, face, [0, 43, -gap], [r, r, r]);
    let brush = m.brush([0, 41, -gap + 8]);
    let fork = [12, 78, -gap - 29];
    super::plume(
        m,
        brush,
        [face, LIGHT],
        [
            [0, 36, -gap + 9],
            [9, 52, -gap - 25],
            [11, 57, -gap - 26],
            [12, 91, -gap - 29],
        ],
        [12, 11],
        Vec3::X,
    );
    for s in [-1, 1] {
        super::plume(
            m,
            brush,
            [LIGHT, DARK],
            [
                [11, 65, -gap - 27],
                fork,
                [12 + s * 15, 86, -gap - 29],
                [
                    12 + s * if adult { 23 } else { 17 },
                    if adult { 107 } else { 99 },
                    -gap - 32,
                ],
            ],
            [8, 7],
            Vec3::Z,
        );
        // The stripe breaks at the shoulder, then runs all the way to the fork.
        super::plume(
            m,
            BODY,
            [LIGHT, DARK],
            [
                [s * 11, 48, gap],
                [s * 18, 66, gap / 2],
                [s * 14, 67, -gap / 2],
                [s * 12, 47, -gap],
            ],
            [4, 6],
            Vec3::X,
        );
        m.taper(BODY, LIGHT, [s * 5, 56, gap], [s * 5, 67, 1], 10, 11);
        m.taper(BODY, LIGHT, [s * 5, 66, 2], [s * 5, 53, -gap], 11, 9);
    }
    for (s, front, hind) in LEGS {
        for (joint, z) in [(front, gap), (hind, -gap)] {
            super::leg(m, joint, DARK, [s * 10, 44, z], [s * 15, 9, z - 4], [9, 6]);
            super::paw(m, joint, DARK, DARK, [s * 15, z], 10);
        }
    }
    m.ball(BODY, face, [0, 45, gap], [r, r + 3, r]);
    super::head(
        m,
        super::Skull::Canine,
        face,
        [0, neck, gap + 14],
        [21, 18, 18],
    );
    m.pair(HEAD, face, [16, neck + 12, gap + 8], [7, 8, 7]);
    m.pair(
        HEAD,
        if adult { LIGHT } else { DARK },
        [16, neck + 13, gap + 13],
        [4, 5, 4],
    );
    let mask = if adult { INK } else { DARK };
    m.ball(
        HEAD,
        if adult { DARK } else { WHITE },
        [0, neck - 6, gap + 26],
        [14, 8, 10],
    );
    for s in [-1, 1] {
        m.leaf(
            HEAD,
            mask,
            [s * 8, neck + 5, gap + 28],
            [s * 21, neck - 4, gap + 15],
            6,
            5,
        );
        m.tilt(
            HEAD,
            mask,
            [s * 16, neck + 14, gap + 9],
            [6, 3, 7],
            [0, 0, -s * 29],
        );
    }
    super::glare(m, [10, neck + 1, gap + 29], 5, face);
    super::nose(m, [neck - 3, gap + 36], 5);
    super::chin(
        m,
        if adult { DARK } else { WHITE },
        [neck - 10, gap + 35],
        9,
    );
    super::whiskers(
        m,
        if adult { LIGHT } else { DARK },
        [10, neck - 6, gap + 31],
        19,
    );
}

fn bear(m: &mut Model, adult: bool) {
    let gap = if adult { 31 } else { 21 };
    let coat = if adult { DARK } else { LIGHT };
    let name = if adult { "talursa" } else { "cubluff" };

    // Sculpted continuous bear anatomy, genuine overlapping fractured
    // basalt growths, articulated shoulder/hip paws and a short tail.
    m.brush([0, 46, -gap - 8]);
    super::super::starter_sculpts::append(m, name);
    // The actual animated gaze, nostril, lower jaw and brow remain native.
    super::nose(m, [55, gap + 50], 8);
    let jaw = m.jaw([0, 51, gap + 39]);
    m.ball(jaw, INK, [0, 49, gap + 46], [8, 3, 3]);
    m.ball(jaw, coat, [0, 45, gap + 41], [11, 4, 7]);
    let (lid, _) = m.eye_joints(HEAD, 65, 6);
    m.pair(lid, WHITE, [15, 65, gap + 39], [6, 7, 5]);
    m.eyes(HEAD, [0, 65, gap + 43], 15, 6);
    for s in [-1, 1] {
        m.brow([s * 15, 73, gap + 37], DARK, [9, 3, 5], s * if adult { 18 } else { 4 });
    }
}

fn trail_wolf(m: &mut Model, stage: i32) {
    let gap = 18 + stage * 8;
    let h = 39 + stage * 5;
    let y = h + 22;
    let z = gap + 9;
    let name = ["trailpup", "pathfang", "waywolf"][stage as usize];
    // Native gait and rotating ear/brush owners remain. The original
    // layered crest, underside and trail markings are not separate props.
    m.brush([0, h + 4, -gap]);
    for s in [-1, 1] {
        let joint = if s < 0 {
            super::super::CREST
        } else {
            super::super::RIGHT_CREST
        };
        m.hinge(joint, [s * 14, y + 13, z]);
    }
    super::super::starter_sculpts::append(m, name);

    let (lid, _) = m.eye_joints(HEAD, y + 2, 6);
    m.pair(lid, WHITE, [13, y + 2, z + 18], [6, 7, 5]);
    m.eyes(HEAD, [0, y + 2, z + 21], 13, 6);
    for s in [-1, 1] {
        m.brow([s * 13, y + 10, z + 17], DARK, [8, 3, 4], s * if stage == 0 { 4 } else { 20 });
    }
    super::nose(m, [y - 6, z + 30 + stage * 3], 6);
    let jaw = m.jaw([0, y - 11, z + 16]);
    m.ball(jaw, INK, [0, y - 12, z + 25 + stage * 3], [10, 3, 4]);
    m.ball(jaw, WHITE, [0, y - 16, z + 19 + stage * 3], [12, 4, 9]);
}

fn copper_wolf(m: &mut Model) {
    // The approved float-copper guardian is one massive mineral wolf,
    // with rounded natural lobes and exposed copper on the high surfaces,
    // not a stack of armor leaves or pointed fur. Native gait preserved.
    m.brush([0, 49, -39]);
    for s in [-1, 1] {
        let crest = if s < 0 { super::super::CREST } else { super::super::RIGHT_CREST };
        m.hinge(crest, [s * 14, 75, 48]);
    }
    super::super::starter_sculpts::append(m, "verdigrim");
    let (lid, _) = m.eye_joints(HEAD, 67, 6);
    m.pair(lid, WHITE, [13, 67, 68], [6, 6, 5]);
    m.eyes(HEAD, [0, 67, 72], 13, 6);
    for s in [-1, 1] {
        m.brow([s * 13, 74, 68], LIGHT, [9, 3, 5], s * 25);
    }
    super::nose(m, [56, 85], 8);
    let jaw = m.jaw([0, 51, 69]);
    m.ball(jaw, INK, [0, 48, 84], [12, 4, 5]);
    m.ball(jaw, DARK, [0, 44, 77], [13, 5, 10]);
}

fn porcupine(m: &mut Model, adult: bool) {
    let coat = if adult { DARK } else { LIGHT };
    let tip = if adult { LIGHT } else { WHITE };
    m.ball(BODY, coat, [0, 41, 0], [34, 32, 45]);
    m.ball(BODY, DARK, [0, 49, -9], [35, 30, 40]);
    let brush = m.brush([0, 36, -31]);
    super::plume(
        m,
        brush,
        [coat, coat],
        [[0, 36, -25], [2, 19, -45], [22, 29, -71], [26, 43, -82]],
        [17, 15],
        Vec3::X,
    );
    // Shorter quills lie back along the paddle and fan out at the tip.
    for j in -1..=1 {
        super::plume(
            m,
            brush,
            [coat, tip],
            [
                [6 + j * 6, 33, -41],
                [11 + j * 11, 49, -53],
                [20 + j * 12, 52, -71],
                [24 + j * 13, if adult { 34 } else { 49 }, -83 + j * j * 7],
            ],
            [6, 6],
            Vec3::X,
        );
    }
    for (s, front, hind) in LEGS {
        for (joint, z) in [(front, 26), (hind, -23)] {
            super::leg(m, joint, coat, [s * 21, 39, z], [s * 25, 8, z], [12, 9]);
            super::paw(m, joint, coat, tip, [s * 25, z + 5], 11);
        }
        m.ball(HEAD, coat, [s * 18, 58, 33], [9, 10, 8]);
        m.ball(HEAD, DARK, [s * 19, 60, 39], [4, 5, 4]);
    }
    super::head(m, super::Skull::Burrower, coat, [0, 41, 34], [26, 24, 27]);
    m.ball(HEAD, coat, [0, 36, 55], [14, 12, 13]);
    if adult {
        super::glare(m, [13, 44, 56], 6, DARK);
    } else {
        m.eyes(HEAD, [0, 44, 57], 12, 6);
    }
    super::nose(m, [38, 67], 5);
    super::chin(m, coat, [31, 67], 10);
    m.pair(HEAD, tip, [3, 28, 65], [2, 4, 2]);
    super::whiskers(m, coat, [10, 35, 62], 14);
    for z in [-27, -8, 14] {
        for (x, y) in [(-28, 47), (-15, 63), (0, 69), (15, 63), (28, 47)] {
            let bend = if adult { 33 } else { 18 };
            let height = if adult { 42 } else { 27 };
            let flank = x * 3 / 2;
            super::plume(
                m,
                BODY,
                [coat, tip],
                [
                    [x, y - 8, z + 7],
                    [flank, y + height, z + 2],
                    [flank, y + height, z - bend + 6],
                    [flank, if adult { y - 1 } else { y + 13 }, z - bend],
                ],
                [8, 8],
                Vec3::X,
            );
        }
    }
    for s in [-1, 1] {
        super::plume(
            m,
            HEAD,
            [coat, tip],
            [
                [s * 3, 57, 37],
                [s * 7, 66, 35],
                [s * 6, 76, 28],
                [s * 8, if adult { 92 } else { 84 }, 14],
            ],
            [6, 8],
            Vec3::X,
        );
        m.tilt(
            HEAD,
            WHITE,
            [s * 13, 44, 55],
            [6, 5, 4],
            [0, s * 12, s * 21],
        );
    }
}
