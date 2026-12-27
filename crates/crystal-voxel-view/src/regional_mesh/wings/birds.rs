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
    let y = if chick { 61 } else { 83 };
    let radius = if chick { 17 } else { 13 };
    let z = if chick { 18 } else { 25 };

    // Approved F014 family, sculpted curved neck, closed bell resonator,
    // articulated coverts/primaries and physically webbed feet. These
    // are the same owners as the original live wing and walking rig.
    super::super::starter_sculpts::append(m, name);

    // The actual native face hinges and bill are retained, so calling,
    // blinking, gaze and beak opening remain animated.
    let reach = if chick { 28 } else { 39 };
    bill(m, DARK, [y - 2, z + 9], [reach, 6, 4, 0]);
    let (lid, _) = m.eye_joints(HEAD, y + 2, 5);
    m.pair(lid, WHITE, [radius - 6, y + 2, z + 10], [6, 6, 5]);
    m.eyes(HEAD, [0, y + 2, z + 14], radius - 6, 5);
    for (s, _, _) in WINGS {
        m.brow(
            [s * (radius - 6), y + 7, z + 11],
            DARK,
            [6, 2, 4],
            s * if chick { 3 } else { 16 },
        );
    }
    for (s, foot) in FEET {
        m.taper(foot, DARK, [s * 10, 24, -1], [s * 11, 5, 4], 7, 5);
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
    // Original one/two/four signal crests, wing feathers and pivoting
    // webbed feet are now real authored geometry. Keep native wing and
    // wrist owners at their actual sculpted shoulder and folded wrist.
    for (s, arm, tip) in WINGS {
        let wrist = if baby { [28 * s, 44, 13] } else { [31 * s, 45 + s * 5, -s * 18] };
        m.hinge(arm, [s * 10, 42, 0]);
        m.hinge(tip, wrist);
        m.hinge(if s < 0 { CREST } else { RIGHT_CREST }, [s * if baby { 0 } else { 3 }, 77, 18]);
    }
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 71, 6);
    m.pair(lid, WHITE, [10, 71, 33], [6, 7, 4]);
    m.eyes(HEAD, [0, 71, 37], 10, 6);
    let jaw = m.jaw([0, 60, 32]);
    m.ball(jaw, INK, [0, 59, 42], [12, 2, 11]);
    m.ball(jaw, DARK, [0, 57, 39], [12, 3, 13]);
    m.ball(jaw, LIGHT, [0, 60, 46], [8, 1, 6]);
    m.pair(HEAD, INK, [5, 66, 43], [1, 1, 2]);
    for s in [-1, 1] {
        m.brow(
            [s * 11, if baby { 80 } else { 78 }, 32],
            if baby { LIGHT } else { DARK },
            [8, 2, 4],
            s * if baby { 1 } else { 18 },
        );
    }
}
pub(super) fn grouse(m: &mut Model, name: &str) {
    let chick = name == "pipboom";
    // Actual original raised tail fan, barred overlapping wing feathers,
    // paired booming resonators and stamping toes now form the authored
    // skin. Keep the native head, beak, eyes, display crest and wing joints.
    for (s, ear) in EARS {
        m.hinge(ear, [s * 8, 74, 7]);
    }
    for (s, arm, _) in WINGS {
        m.hinge(arm, [s * 20, 49, 6]);
    }
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 68, 6);
    m.pair(lid, WHITE, [10, 68, 31], [6, 7, 4]);
    m.eyes(HEAD, [0, 68, 35], 10, 6);
    bill(m, DARK, [61, 29], [19, 9, 6, 4]);
    for s in [-1, 1] {
        m.brow(
            [s * 10, 74, 32],
            if chick { LIGHT } else { DARK },
            [8, 3, 4],
            if chick { s * 4 } else { s * 22 },
        );
    }
}
pub(super) fn hawk(m: &mut Model, name: &str) {
    let adult = name == "silohawk";
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 69, 6);
    m.pair(lid, WHITE, [12, 69, 28], [7, 7, 5]);
    m.eyes(HEAD, [0, 69, 33], 12, 6);
    bill(m, LIGHT, [61, 27], [if adult { 25 } else { 21 }, 9, 8, 11]);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 10, 76, 22]);
        m.brow(
            [s * 11, 75, 30],
            LIGHT,
            [10, 3, 5],
            s * if adult { 26 } else { 13 },
        );
    }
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
    let y = if ghost { 59 } else { 69 };
    m.eye_joints(HEAD, y, if chick { 11 } else { 8 });
    m.jaw([0, y - 9, 33]); // exact bill helper anchor from original
    for (s, ear) in EARS {
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 13, y + if chick { 14 } else { 10 }, 35]);
        if !chick {
            m.hinge(ear, [s * 12, y + 11, 4]);
        }
    }
    super::super::starter_sculpts::append(m, name);
}

pub(super) fn swallow(m: &mut Model, name: &str) {
    let flying = name == "bankwing";
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 60, 6);
    m.pair(lid, WHITE, [11, 60, 36], [7, 7, 5]);
    m.eyes(HEAD, [0, 60, 41], 11, 6);
    bill(m, DARK, [53, 33], [if flying { 29 } else { 22 }, 8, 5, 2]);
    for (s, _, _) in WINGS {
        m.brow(
            [s * 11, 66, 38],
            DARK,
            [8, 3, 4],
            s * if flying { 22 } else { 5 },
        );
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
    // Actual compact snow bunting, two anatomical feather fans and
    // three attached tail feathers. Each moving wing keeps native owners.
    for (s, arm, tip) in WINGS {
        m.hinge(arm, [s * 12, 36, 1]);
        let up = if spiral { s } else { 1 };
        m.hinge(tip, [s * if small { 22 } else { 40 }, if small { 35 } else { 42 + up * 18 }, -5]);
    }
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, y, 7);
    m.pair(lid, WHITE, [11, y, 24], [6, 7, 5]);
    m.eyes(HEAD, [0, y, 27], 11, 7);
    bill(m, DARK, [y - 6, 22], [17, 6, 5, 2]);
    for s in [-1, 1] {
        m.brow(
            [s * 10, y + if small { 9 } else { 7 }, 25],
            if small { WHITE } else { DARK },
            [7, 2, 4],
            s * if small { 4 } else { 16 },
        );
    }
}
