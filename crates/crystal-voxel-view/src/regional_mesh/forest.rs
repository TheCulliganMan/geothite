//! Prairie flowers, forest spirits and the northern lights.

mod botany;
mod crocus_authored;
mod bunjant_sculpt;
mod orchids;
mod sky;
mod crowscare_sculpt;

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
    if name == "crowscare" {
        crowscare_sculpt::sculpt(m);
        return true;
    }
    match name {
        "pouchid" => super::pouchid::sculpt(m),
        "slipperina" => orchids::slipperina(m),
        "cyprielle" => orchids::cyprielle(m),
        "riceling" | "reedraft" | "zizalith" => rice(m, name),
        "pinit" | "pitchwick" | "pyropine" => pine(m, name),
        "oatlet" | "millimp" | "flourgeist" => mill(m, name),
        "sparkveil" | "aurorill" | "polarisma" => sky::star(m, name),
        "crispip" | "cidermaw" => apple(m, name),
        "bitterry" => fruit(m, name),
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
    let start=m.mesh.positions.len();
    let (lid, _) = m.eye_joints(HEAD, 41, 6);
    m.pair(lid, WHITE, [11, 41, 23], [7, 7, 5]);
    m.eyes(HEAD, [0, 41, 26], 10, 6);
    if name=="pitchwick" {
        // The sapling's sprite has a focused narrow eye under its
        // diagonal pine-needle brow. Compress and shear the original
        // dynamic eye meshes together; retain exact gaze joints/height.
        for (p,n) in m.mesh.positions[start..].iter_mut()
            .zip(m.mesh.normals[start..].iter_mut()) {
            let side=p[0].signum();
            let x=p[0]-10.*side;
            p[1]=41.+(p[1]-41.)*0.70+side*x*0.20;
            *n=Vec3::new(n[0]-side*0.20*n[1]/0.70,n[1]/0.70,n[2]).normalize().to_array();
        }
    }
    if !bud {
        for side in [-1, 1] {
            m.brow(
                [side * 11, 48, 23],
                DARK,
                [9, 3, 5],
                side * if old { 27 } else { 22 },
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
    let eye_start=m.mesh.positions.len();
    m.eyes(HEAD, [0, 63, 21], 9, 6);
    if ghost {
        // The wispy spirit has the original small focused black eyes,
        // not the grain imp's generic round gaze. Deform all dynamic
        // eye surfaces together and keep the original joint envelope.
        for (p,n) in m.mesh.positions[eye_start..].iter_mut()
            .zip(m.mesh.normals[eye_start..].iter_mut()) {
            let side=p[0].signum();
            let x=p[0]-9.*side;
            p[1]=63.+(p[1]-63.)*0.76+side*x*0.18;
            *n=Vec3::new(n[0]-side*0.18*n[1]/0.76,n[1]/0.76,n[2]).normalize().to_array();
        }
    }
    botany::mouth(
        m,
        [56, 23],
        [if ghost { 4.5 } else { 5. }, if small || ghost { 2. } else { -0.6 }],
    );
}
fn apple(m: &mut Model, name: &str) {
    let sour = name == "cidermaw";
    // Original five-lobed ripe pome and veined apple leaves, with real
    // petioles at native hinges; Cidermaw retains the two inflated sour
    // cheeks and the original articulated face/jaw and fangs.
    m.hinge(CREST, [0, 65, 0]);
    m.hinge(RIGHT_CREST, [0, 66, 0]);
    for (s, arm, _, _, _) in SIDES {
        m.hinge(arm, [s * 14, 42, 2]);
    }
    super::starter_sculpts::append(m, name);
    let (y, z) = (48, 34);
    let (lid, _) = m.eye_joints(HEAD, y, 7);
    if sour {
        for s in [-1, 1] {
            m.tilt(lid, WHITE, [13 * s, y, z - 2], [9, 6, 4], [0, 0, s * 32]);
        }
    }
    m.eyes(HEAD, [0, y, z], 12, 7);
    let jaw = m.jaw([0, y - 7, z - 7]);
    m.ball(jaw, INK, [0, y - 11, z], [if sour { 18 } else { 5 }, 6, 4]);
    m.ball(jaw, DARK, [0, y - 14, z + 3], [if sour { 10 } else { 3 }, 2, 2]);
    if sour {
        for s in [-1, 1] {
            m.brow([s * 13, y + 8, z - 4], DARK, [9, 3, 4], s * 24);
            m.taper(HEAD, WHITE, [s * 9, y - 7, z + 2], [s * 8, y - 16, z + 5], 4, 0);
        }
    }
}
fn fruit(m: &mut Model, name: &str) {
    m.eye_joints(HEAD, 31, 7);
    m.jaw([0, 24, 19]);
    super::starter_sculpts::append(m, name);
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
    if mature {
        // Original Parafloss has two dark-rimmed white almond eyes on
        // the actual front pendant. The old eye sat inside the new sculpt;
        // fit it to the forward cheek, retaining the animated native joints.
        let (lid, _) = m.eye_joints(HEAD,32,6);
        m.pair(lid, WHITE, [9,32,21], [6,7,4]);
        m.eyes(HEAD,[0,32,24],9,6);
        for side in [-1,1] {
            m.brow([side*9,39,20],DARK,[6,2,3],side*18);
        }
        botany::mouth(m,[24,22],[4.5,2.6]);
    } else {
        m.eyes(HEAD, [0, 32, 17], 8, 5);
        botany::mouth(m, [25, 18], [4.5, if pod { 1.2 } else { 2.6 }]);
    }
}

fn vergloom_authored(m: &mut Model) {
    super::starter_sculpts::append(m, "vergloom");
    // Original F048 has two tiny white points in a black, moss-hidden
    // aperture, not bright round green human-like irises. Keep native
    // eyelids, focus and gaze timing, but make the iris recede into ink.
    let from = m.mesh.colors.len();
    m.eyes(HEAD, [0, 74, 20], 4, 4);
    for ink in &mut m.mesh.colors[from..] {
        ink[1] *= 0.16;
        ink[2] *= 0.24;
    }
    for (s, arm, tip, _, _) in SIDES {
        m.hinge(arm, [s * 23, 54, 1]);
        m.hinge(tip, [s * 43, 37, 10]);
        m.brow([s * 5, 79, 18], DARK, [4, 1, 2], s * 20);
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
