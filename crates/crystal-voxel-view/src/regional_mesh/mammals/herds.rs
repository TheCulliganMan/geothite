//! Hooves, crests and antlers above the prairie and marsh.

use bevy::prelude::{Quat, Vec3};

use super::super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, RIGHT_CREST, WHITE};
use super::LEGS;

mod babehemoth;
pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "sodcalf" => bison(m, 0),
        "rumblehide" => bison(m, 1),
        "thundraze" => bison(m, 2),
        "babehemoth" => babehemoth::sculpt(m),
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
    if stage == 0 {
        // The authored calf muzzle tapers upward at its rear. Place the
        // moving jaw joint inside that cheek rather than in the gap below
        // it, and give its existing chin a real overlapping rear root.
        // The lip stays at the authored neutral position while the root
        // remains within the parent muzzle through the full jaw swing.
        let jaw = m.jaw([0, 60, fore + 27]);
        m.ball(jaw, hide, [0, 56, fore + 30], [9, 8, 10]);
    }
    m.pair(HEAD, INK, [5, 61, fore + 40], [3, 2, 2]);
    let (lid, _) = m.eye_joints(HEAD, 74, 5);
    m.pair(lid, WHITE, [13, 74, fore + 27], [5, 6, 5]);
    m.eyes(HEAD, [0, 74, fore + 30], 13, 5);
    for s in [-1, 1] {
        m.brow(
            [s * 13, 80, fore + 26],
            if stage == 0 { DARK } else { LIGHT },
            [7, 2, 4],
            s * 10,
        );
    }
}

fn deer(m: &mut Model, adult: bool) {
    let back = if adult { -34 } else { -23 };
    m.brush([0, 49, back - 6]);
    // Both stages share the four actual authored cervid ankles. The
    // default half-width pivot would otherwise follow Shedstag's detached
    // antler span and place the hock rotation forward of the real hoof.
    for (side, front, hind) in LEGS {
        m.hinge(front, [side * 15, 12, 16]);
        m.hinge(hind, [side * 15, 12, back - 4]);
    }
    if adult {
        // The spectral tethers share HEAD, the parent of both crest joints.
        // Place each antler's actual root at its existing distinct beam base,
        // so crest movement cannot leave the tether dangling in space.
        m.hinge(crate::regional_species::CREST, [-28, 41, 21]);
        m.hinge(crate::regional_species::RIGHT_CREST, [28, 41, 21]);
    } else {
        // These are the actual large leaf-ear roots, not bounds-derived
        // antlers. The native listening gesture now moves both fawn ears.
        m.hinge(CREST, [-8, 79, 35]);
        m.hinge(RIGHT_CREST, [8, 79, 35]);
    }
    super::deer_authored::append(m, if adult { "shedstag" } else { "velvawn" });
    // A whitetail has lateral, expressive eyes. Rotate actual animated
    // eye geometry on the cheek to preserve blink/pupil ownership while
    // making its gaze readable in the native side-on battle camera.
    for side in [-1, 1] {
        let x = side * if adult { 14 } else { 15 };
        let y = if adult { 77 } else { 78 };
        let z = 46;
        let start = m.mesh.positions.len();
        m.eye(HEAD, [x,y,z], if adult { 6 } else { 7 });
        let center = Vec3::new(x as f32,y as f32,z as f32);
        let turn = Quat::from_rotation_y(side as f32 * 0.76);
        for (p,n) in m.mesh.positions[start..].iter_mut().zip(&mut m.mesh.normals[start..]) {
            *p=(center+turn*(Vec3::from_array(*p)-center)).to_array();
            *n=(turn*Vec3::from_array(*n)).to_array();
        }
    }
    m.hinge(HEAD,[0,76,36]);
    super::nose(m, [69, if adult { 64 } else { 62 }], if adult { 5 } else { 6 });
    super::chin(m, WHITE, [65, if adult { 61 } else { 59 }], 8);
}
