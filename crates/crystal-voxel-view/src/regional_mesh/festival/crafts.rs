//! Garments, curled reminder sheets and carved butter.

mod paper_family;
use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LEFT_FOOT, LIGHT, Model, SIDES, WHITE};

#[path = "mittens_sculpt.rs"]
mod mittens_sculpt;

pub(super) fn mittens(m: &mut Model, name: &str) {
    let shawl = name == "shawlter";
    let single = name == "mitwist";
    // Original editable textile anatomy, with the same independent native
    // thumb pivots and one animated eye per mitten. The final shawl contains
    // only its sewn fold, never an extra face.
    mittens_sculpt::append(m, name);
    for (s, arm, tip, _) in SIDES {
        if single && s > 0 {
            continue;
        }
        let j = if single { HEAD } else { arm };
        let x = if single {
            0
        } else {
            s * if shawl { 33 } else { 26 }
        };
        let y = if shawl { 72 - 7 * s } else { 48 - s * 6 };
        if !single {
            m.hinge(tip, [x + 13 * s, y - 7, 3]);
        }
        let (lid, _) = m.eye_joints(j, y + 7, 7);
        m.ball(lid, WHITE, [x, y + 8, 13], [8, 11, 6]);
        m.eye(j, [x - 2 * s, y + 7, 17], 7);
    }
    if name == "mispair" {
        // The approved original portrait shows joined mitten cuffs. The
        // two authored mitten bodies leave a genuine 11.38-unit air gap
        // between their inner edges; build the missing curved knit cord.
        // Both sewn ends are deeply seated in the cuff cloth, not in the
        // faces. The native skin binds this continuous cord to BOTH arms.
        m.taper(BODY, INK, [-23, 29, -1], [23, 17, -1], 2, 2);
        let tether = m.parts.last_mut().expect("knit tether");
        tether.name = format!("{BODY}/knit tether");
        for (p, n) in m.mesh.positions[tether.vertices.clone()]
            .iter_mut()
            .zip(m.mesh.normals[tether.vertices.clone()].iter_mut())
        {
            let u = (p[0] / 23.).clamp(-1., 1.);
            p[1] -= 3.1 * (1. - u * u);
            // Inverse transpose of the sagged longitudinal deformation.
            n[0] -= n[1] * 6.2 * u / 23.;
            *n = Vec3::from_array(*n).normalize().to_array();
        }
    }
}

pub(super) fn paper(m: &mut Model, name: &str) {
    paper_family::sculpt(m, name);
}

pub(super) fn butter(m: &mut Model, name: &str) {
    m.eye_joints(HEAD, 60, 5);
    m.jaw([0, 52, 22]); // original festival::smile helper pivot
    super::super::starter_sculpts::append(m, name);
}
