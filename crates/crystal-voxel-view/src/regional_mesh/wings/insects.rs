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
    let span = if queen { 78 } else if worker { 57 } else { 65 };
    m.eye_joints(HEAD, 61, 7);
    m.jaw([0, 48, 42]);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 7, 72, 28]);
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 10, if worker { 71 } else { 69 }, 44]);
    }
    for (s, arm, tip) in WINGS {
        m.hinge(arm, [s * 12, 48, 2]);
        m.hinge(tip, [s * span * 2 / 3, 63, -14]);
    }
    super::super::starter_sculpts::append(m, name);
}

pub(super) fn mayfly(m: &mut Model, name: &str) {
    let adult = name == "hatchrush";
    let y = if adult { 30 } else { 28 };
    // Native four feather/membrane owners, antenna hinges, abdominal
    // supports and six-legged tripod gait remain; exact curved anatomy
    // and thinned cells are authored rather than stacked procedural parts.
    for (s, ear) in EARS {
        m.hinge(ear, [s * 7, y + 7, 26]);
    }
    for (s, arm, tip) in WINGS {
        m.hinge(arm, [s * 3, y - 3, 4]);
        m.hinge(tip, [s * if adult { 25 } else { 17 }, y + if adult { 27 } else { 12 }, -11]);
    }
    super::super::starter_sculpts::append(m, name);
    m.pair(HEAD, DARK, [11, y + 5, 28], [8, 10, 8]);
    m.eyes(HEAD, [0, y + 5, 35], 11, 7);
    let jaw = m.jaw([0, y, 28]);
    m.tilt(jaw, DARK, [0, y - 1, 35], [7, 3, 4], [10, 0, 0]);
    m.tilt(jaw, LIGHT, [0, y - 3, 34], [6, 3, 5], [10, 0, 0]);
    m.tilt(HEAD, LIGHT, [0, y + 5, 34], [5, 8, 4], [10, 0, 0]);
    for s in [-1, 1] {
        m.leaf(jaw, DARK, [s * 4, y, 33], [s * 14, y - 4, 41], 3, 3);
    }
}

// Cloud-authored Northstar mosquito family. The unrelated Mosquitan
// remains on its separate native procedural model.
pub(super) fn mosquito_authored(m: &mut Model, name: &str) {
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 63, 6);
    m.pair(lid, WHITE, [10, 63, 34], [7, 9, 5]);
    m.eyes(HEAD, [0, 63, 38], 10, 6);
    m.jaw([0, 57, 32]);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 5, 71, 21]);
        if name == "skeeterex" {
            m.brow([s * 9, 69, 36], DARK, [10, 3, 4], s * 29);
        }
    }
}

// Original cloud-authored pressure adult; not the Skeeterex model.
pub(super) fn mosquitan_authored(m: &mut Model) {
    super::super::starter_sculpts::append(m, "mosquitan");
    let (lid, _) = m.eye_joints(HEAD, 63, 6);
    m.pair(lid, WHITE, [10, 63, 34], [7, 9, 5]);
    m.eyes(HEAD, [0, 63, 38], 10, 6);
    m.jaw([0, 57, 32]);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 5, 71, 21]);
        m.brow([s * 9, 69, 36], DARK, [10, 3, 4], s * 29);
    }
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

// Two original closed aquatic stages. Native gaze and all existing
// jaw/antenna hinge pivots remain; the reservoir pupa has no active wings.
pub(super) fn wriggler(m: &mut Model, name: &str) {
    super::super::starter_sculpts::append(m, name);
    if name == "wrigglet" {
        m.jaw([0, 23, 34]);
        let (lid, _) = m.eye_joints(HEAD, 33, 6);
        m.pair(lid, WHITE, [11, 33, 42], [6, 9, 4]);
        m.eyes(HEAD, [0, 33, 45], 11, 6);
        for (s, ear) in EARS {
            m.hinge(ear, [s * 8, 44, 29]);
            m.brow([s * 10, 41, 40], LIGHT, [7, 2, 3], s * 6);
        }
    } else {
        let (lid, _) = m.eye_joints(HEAD, 62, 6);
        m.pair(lid, WHITE, [11, 62, 29], [7, 9, 4]);
        m.eyes(HEAD, [0, 62, 33], 11, 6);
        for (s, ear) in EARS {
            m.hinge(ear, [s * 8, 73, 2]);
        }
    }
}

pub(super) fn skipper(m: &mut Model, name: &str) {
    let (eye_y, eye_radius, brow_y, brow_z) = match name {
        "dakotaskip" => (68, 9, 77, 23),
        "silksod" => (54, 6, 61, 26),
        _ => (41, 7, 49, 39),
    };
    m.eye_joints(HEAD, eye_y, eye_radius);
    if name == "dakotaskip" { m.jaw([0, 60, 22]); }
    if name == "tussnip" { m.jaw([0, 28, 35]); }
    for (s, ear) in EARS {
        if name == "dakotaskip" { m.hinge(ear, [s*6, 77, 11]); }
        if name == "tussnip" { m.hinge(ear, [s*4, 54, 16]); }
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * if name == "dakotaskip" { 9 } else { 10 }, brow_y, brow_z]);
    }
    super::super::starter_sculpts::append(m, name);
}

pub(super) fn hopper(m: &mut Model, name: &str) {
    let fan = name == "windhopper";
    super::super::starter_sculpts::append(m, name);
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
    }
}

pub(super) fn caddis(m: &mut Model, name: &str) {
    super::caddis_authored::append(m, name);
    if name == "tesslarv" {
        let jaw = m.jaw([0, 23, 25]);
        m.ball(jaw, LIGHT, [0, 19, 32], [10, 5, 6]);
        m.ball(jaw, DARK, [0, 20, 37], [6, 3, 3]);
        for (s, ear) in EARS {
            m.hinge(ear, [s * 7, 36, 22]);
            m.taper(ear, DARK, [s * 7, 36, 22], [s * 17, 55, 33], 3, 1);
            m.taper(jaw, DARK, [s * 7, 22, 31], [s * 15, 16, 44], 4, 1);
            m.leaf(HEAD, LIGHT, [s * 3, 39, 31], [s * 18, 40, 13], 5, 5);
        }
        let (lid, _) = m.eye_joints(HEAD, 30, 6);
        m.pair(lid, WHITE, [9, 30, 32], [6, 8, 5]);
        m.eyes(HEAD, [0, 30, 37], 9, 6);
        legs(m, DARK, 22, 26);
    } else {
        let (lid, _) = m.eye_joints(HEAD, 57, 7);
        m.pair(lid, WHITE, [8, 57, 28], [7, 9, 4]);
        m.eyes(HEAD, [0, 57, 32], 8, 7);
        m.tilt(HEAD, DARK, [0, 48, 29], [6, 3, 5], [11, 0, 0]);
        m.tilt(HEAD, WHITE, [0, 46, 29], [5, 2, 4], [11, 0, 0]);
        feelers(m, DARK, WHITE, [4, 66, 15], 15);
        for (s, arm, _) in WINGS {
            m.brow([s * 8, 65, 27], LIGHT, [7, 3, 4], s * 12);
            m.leaf(HEAD, WHITE, [s * 5, 50, 28], [s * 20, 48, 16], 6, 4);
            m.ball(arm, DARK, [s * 16, 50, 1], [10, 13, 11]);
            m.leaf(BODY, DARK, [s * 8, 53, -4], [s * 7, 23, -18], 8, 7);
        }
        legs_from(m, DARK, 22, 26, [4, 43, 5]);
    }
}

// Cloud-authored original native ant surfaces, with the existing dynamic eye,
    // jaw, antenna, brow, and tripod joints still owned by the production rig.
pub(super) fn ant(m: &mut Model, name: &str) {
    m.eye_joints(HEAD, 42, 6);
    m.jaw([0, 32, 36]);
    for (s, crest) in EARS {
        m.hinge(crest, [s * 6, 47, 25]);
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 11, 50, 42]);
    }
    super::super::starter_sculpts::append(m, name);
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
