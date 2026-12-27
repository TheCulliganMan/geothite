//! Prairie flowers, forest spirits and the northern lights.

mod botany;
mod crocus_authored;
mod bunjant_sculpt;
mod orchids;
mod sky;

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_TIP, LIGHT, Model, RIGHT, RIGHT_CREST,
    RIGHT_FOOT, RIGHT_TIP, WHITE,
};

const SIDES: [(i32, usize, usize, usize, usize); 2] = [
    (-1, LEFT, LEFT_TIP, CREST, LEFT_FOOT),
    (1, RIGHT, RIGHT_TIP, RIGHT_CREST, RIGHT_FOOT),
];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "pouchid" => super::pouchid::sculpt(m),
        "slipperina" => orchids::slipperina(m),
        "cyprielle" => orchids::cyprielle(m),
        "riceling" | "reedraft" | "zizalith" => rice(m, name),
        "pinit" | "pitchwick" | "pyropine" => pine(m, name),
        "oatlet" | "millimp" | "flourgeist" => mill(m, name),
        "sparkveil" | "aurorill" | "polarisma" => sky::star(m, name),
        "crispip" | "cidermaw" | "bitterry" => fruit(m, name),
        "pasquib" | "thawbonnet" | "vernacape" => crocus(m, name),
        "podlet" | "flossail" | "parafloss" => milkweed(m, name),
        "bunjant" => bunjant_sculpt::sculpt(m),
        "crowscare" => woodsman(m, name),
        "vergloom" => vergloom_authored(m),
        "loomlet" | "inverveil" | "kettlurk" => sky::mirage(m, name),
        "zapsap" | "tapacitor" | "beetynamo" => beet(m, name),
        "burrbud" | "burroot" => acorn(m, name),
        _ => return false,
    }
    true
}

// Cloud-authored original native wild-rice evolution sculptures.
fn rice(m: &mut Model, name: &str) {
    let small = name == "riceling";
    let adult = name == "zizalith";
    m.eye_joints(HEAD, if adult { 50 } else { 42 }, 5);
    m.hinge(CREST, [if small { 5 } else { -5 }, 48, -8]);
    if !small {
        m.hinge(RIGHT_CREST, [5, 48, -8]);
    }
    super::starter_sculpts::append(m, name);
}

fn pine(m: &mut Model, name: &str) {
    let bud = name == "pinit";
    let old = name == "pyropine";
    // Seed cone -> branching living trunk -> asymmetrical resin guardian.
    // Closed resin organs follow their actual branch/crest motion; they
    // are not loose fire props. Keep the original native gaze skeleton.
    m.hinge(CREST, [0, 60, 0]);
    if old {
        m.hinge(RIGHT_CREST, [12, 64, -7]);
    }
    for (s, _, tip, _, _) in SIDES {
        if !bud {
            m.hinge(tip, [s * if old { 54 } else { 42 }, if old { 38 + 8 * s } else { 41 }, 13]);
        }
    }
    super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 41, 6);
    m.pair(lid, WHITE, [11, 41, 23], [7, 7, 5]);
    m.eyes(HEAD, [0, 41, 26], 10, 6);
    if !bud {
        for side in [-1, 1] {
            m.brow(
                [side * 11, 48, 23],
                DARK,
                [9, 3, 5],
                side * if old { 27 } else { 11 },
            );
        }
    }
}

fn mill(m: &mut Model, name: &str) {
    let small = name == "oatlet";
    let ghost = name == "flourgeist";
    // Native grain hull, recessed grinding discs, ghost flour tendrils
    // and original animation ownership, including spinning wrist tips.
    for (s, arm, tip, _, _) in SIDES {
        m.hinge(arm, [s * 8, 37, 2]);
        if !small {
            m.hinge(tip, [s * 26, 51, 0]);
        }
    }
    super::starter_sculpts::append(m, name);
    m.eyes(HEAD, [0, 63, 21], 9, 6);
    botany::mouth(
        m,
        [56, 23],
        [if ghost { 7. } else { 5. }, if small { 2. } else { -0.6 }],
    );
}
fn fruit(m: &mut Model, name: &str) {
    let tree = name == "bitterry";
    let sour = name == "cidermaw";
    if tree {
        m.ball(HEAD, DARK, [0, 30, 1], [35, 19, 27]);
        for [x, y, z] in [
            [0, 80, 0],
            [-21, 61, 0],
            [21, 61, 0],
            [0, 57, 20],
            [0, 56, -19],
        ] {
            let skin = m.pigment(LIGHT);
            let white = m.pigment(WHITE);
            m.surface(CREST, "berry", [28, 16], |row, a| {
                let t = row as f32 / 16.;
                let (f, u) = a.sin_cos();
                let (span, h) = (PI * t).sin_cos();
                let ridge = (5. * a + 0.1 * x as f32).cos();
                let r = span * (20. + 0.86 * ridge);
                let p = Vec3::new(
                    x as f32 + r * u,
                    y as f32 - h * (16. + 11. * span),
                    z as f32 + r * f,
                );
                let shine = (1. - ((t - 0.64) * 8.).powi(2) - ((u + 0.37) * 4.).powi(2)).max(0.);
                (p, skin.lerp(white, 0.94 * shine))
            });
            for s in [-1, 1] {
                botany::blade(
                    m,
                    CREST,
                    DARK,
                    [x, y + 12, z],
                    [x + 13 * s, y + 23, z + 4],
                    [5, 5, 1],
                );
            }
        }
    } else {
        let flesh = m.pigment(LIGHT);
        let white = m.pigment(WHITE);
        m.surface(HEAD, "apple", [56, 32], |row, a| {
            let t = row as f32 / 32.;
            let (f, x) = a.sin_cos();
            let (span, height) = (PI * t).sin_cos();
            let ridge = (5. * a + 0.45).cos();
            let w = span.max(0.).powf(0.76) * (35. + 6. * t + 1.3 * ridge);
            let point = Vec3::new(
                w * x,
                44. - height * (24. + 10. * span + ridge * span),
                0.92 * w * f,
            );
            let glint = (1. - ((t - 0.76) * 8.).powi(2) - ((x + 0.56) * 4.).powi(2)).max(0.);
            let lenticel = (0.5 + 0.5 * (13. * a + 7. * t).cos()).powi(8)
                * (0.5 + 0.5 * (43. * t + a).sin()).powi(6);
            (
                point,
                flesh.lerp(white, (0.85 * glint).max(0.29 * lenticel)),
            )
        });
        m.hinge(CREST, [0, 65, 0]);
        m.hinge(RIGHT_CREST, [0, 66, 0]);
        botany::branch(m, CREST, DARK, [0, 58, 0], [-8, 94, -4], [6, 3, 4]);
        botany::blade(m, CREST, DARK, [0, 66, -1], [-19, 78, -12], [6, 4, 1]);
        // The leaf has its own petiole down into the stem socket.
        m.taper(RIGHT_CREST, DARK, [0, 63, 0], [-3, 84, 0], 4, 3);
        botany::blade(m, RIGHT_CREST, DARK, [-5, 78, 0], [32, 96, 3], [10, 5, 3]);
    }
    let (y, z) = if tree { (31, 26) } else { (48, 34) };
    let (lid, _) = m.eye_joints(HEAD, y, 7);
    if tree || sour {
        for s in [-1, 1] {
            m.tilt(lid, WHITE, [13 * s, y, z - 2], [9, 6, 4], [0, 0, s * 32]);
        }
    }
    m.eyes(HEAD, [0, y, z], 12, 7);
    let jaw = m.jaw([0, y - 7, z - 7]);
    m.ball(jaw, INK, [0, y - 11, z], [if sour { 18 } else { 5 }, 6, 4]);
    m.ball(
        jaw,
        DARK,
        [0, y - 14, z + 3],
        [if sour { 10 } else { 3 }, 2, 2],
    );
    for (s, arm, _, _, foot) in SIDES {
        m.taper(foot, DARK, [s * 12, 23, 1], [s * 20, 7, 9], 8, 6);
        m.tilt(foot, DARK, [s * 21, 8, 9], [11, 8, 16], [0, 25 * s, 0]);
        botany::blade(m, arm, DARK, [s * 14, 42, 2], [s * 53, 21, 10], [12, 9, 5]);
        if tree {
            for i in [-1, 1] {
                botany::blade(
                    m,
                    arm,
                    DARK,
                    [0, 51, 10 * i],
                    [s * 47, 31, 32 * i],
                    [10, 8, 5 * i],
                );
            }
        }
        if sour {
            m.brow([s * 13, y + 8, z - 4], DARK, [9, 3, 4], s * 24);
            // Fermentation freckles lie within the inflated cheek.
            let fruit = m.pigment(LIGHT);
            let fizz = m.pigment(DARK);
            let white = m.pigment(WHITE);
            m.surface(arm, "cider", [36, 24], |row, a| {
                let t = row as f32 / 24.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.).sqrt();
                let point = Vec3::new(
                    s as f32 * 34. + 16. * x * span,
                    20. + 39. * t,
                    17. + 16. * f * span,
                );
                let bubble = (0.5 + 0.5 * (7. * a + 3. * t).cos()).powi(4)
                    * (0.5 + 0.5 * (25. * t).sin()).powi(3);
                (
                    point,
                    fruit
                        .lerp(fizz, 0.26 + 0.7 * bubble)
                        .lerp(white, 0.35 * bubble),
                )
            });
            m.taper(
                HEAD,
                WHITE,
                [s * 9, y - 7, z + 2],
                [s * 8, y - 16, z + 5],
                4,
                0,
            );
        }
    }
}

fn crocus(m: &mut Model, name: &str) {
    crocus_authored::append(m, name);
    // The native sprite has a black seed-core with two glowing white eye
    // marks, not an invented human face. Keep the existing animated gaze.
    let (_, gaze) = m.eye_joints(HEAD, 60, 6);
    let spacing = if name == "pasquib" { 7 } else { 9 };
    let height = if name == "vernacape" { 7 } else { 6 };
    for (side, _, _, _, _) in SIDES {
        if name == "vernacape" {
            m.tilt(gaze, WHITE, [side * spacing, 60, 20], [3, height, 3], [0, 0, side * 13]);
        } else {
            m.ball(gaze, WHITE, [side * spacing, 60, 20], [3, height, 3]);
        }
    }
}

fn milkweed(m: &mut Model, name: &str) {
    let pod = name == "podlet";
    let mature = name == "parafloss";
    // Native original split sticky pod, triangular floss sail and mature
    // three-lobed canopy authored as continuous closed surfaces. The two
    // crest owners still flex at the living stalk/valve roots.
    for (side, arm, tip, crest, _) in SIDES {
        if pod {
            m.hinge(crest, [side * 7, 16, -2]);
            m.hinge(arm, [side * 4, 23, -2]);
        } else {
            m.hinge(crest, [side * 3, 58, 0]);
            m.hinge(arm, [side * 7, 35, 0]);
            if mature {
                m.hinge(tip, [side * 34, 23, 7]);
            }
        }
    }
    super::starter_sculpts::append(m, name);
    // Native blink/gaze, lip shape and animation are unchanged; do not bake
    // a second texture eye onto the Blender face.
    m.eyes(HEAD, [0, 32, 17], 8, 5);
    botany::mouth(m, [25, 18], [4.5, if pod { 1.2 } else { 2.6 }]);
}

fn vergloom_authored(m: &mut Model) {
    super::starter_sculpts::append(m, "vergloom");
    m.eyes(HEAD, [0, 74, 20], 9, 5);
    for (s, arm, tip, _, _) in SIDES {
        m.hinge(arm, [s * 23, 54, 1]);
        m.hinge(tip, [s * 43, 37, 10]);
        m.brow([s * 10, 81, 17], DARK, [8, 3, 5], s * 29);
    }
}

fn woodsman(m: &mut Model, name: &str) {
    let straw = name == "crowscare";
    let moss = name == "vergloom";
    let w = if straw { 14 } else { 29 };
    let bark = m.pigment(DARK);
    let leaf = m.pigment(LIGHT);
    m.surface(BODY, "mantle", [44, 26], |row, a| {
        let t = row as f32 / 26.;
        let (f, x) = a.sin_cos();
        let ridge = (12. * a + 2. * (6. * t).sin()).cos();
        let width = (PI * t).sin().max(0.).powf(0.46) * (w as f32 + 2. * ridge + 7. * t);
        let point = Vec3::new(width * x, 11. + 58. * t, width * f);
        let marking = if straw || moss {
            0.12 * (1. + ridge)
        } else {
            0.27 + 0.27 * (8. * a).sin() * (19. * t).sin()
        };
        (point, bark.lerp(leaf, marking))
    });
    m.ball(
        HEAD,
        if moss { DARK } else { LIGHT },
        [0, 72, 1],
        [21, 22, 20],
    );
    m.eyes(HEAD, [0, 74, 20], 9, 5);
    for (s, arm, tip, crest, foot) in SIDES {
        m.hinge(arm, [s * (w - 6), 54, 1]);
        m.hinge(tip, [s * (w + 14), 37, 10]);
        m.brow(
            [s * 10, 81, 17],
            if straw { INK } else { DARK },
            [8, 3, 5],
            s * if straw { 18 } else { 29 },
        );
        if straw {
            for i in 0..3 {
                m.leaf(
                    HEAD,
                    LIGHT,
                    [s * 6, 62, 4 * i],
                    [s * (27 + i * 3), 58 - i * 3, 5 * i],
                    4,
                    3,
                );
            }
        }
        if moss {
            // Frame the eyes with uneven locks. The tips reach past the
            // beard but the strand stays at the temple when the head dips.
            botany::blade(
                m,
                crest,
                LIGHT,
                [s * 13, 92, 2],
                [s * 26, 45 + s * 16, 27],
                [6, 5, 5],
            );
        }
        let hip = if straw {
            [s * 5, 49, 0]
        } else {
            [s * w / 2, 32, 0]
        };
        m.taper(foot, DARK, hip, [s * (w - 4), 5, 4], w / 3, w / 2);
        m.ball(foot, LIGHT, [s * (w - 4), 6, 9], [w / 2, 6, 16]);
        botany::branch(
            m,
            arm,
            DARK,
            [s * (w - 5), 56, 1],
            [s * (w + 16), 37, 10],
            [w / 2, w / 3, 6],
        );
        if straw {
            // A binding of straw around the wrist overlaps the swinging palm.
            m.taper(arm, LIGHT, [s * 27, 40, 9], [s * 33, 31, 13], 5, 6);
            m.taper(tip, LIGHT, [s * 27, 40, 9], [s * 32, 32, 12], 4, 5);
        }
        m.ball(tip, LIGHT, [s * (w + 18), 32, 12], [w / 2, w / 2, w / 2]);
        for i in -1..=1 {
            botany::branch(
                m,
                tip,
                DARK,
                [s * (w + 18 + i * 5), 33, 14],
                [s * (w + 21 + i * 8), 12 + 5 * i * i, 23],
                [5, 1, 6],
            );
            if !straw {
                botany::blade(
                    m,
                    crest,
                    if moss { LIGHT } else { DARK },
                    [s * (20 + 5 * i), 87, -2],
                    [s * (28 + 5 * i), if moss { 25 } else { 49 }, 18],
                    [9, 8, 4],
                );
                botany::blade(
                    m,
                    crest,
                    LIGHT,
                    [s * (11 + 6 * i), 88, -3],
                    [
                        s * (18 + 9 * i),
                        if moss { 10 + s * 4 + 3 * i } else { 33 + i * 6 },
                        -32,
                    ],
                    [12, 11, -9],
                );
            }
        }
        if !straw {
            for i in -2..=2 {
                m.leaf(
                    arm,
                    LIGHT,
                    [s * (w - 4), 69, 7 * i],
                    [s * (w + 17), if moss { 19 } else { 40 }, 10 * i],
                    9,
                    7,
                );
            }
        }
    }
    if straw {
        // The crow shadow perches on the straw head, folded flight
        // feathers reaching back from the brim on one side.
        m.tilt(CREST, INK, [13, 94, -8], [13, 10, 16], [-14, 15, 20]);
        m.taper(CREST, INK, [6, 96, -5], [-17, 94, 5], 7, 0);
        m.ball(CREST, WHITE, [6, 98, 1], [2; 3]);
        for i in 0..4 {
            botany::blade(
                m,
                CREST,
                INK,
                [9, 91, -7],
                [33 + i * 6, 124 - i * 6, -18],
                [7, 5, -3],
            );
        }
        m.tilt(CREST, LIGHT, [0, 84, 0], [21, 5, 20], [0, 0, -10]);
        m.taper(HEAD, INK, [0, 69, 16], [0, 65, 34], 7, 0);
    } else {
        for side in [-1, 1] {
            m.taper(CREST, DARK, [side * 7, 87, 1], [side * 17, 112, -10], 7, 2);
            m.taper(
                CREST,
                DARK,
                [side * 12, 98, -4],
                [side * 29, 108, -11],
                5,
                1,
            );
        }
        for i in -2..=2 {
            m.leaf(
                CREST,
                LIGHT,
                [i * 8, 71, -9],
                [i * 10, 106 - i * i * 3, 0],
                8,
                11,
            );
            m.leaf(
                HEAD,
                DARK,
                [i * 5, 68, 14],
                [i * 9, 33 + i * i * 3, 28],
                8,
                9,
            );
        }
    }
}

// Original cloud-authored beet sculptures use native gaze and skeletal clips.
fn beet(m: &mut Model, name: &str) {
    if name == "beetynamo" {
        m.eye_joints(HEAD, 65, 4);
    } else {
        m.eye_joints(HEAD, 43, 6);
    }
    super::starter_sculpts::append(m, name);
}

// Original cloud-authored oak evolution surfaces, native gaze and gait.
fn acorn(m: &mut Model, name: &str) {
    m.eye_joints(HEAD, 46, 5);
    super::starter_sculpts::append(m, name);
}
