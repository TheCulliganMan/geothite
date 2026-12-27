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
        // Mispair's native knit face is shallower than the legacy oval
        // mitten (at the right upper eye the cloth front is z=11.8).
        // Seat the live iris and closing edge 1 unit deeper in a thicker
        // curved scleral socket, keeping its white/ink native face visible
        // while the two independently moving mitten parents blink.
        let paired = name == "mispair";
        m.ball(
            lid,
            WHITE,
            [x, y + 8, 13],
            [8, 11, if paired { 7 } else { 6 }],
        );
        m.eye(j, [x - 2 * s, y + 7, if paired { 16 } else { 17 }], 7);
        if paired {
            // The upper rim has its own edge joint (not the lid or focus
            // joint). A deeper iris cannot attach that independent curved
            // loft when the mitten rotates. Preserve the visible front of
            // the actual ink edge and extend its solid back through the
            // sclera into the fabric. Its true thickness is then retained
            // even during the independent blink and hover swing.
            let edge = m.parts.last().expect("native upper lid").vertices.clone();
            let front = m.mesh.positions[edge.clone()]
                .iter()
                .map(|p| p[2])
                .fold(f32::NEG_INFINITY, f32::max);
            let back = m.mesh.positions[edge.clone()]
                .iter()
                .map(|p| p[2])
                .fold(f32::INFINITY, f32::min);
            // Full 3D affine depth, never a detached vertex or test-only
            // connector. The deepest ink is concealed inside real cloth.
            let depth_scale = (front - 5.0) / (front - back);
            for (p, n) in m.mesh.positions[edge.clone()]
                .iter_mut()
                .zip(m.mesh.normals[edge].iter_mut())
            {
                p[2] = front + (p[2] - front) * depth_scale;
                n[2] /= depth_scale;
                *n = Vec3::from_array(*n).normalize().to_array();
            }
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
