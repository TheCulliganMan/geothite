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

#[path = "crook_sculpt.rs"]
mod crook_sculpt;

fn marten(m: &mut Model, adult: bool) {
    let gap = if adult { 37 } else { 24 };
    let neck = if adult { 38 } else { 49 };
    let face = if adult { DARK } else { LIGHT };
    let name = if adult { "crookveil" } else { "crookit" };
    // The original fork-tail root, native gaze, nose, jaw, and whiskers
    // remain exactly where the live animation expects them. The continuous
    // torso, pointed mature crests, cheek, four paws and forked brush are
    // original evaluated and editable Blender anatomy.
    m.brush([0, 41, -gap + 8]);
    crook_sculpt::append(m, name);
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
        m.brow(
            [s * 15, 73, gap + 37],
            DARK,
            [9, 3, 5],
            s * if adult { 18 } else { 4 },
        );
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
    let start = m.mesh.positions.len();
    m.pair(lid, WHITE, [13, y + 2, z + 18], [6, 7, 5]);
    m.eyes(HEAD, [0, y + 2, z + 21], 13, 6);
    if stage == 2 {
        // Mature wolf gaze hugs the outer angular cheek and reads from
        // the side. Retain the exact eye line, native blink tracks and
        // pupils instead of replacing them with static painted eyes.
        for (p, n) in m.mesh.positions[start..].iter_mut().zip(&mut m.mesh.normals[start..]) {
            let v = Vec3::from_array(*p);
            let side = v.x.signum();
            let pivot = Vec3::new(side * 13., (y + 2) as f32, (z + 18) as f32);
            let d = v - pivot;
            let (sn, cs) = (side * 0.38).sin_cos();
            let depth = d.z * 0.68;
            let slope = side * 0.23;
            *p = (pivot + Vec3::new(cs*d.x + sn*depth + side*2.3,
                d.y*0.70 + slope*d.x, -sn*d.x + cs*depth - 0.2)).to_array();
            let normal = Vec3::new(n[0]-slope*n[1]/0.70,n[1]/0.70,n[2]/0.68);
            *n = Vec3::new(cs*normal.x+sn*normal.z,normal.y,-sn*normal.x+cs*normal.z)
                .normalize().to_array();
        }
    }
    for s in [-1, 1] {
        m.brow(
            [s * 13, y + 10, z + 17],
            DARK,
            [8, 3, 4],
            s * if stage == 0 { 4 } else { 20 },
        );
    }
    super::nose(m, [y - 6, z + 30 + stage * 3], 6);
    let jaw = m.jaw([0, y - 11, z + 16]);
    m.ball(jaw, INK, [0, y - 12, z + 25 + stage * 3], [10, 3, 4]);
    m.ball(jaw, WHITE, [0, y - 16, z + 19 + stage * 3], [12, 4, 9]);
}

fn copper_wolf(m: &mut Model) {
    // Raised wolf skull, deep upright chest and huge connected ore paws
    // follow the accepted rounded float-copper V4 anatomy. Keep the same
    // native joints/clips, re-seat their hinges at the newly sculpted roots.
    m.brush([0, 63, -39]);
    for s in [-1, 1] {
        let crest = if s < 0 {
            super::super::CREST
        } else {
            super::super::RIGHT_CREST
        };
        m.hinge(crest, [s * 15, 96, 51]);
    }
    super::super::starter_sculpts::append(m, "verdigrim");
    let (lid, _) = m.eye_joints(HEAD, 94, 6);
    m.pair(lid, WHITE, [18, 94, 72], [5, 4, 3]);
    m.eyes(HEAD, [0, 94, 74], 18, 6);
    for s in [-1, 1] {
        m.brow([s * 18, 100, 73], LIGHT, [10, 3, 5], s * 23);
    }
    super::nose(m, [84, 97], 8);
    // The new closed lower jaw in the authored mesh uses this existing
    // live owner, rather than separate generic mouth/jaw ovals.
    m.jaw([0, 78, 72]);
}

fn porcupine(m: &mut Model, adult: bool) {
    let coat = if adult { DARK } else { LIGHT };
    let tip = if adult { LIGHT } else { WHITE };
    // Original broad keratin brace quills and thick brush-bound bark
    // paddle are now actual closed authored anatomy. Existing native
    // four-foot gait and animated tail and face remain intact.
    m.brush([0, 36, -31]);
    super::super::starter_sculpts::append(m, if adult { "latchquill" } else { "bristub" });
    if adult {
        super::glare(m, [13, 44, 56], 6, DARK);
    } else {
        m.eyes(HEAD, [0, 44, 57], 12, 6);
    }
    super::nose(m, [38, 67], 5);
    super::chin(m, coat, [31, 67], 10);
    m.pair(HEAD, tip, [3, 28, 65], [2, 4, 2]);
    super::whiskers(m, coat, [10, 35, 62], 14);
    for s in [-1, 1] {
        m.tilt(HEAD, WHITE, [s * 13, 44, 55], [6, 5, 4], [0, s * 12, s * 21]);
    }
}
