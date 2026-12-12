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
    let r = if adult { 37 } else { 29 };
    let gap = if adult { 31 } else { 21 };
    let coat = if adult { DARK } else { LIGHT };
    m.ball(BODY, DARK, [0, 45, 0], [r, 31, gap + 18]);
    // A little tuft at the rump, with a split cap of lichen that runs
    // down from the last pair of basalt shelves.
    let tail = m.brush([0, 46, -gap - 8]);
    m.tilt(tail, DARK, [0, 48, -gap - 17], [10, 9, 11], [19, 0, 0]);
    for side in [-1, 1] {
        m.leaf(
            tail,
            LIGHT,
            [side, 53, -gap - 20],
            [side * 9, 49, -gap - 27],
            4,
            3,
        );
    }
    m.ball(BODY, coat, [0, 56, gap - 6], [r + 4, 28, 29]);
    for side in [-1, 1] {
        // Lichen crosses the basalt in angled shelves, broadening with age.
        for (z, y) in [(gap - 6, 64), (0, 57), (-gap + 4, 49)] {
            m.tilt(
                BODY,
                if adult { LIGHT } else { DARK },
                [side * (r - 1), y, z],
                [8, 10, 17],
                [-26, 0, side * 15],
            );
            m.tilt(
                BODY,
                if adult { DARK } else { LIGHT },
                [side * r, y - 6, z],
                [9, 8, 17],
                [-26, 0, side * 15],
            );
        }
        for i in 0..2 {
            m.leaf(
                HEAD,
                if adult { LIGHT } else { DARK },
                [side * 12, 78 - i * 11, gap + 30],
                [side * 31, 66 - i * 10, gap + 8],
                7,
                6,
            );
        }
    }
    // Small patches of lichen break up the alternating stone shelves.
    for s in [-1, 1] {
        for (x, y, z) in [(r + 5, 66, gap - 6), (r + 4, 54, -4), (r + 4, 50, -gap + 4)] {
            m.tilt(BODY, LIGHT, [s * x, y, z], [3, 4, 7], [-28, 0, 0]);
            m.tilt(BODY, WHITE, [s * x, y + 3, z + 3], [2, 2, 3], [-21, 0, 0]);
        }
    }
    let brush = m.brush([0, 44, -gap - 12]);
    m.ball(brush, DARK, [0, 47, -gap - 19], [9, 8, 9]);
    for (s, front, hind) in LEGS {
        for (joint, z) in [(front, gap), (hind, -gap)] {
            let x = s * (r - 9);
            super::leg(
                m,
                joint,
                coat,
                [x, 51, z],
                [x + s * 4, 12, z],
                [r - 17, r - 22],
            );
            m.ball(joint, DARK, [x + s * 3, 9, z + 4], [r - 17, 9, r - 14]);
            for i in [-1, 0, 1] {
                m.taper(
                    joint,
                    WHITE,
                    [x + s * 3 + i * 7, 10, z + r - 20],
                    [x + s * 3 + i * 8, 2, z + r - 8],
                    4,
                    2,
                );
            }
        }
    }
    super::head(m, super::Skull::Bear, coat, [0, 60, gap + 18], [29, 23, 23]);
    m.pair(HEAD, coat, [22, 78, gap + 14], [10, 10, 9]);
    m.pair(HEAD, INK, [22, 78, gap + 21], [6, 6, 4]);
    m.ball(
        HEAD,
        if adult { DARK } else { LIGHT },
        [0, 53, gap + 35],
        [18, 12, 13],
    );
    super::nose(m, [57, gap + 47], 8);
    let jaw = m.jaw([0, 51, gap + 39]);
    m.ball(jaw, INK, [0, 49, gap + 46], [8, 3, 3]);
    m.ball(jaw, coat, [0, 45, gap + 41], [11, 4, 7]);
    if adult {
        super::glare(m, [14, 64, gap + 37], 6, DARK);
        // Interlocking basalt columns with light fractured caps.
        for (x, y, z) in [
            (0, 97, 10),
            (14, 93, 13),
            (27, 87, 14),
            (35, 77, 19),
            (12, 86, -10),
            (25, 77, -10),
            (9, 76, -27),
        ] {
            for s in [-1, 1] {
                if x == 0 && s == 1 {
                    continue;
                }
                m.block(BODY, DARK, [x * s, y - 19, z], [9, 20, 11]);
                m.block(BODY, LIGHT, [x * s, y, z], [9, 3, 11]);
                m.block(BODY, WHITE, [x * s, y + 3, z + 2], [4, 1, 6]);
            }
        }
    } else {
        m.eyes(HEAD, [0, 63, gap + 39], 13, 6);
        for x in [-19, 0, 19] {
            let y = if x == 0 { 88 } else { 81 };
            m.block(BODY, DARK, [x, y - 11, 1], [10, 12, 12]);
            m.block(BODY, LIGHT, [x, y, 1], [9, 3, 11]);
            m.tilt(BODY, WHITE, [x - 2, y + 3, 3], [4, 1, 5], [0, 20, 0]);
        }
    }
}

fn trail_wolf(m: &mut Model, stage: i32) {
    let gap = 18 + stage * 8;
    let h = 39 + stage * 5;
    let r = 24 - stage;
    m.ball(BODY, LIGHT, [0, h, -1], [r, r, gap + 16]);
    m.ball(BODY, WHITE, [0, h - 8, 6], [r - 3, r - 6, gap + 12]);
    m.tilt(
        BODY,
        DARK,
        [0, h + 12, -5],
        [r - 2, r - 6, gap + 10],
        [4, 0, 0],
    );
    m.ball(BODY, DARK, [0, h + 5, gap], [25, 24, 20]);
    m.taper(
        BODY,
        WHITE,
        [0, h + 16, gap + 8],
        [0, h - 19, gap + 17],
        19,
        5,
    );
    let tip = if stage == 0 { 68 } else { 86 - stage * 8 };
    let brush = m.brush([0, h + 4, -gap]);
    let tail = [20 + 3 * stage, tip + 14, -gap - 43 - stage * 9];
    super::plume(
        m,
        brush,
        [DARK, WHITE],
        [
            [0, h + 4, -gap + 9],
            [12, h + 6, -gap - 13],
            [15, tip + 5, -gap - 22],
            tail,
        ],
        [15, 17],
        Vec3::X,
    );
    for (s, front, hind) in LEGS {
        for (joint, z) in [(front, gap), (hind, -gap)] {
            let x = s * (15 + stage);
            let t = if joint == front { 3 } else { -5 };
            super::leg(m, joint, LIGHT, [x, h, z], [x + s * 3, 10, z + t], [11, 7]);
            super::paw(m, joint, WHITE, WHITE, [x + s * 3, z + t + 4], 10);
            for fork in [-1, 1] {
                m.taper(
                    joint,
                    WHITE,
                    [x + s * 2, 10, z + t + 7],
                    [x + s * 2 + fork * 7, 19, z + t + 6],
                    3,
                    2,
                );
            }
            if stage > 0 {
                m.tilt(joint, WHITE, [x + s * 2, 23, z + t], [9, 4, 9], [16, 0, 0]);
            }
        }
        if stage == 2 {
            for i in 0..3 {
                m.leaf(
                    BODY,
                    WHITE,
                    [s * 14, h - 7 + i * 8, gap + 12],
                    [s * 34, h + 6 + i * 10, gap - 14],
                    9,
                    6,
                );
            }
        }
    }
    // Fur crests lengthen down the spine, ending in blue direction marks.
    for s in [-1, 1] {
        for i in 0..=stage {
            let z = gap - 7 - 19 * i;
            super::plume(
                m,
                BODY,
                [DARK, LIGHT],
                [
                    [s * 9, h + 9, z + 8],
                    [s * 15, h + 27, z],
                    [s * 16, h + 30, z - 13],
                    [s * 12, h + 31 + stage * 4, z - 22],
                ],
                [8, 9],
                Vec3::X,
            );
        }
        super::plume(
            m,
            HEAD,
            [DARK, if stage == 0 { DARK } else { LIGHT }],
            [
                [s * 14, h + 20, gap + 19],
                [s * 23, h + 13, gap + 14],
                [s * 26, h + 19, gap + 4],
                [s * (31 + stage * 3), h + 19 + stage * 4, gap - 8],
            ],
            [8, 9],
            Vec3::Y,
        );
        m.leaf(
            HEAD,
            WHITE,
            [s * 10, h + 20, gap + 26],
            [s * 26, h + 10, gap + 13],
            6,
            6,
        );
    }
    let y = h + 22;
    let z = gap + 9;
    super::head(
        m,
        super::Skull::Canine,
        DARK,
        [0, y, z],
        [27 - stage * 2, 23 - stage, 22],
    );
    m.ball(
        HEAD,
        WHITE,
        [0, y - 7, z + 13],
        [22 - stage * 2, 13, 15 + 3 * stage],
    );
    for s in [-1, 1] {
        // The ear cups the lighter inner fur. The root widens before
        // tapering, with a turned-back tip on the older wolves.
        let [outer, inner] = [DARK, LIGHT].map(|i| m.pigment(i));
        let joint = if s < 0 {
            super::super::CREST
        } else {
            super::super::RIGHT_CREST
        };
        m.hinge(joint, [s * 14, y + 13, z]);
        m.surface(joint, "pinna", [24, 18], |row, a| {
            let t = row as f32 / 18.;
            let (front, across) = a.sin_cos();
            let span = (PI * t).sin().max(0.).sqrt() * (16. - 13. * t);
            let bowl = front.max(0.).powi(4);
            let p = Vec3::new(
                s as f32 * (13. + 9. * t) + span * across,
                y as f32 + 6. + (28. + 1.5 * stage as f32) * t,
                z as f32 + 2. - (6. + stage as f32) * t * t + span * (0.84 * front - 0.37 * bowl),
            );
            let patch = ((front - 0.64 - 0.46 * t.powi(3)) * 9.).clamp(0., 1.);
            (p, outer.lerp(inner * (1. - 0.20 * bowl), patch))
        });
    }
    m.taper(HEAD, LIGHT, [0, y + 18, z + 12], [0, y - 2, z + 22], 8, 2);
    if stage == 0 {
        m.eyes(HEAD, [0, y + 1, z + 20], 12, 6);
    } else {
        super::glare(m, [12, y + 2, z + 18], 6, DARK);
        m.pair(HEAD, WHITE, [12, y - 14, z + 23], [2, 5, 3]);
    }
    super::nose(m, [y - 4, z + 28 + stage * 3], 6);
    let jaw = m.jaw([0, y - 11, z + 16]);
    m.ball(jaw, INK, [0, y - 12, z + 25 + stage * 3], [10, 3, 4]);
    m.ball(jaw, WHITE, [0, y - 16, z + 19 + stage * 3], [12, 4, 9]);
}

fn copper_wolf(m: &mut Model) {
    m.ball(BODY, DARK, [0, 44, -7], [34, 30, 56]);
    m.ball(BODY, LIGHT, [0, 55, -7], [35, 23, 51]);
    m.ball(BODY, DARK, [0, 49, 23], [39, 34, 37]);
    let brush = m.brush([0, 49, -39]);
    m.taper(brush, DARK, [0, 49, -39], [27, 29, -79], 16, 18);
    m.tilt(brush, LIGHT, [20, 48, -66], [13, 9, 26], [27, -25, 0]);
    super::plume(
        m,
        brush,
        [DARK, LIGHT],
        [[17, 42, -62], [22, 27, -74], [29, 26, -92], [45, 14, -108]],
        [16, 14],
        Vec3::X,
    );
    for s in [-1, 1] {
        for i in 0..3 {
            let z = 32 - i * 20;
            super::plume(
                m,
                BODY,
                [DARK, LIGHT],
                [
                    [s * 17, 53, z + 9],
                    [s * 33, 64, z + 6],
                    [s * 38, 58, z - 11],
                    [s * 41, 40, z - 22],
                ],
                [10, 11],
                Vec3::Z,
            );
        }
        m.leaf(HEAD, LIGHT, [s * 8, 76, 58], [s * 33, 65, 39], 8, 5);
        m.leaf(HEAD, DARK, [s * 19, 61, 50], [s * 33, 31, 34], 12, 8);
    }
    for (s, front, hind) in LEGS {
        m.ball(BODY, LIGHT, [s * 24, 63, 19], [19, 18, 24]);
        m.ball(BODY, DARK, [s * 27, 59, 23], [17, 16, 19]);
        m.ball(BODY, WHITE, [s * 35, 75, 26], [4, 3, 4]);
        for (joint, z) in [(front, 32), (hind, -36)] {
            super::leg(m, joint, DARK, [s * 25, 51, z], [s * 29, 9, z], [17, 12]);
            super::paw(m, joint, DARK, LIGHT, [s * 29, z + 4], 16);
        }
        m.taper(HEAD, LIGHT, [s * 14, 75, 48], [s * 22, 102, 44], 11, 1);
        m.taper(HEAD, DARK, [s * 14, 76, 55], [s * 21, 98, 46], 7, 0);
        m.leaf(HEAD, LIGHT, [s * 12, 67, 57], [s * 34, 38, 42], 10, 7);
    }
    super::head(m, super::Skull::Canine, DARK, [0, 65, 49], [27, 23, 24]);
    m.ball(HEAD, LIGHT, [0, 54, 67], [17, 12, 18]);
    m.ball(HEAD, DARK, [0, 51, 73], [14, 10, 14]);
    m.taper(HEAD, LIGHT, [0, 86, 57], [0, 63, 73], 11, 2);
    super::glare(m, [13, 67, 69], 6, LIGHT);
    super::nose(m, [56, 85], 8);
    super::whiskers(m, LIGHT, [12, 53, 80], 18);
    let jaw = m.jaw([0, 51, 69]);
    m.ball(jaw, INK, [0, 48, 84], [12, 4, 5]);
    m.ball(jaw, DARK, [0, 44, 77], [13, 5, 10]);
    m.pair(HEAD, WHITE, [9, 48, 85], [2, 4, 2]);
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
