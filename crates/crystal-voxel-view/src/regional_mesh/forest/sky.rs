//! Northern lights, inversion layers and the split current.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::botany;
use super::{BODY, CREST, DARK, HEAD, LIGHT, Model, SIDES, WHITE};

pub(super) fn star(m: &mut Model, name: &str) {
    super::super::starter_sculpts::append(m, name);
    m.eyes(HEAD, [0, 68, 21], 8, 5);
    for (s, arm, tip, _, _) in SIDES {
        m.hinge(arm, [s * 11, 65, -4]);
        m.hinge(tip, [s * 30, 60, -9]);
    }
}

pub(super) fn mirage(m: &mut Model, name: &str) {
    if name == "kettlurk" {
        kettlurk(m);
        return;
    }
    let upper = name == "inverveil";
    m.eye_joints(HEAD, 78, 5);
    if upper {
        for (s, arm, tip, _, _) in SIDES {
            let brow = if s < 0 {
                crate::regional_species::LEFT_BROW
            } else {
                crate::regional_species::RIGHT_BROW
            };
            m.hinge(brow, [s*11, 84, 13]);
            m.hinge(arm, [s*12, 20, -3]);
            m.hinge(tip, [s*34, 21, 2]);
        }
    }
    super::super::starter_sculpts::append(m, name);
}

/// Devil's Kettle guardian, two genuinely interlaced currents. A narrow
/// angular water-gargoyle face, broad planted feet and webbed hands replace
/// the generic mirage head and soft tapered paddles.
fn kettlurk(m: &mut Model) {
    // A massive sculpted current guardian, not a thin upright mascot.
    // Preserve the existing live shoulder, ear-blade, hand and foot rigs.
    for (s, arm, tip, crest, foot) in SIDES {
        m.hinge(crest, [s * 8, 97, 4]);
        m.hinge(arm, [s * 16, 71, 0]);
        m.hinge(tip, [s * 37, 43, 10]);
        m.hinge(foot, [s * 12, 18, 0]);
    }
    super::super::starter_sculpts::append(m, "kettlurk");
    // The reference is a narrow spectral stare, not a pair of spherical
    // white mascot eyes. Keep the existing eye owner/height and full
    // blink/pupil track, shaping just this species' eye mesh.
    let first = m.mesh.positions.len();
    m.eyes(HEAD, [0, 91, 22], 7, 3);
    for (position, normal) in m.mesh.positions[first..]
        .iter_mut()
        .zip(&mut m.mesh.normals[first..])
    {
        let side = position[0].signum();
        let x = position[0] - side * 7.;
        position[1] = 91. + 0.53 * (position[1] - 91.) + x * side * 0.26;
        position[2] = 22. + 0.48 * (position[2] - 22.);
        let n = Vec3::from_array(*normal);
        *normal = Vec3::new(n.x - side * 0.26 * n.y / 0.53, n.y / 0.53, n.z / 0.48)
            .normalize_or(Vec3::Y)
            .to_array();
    }
    for s in [-1, 1] {
        m.brow([s * 7, 93, 22], DARK, [5, 1, 2], s * 26);
    }
}

#[cfg(test)]
mod kettlurk_shape_tests {
    use super::*;
    use crate::regional_mesh::Gaze;

    #[test]
    fn kettlurk_has_two_swept_horns_webbed_hands_and_a_real_torso_opening() {
        let mut m = Model::new(
            [[255; 3], [68, 185, 253], [45, 44, 139], [0; 3]],
            Gaze::for_species("kettlurk"),
        );
        mirage(&mut m, "kettlurk");
        for label in [
            "swept horn",
            "webbed palm",
            "braced water foot",
            "interwoven current",
        ] {
            assert_eq!(
                m.parts
                    .iter()
                    .filter(|p| p.name.contains(&format!("/{label}-")))
                    .count(),
                2
            );
        }
        for part in m
            .parts
            .iter()
            .filter(|p| p.name.contains("/interwoven current-"))
        {
            let center_range = m.mesh.positions[part.vertices.clone()]
                .iter()
                .filter(|p| (40.0..50.0).contains(&p[1]))
                .collect::<Vec<_>>();
            assert!(!center_range.is_empty());
            assert!(center_range.iter().all(|p| p[0].abs() > 6.));
        }
        assert_eq!(m.eyes.len(), 1);
        assert_eq!(m.eyes[0].parent, HEAD);
        assert_eq!(m.eyes[0].height, 91.);
        let eye = m
            .mesh
            .positions
            .iter()
            .zip(&m.owners)
            .filter(|(_, owner)| **owner >= crate::regional_species::EYES)
            .map(|(p, _)| *p)
            .collect::<Vec<_>>();
        assert!(!eye.is_empty());
        assert!(
            eye.iter().all(|p| (87.0..95.0).contains(&p[1])),
            "spectral slit kept narrow while animated"
        );
        m.finish();
        assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }
}
