//! Burrowing mammals of the prairie, peatlands and river bluffs.

use bevy::prelude::Vec3;

use super::super::{BODY, CREST, DARK, HEAD, INK, LEFT, LIGHT, Model, RIGHT, RIGHT_CREST, WHITE};
use super::LEGS;

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "castorock" => fossil(m, false),
        "castoroar" => fossil(m, true),
        "nibbin" => nibbin(m),
        "cacheek" => squirrel(m, false),
        "furrowbank" => squirrel(m, true),
        "flurrit" => hare(m, false),
        "hareskift" => hare(m, true),
        "tactunnel" => mole(m),
        "pendulop" => mouse(m),
        "settkit" => badger(m, 0),
        "braclaw" => badger(m, 1),
        "riftmaul" => badger(m, 2),
        _ => return false,
    }
    true
}

#[path = "beaver_sculpt.rs"]
mod beaver_sculpt;

fn fossil(m: &mut Model, adult: bool) {
    let gap = if adult { 31 } else { 21 };
    let species = if adult { "castoroar" } else { "castorock" };
    // Preserve the original root and motion of the broad stone paddle,
    // plus native eyes, eyebrows, nose and articulated jaw. The actual
    // dorsal armor, incisors, muzzle and all four leg silhouettes now have
    // their own editable Blender anatomy instead of the generic balls.
    m.brush([0, 34, -gap]);
    beaver_sculpt::append(m, species);
    super::glare(m, [12, 59, gap + 33], 5, LIGHT);
    super::nose(m, [53, gap + 44], 7);
    super::chin(m, DARK, [44, gap + 44], 12);
    for s in [-1, 1] {
        m.tilt(
            HEAD,
            DARK,
            [s * 12, 64, gap + 30],
            [9, 3, 6],
            [0, s * 32, s * 22],
        );
    }
}

fn nibbin(m: &mut Model) {
    // Original editable continuous seed-cheek torso, ears, curled striped
    // brush and independent grasping forearms replace the old stacked ovals.
    m.brush([0, 23, -14]);
    m.hinge(LEFT, [-12, 45, 12]);
    m.hinge(RIGHT, [12, 45, 12]);
    super::super::starter_sculpts::append(m, "nibbin");
    // The live native eye, jaw, teeth and whisker functions retain their
    // original source coordinates and motion clip ownership.
    m.eyes(HEAD, [0, 68, 32], 11, 6);
    m.pair(HEAD, WHITE, [2, 54, 34], [2, 5, 2]);
    super::nose(m, [60, 35], 5);
    super::chin(m, WHITE, [53, 34], 9);
    super::whiskers(m, DARK, [16, 57, 29], 18);
    for s in [-1, 1] {
        m.brow([s * 10, 77, 28], DARK, [5, 2, 2], s * 16);
    }
}

fn squirrel(m: &mut Model, adult: bool) {
    let gap = if adult { 30 } else { 20 };
    let species = if adult { "furrowbank" } else { "cacheek" };
    // Cacheek's continuous cache shell has the original pair of ochre
    // disks. Furrowbank substitutes three broad curved armor bands, grounded
    // digging claws and a mature curled brush. All geometry uses the same
    // native body/head/limb/brush joints as the earlier regional rig.
    m.brush([0, 35, -gap - 2]);
    super::super::starter_sculpts::append(m, species);
    super::glare(m, [13, 55, gap + 30], 7, DARK);
    super::nose(m, [47, gap + 36], 5);
    super::chin(m, WHITE, [39, gap + 36], 11);
    super::whiskers(m, DARK, [13, 45, gap + 32], 27);
    m.pair(HEAD, WHITE, [3, 39, gap + 35], [3, 6, 2]);
}

fn hare(m: &mut Model, adult: bool) {
    let length = if adult { 38 } else { 27 };
    m.brush([0, 41, 7 - length]);
    m.eye_joints(HEAD, 45, 5);
    m.jaw([0, 33, length + 19]);
    for (s, joint) in [(-1, CREST), (1, RIGHT_CREST)] {
        m.hinge(joint, [s * 9, 49, length + 4]);
    }
    super::super::starter_sculpts::append(m, if adult { "hareskift" } else { "flurrit" });
}

fn mole(m: &mut Model) {
    super::super::starter_sculpts::append(m, "tactunnel");
    m.brush([0, 47, -40]);
    let start = m.mesh.positions.len();
    super::glare(m, [16, 49, 53], 8, DARK);
    // Keep the exact glare line, moving eye owners and brow hinges.
    // Deflate only the visible orbital surface and wrap the outer eye
    // corner into the cheek, retaining the original mole's alert eyes.
    for (p,n) in m.mesh.positions[start..].iter_mut().zip(&mut m.mesh.normals[start..]) {
        let point=Vec3::from_array(*p);
        let side=point.x.signum();
        let origin=Vec3::new(side*16.,49.,53.);
        let d=point-origin;
        let (sn,cs)=(side*0.16).sin_cos();
        let z=d.z*0.73;
        *p=(origin+Vec3::new(cs*d.x+sn*z,d.y,-sn*d.x+cs*z)).to_array();
        let normal=Vec3::new(n[0],n[1],n[2]/0.73);
        *n=Vec3::new(cs*normal.x+sn*normal.z,normal.y,-sn*normal.x+cs*normal.z).normalize().to_array();
    }
    super::chin(m, INK, [25, 68], 11);
}

fn mouse(m: &mut Model) {
    // The full original pendulum return and faceted weight swing on
    // the same native RIGHT owner. Real seed-stone strata, ear folds,
    // and leaping feet remain in the authored skin.
    m.tail_pivots([0, 30, -29], [36, 80, 41]);
    super::super::starter_sculpts::append(m, "pendulop");
    super::glare(m, [11, 41, 43], 6, DARK);
    super::nose(m, [35, 56], 5);
    super::chin(m, LIGHT, [27, 56], 10);
    super::whiskers(m, LIGHT, [12, 32, 51], 18);
    m.pair(HEAD, LIGHT, [13, 47, 41], [6, 2, 3]);
}
fn badger(m: &mut Model, stage: i32) {
    let gap = 22 + stage * 6;
    let name = ["settkit", "braclaw", "riftmaul"][stage as usize];
    // Closed original white/navy blaze face, curved orange shoulder
    // force ridges, low bracing hips, broad flattened forepaws and huge
    // individual claws now use authored mesh, not stacked oval blocks.
    // Native animated gaze, nose/jaw, whiskers and tail/foot owners remain.
    m.brush([0, 33, -gap]);
    super::super::starter_sculpts::append(m, name);
    for s in [-1, 1] {
        let first=m.mesh.positions.len();
        m.eye(HEAD, [s * 12, 49, gap + 42], 5);
        if stage==1 {
            let origin=Vec3::new((s*12) as f32,49.,(gap+42) as f32);
            let (sn,cs)=(s as f32*0.23).sin_cos();
            let slope=s as f32*0.18;
            for (p,n) in m.mesh.positions[first..].iter_mut().zip(&mut m.mesh.normals[first..]) {
                let d=Vec3::from_array(*p)-origin;
                let z=d.z*0.72;
                *p=(origin+Vec3::new(cs*d.x+sn*z,d.y*0.83+slope*d.x,-sn*d.x+cs*z-0.35)).to_array();
                let normal=Vec3::new(n[0]-slope*n[1]/0.83,n[1]/0.83,n[2]/0.72);
                *n=Vec3::new(cs*normal.x+sn*normal.z,normal.y,-sn*normal.x+cs*normal.z).normalize().to_array();
            }
        }
    }
    super::nose(m, [39, gap + 48], 7);
    super::chin(m, WHITE, [30, gap + 47], 13);
    super::whiskers(m, DARK, [15, 37, gap + 41], 17);
}
