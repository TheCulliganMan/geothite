//! Original Blender Lake Superior agate forms. Keep the actual native eye,
//! gaze, jaw and final visor articulation over the independently authored
//! mineral anatomy; all source palette roles are unchanged.
use super::{HEAD, INK, Model, WHITE};
use bevy::prelude::Vec3;
#[path = "agate_sculpt.rs"]
mod agate_sculpt;

pub(super) fn agate(m: &mut Model, name: &str) {
    agate_sculpt::append(m, name);
    if name == "fortigard" {
        super::visor(m, 88, 20, 8);
        return;
    }
    let long = name == "bandrake";
    let z = if long { 33 } else { 0 };
    let (lid, _) = m.eye_joints(HEAD, 51, 6);
    if long {
        m.pair(lid, WHITE, [12, 51, z + 26], [8, 8, 4]);
    } else {
        // The two pale enamel eye windows follow the stone curvature,
        // rather than sitting like paired protruding white beads. Keep
        // the actual pupil/iris rig center and its native blink motion.
        for side in [-1, 1] {
            m.tilt(lid, WHITE, [side * 11, 51, 26], [7, 8, 3], [0, side * 16, 0]);
        }
    }
    m.eyes(HEAD, [0, 51, z + 29], 11, 5);
    let jaw = m.jaw([0, 43, z + 20]);
    let ink = m.pigment(INK);
    m.surface(jaw, "smirk", [10, 18], |i, a| {
        let t = i as f32 / 9. - 1.;
        let r = (1. - t * t).sqrt();
        let (front, y) = a.sin_cos();
        let bend = if long { -1.6 * t } else { 3.4 * t * t };
        let p = Vec3::new(
            10. * t,
            41. + bend - 1.45 * y * r,
            z as f32 + 29.6 - 1.8 * t * t + 1.9 * front * r,
        );
        (p, ink)
    });
    m.pair(HEAD, WHITE, [20, 44, z + 23], [3, 1, 2]);
}
