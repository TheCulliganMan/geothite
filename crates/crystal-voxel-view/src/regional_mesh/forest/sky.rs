//! Northern lights, inversion layers and the split current.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::botany;
use super::{BODY, CREST, DARK, HEAD, LIGHT, Model, SIDES, WHITE};

pub(super) fn star(m: &mut Model, name: &str) {
    let stage = match name {
        "sparkveil" => 0,
        "aurorill" => 1,
        _ => 2,
    };
    let light = m.pigment(LIGHT);
    let dark = m.pigment(DARK);
    let white = m.pigment(WHITE);
    // One continuous five-point star. Keep a deep central lens, with
    // tapering points and a fine band of light along the edge.
    m.surface(HEAD, "north-star", [80, 24], |row, angle| {
        let t = row as f32 / 24.;
        let (up, x) = angle.sin_cos();
        let (width, back) = (PI * t).sin_cos();
        let spoke = (0.5 - 0.5 * (5. * angle).sin()).powi(4);
        let r = 22. * width + 28. * spoke * width.powi(5);
        let keel = spoke * width.powi(4);
        // Continue the raised rays to the rear pole, leaving the front
        // center clear so the eyes stay visible across the full blink.
        let rays = spoke.powi(2) * if back > 0. { width } else { width.powi(5) };
        let point = Vec3::new(
            r * x,
            68. - r * up,
            6. - back * (16. + 4. * keel + 5. * rays),
        );
        let rim = (1. - 12. * (t - 0.5).abs()).max(0.);
        (
            point,
            light.lerp(white, rim.max(0.55 * keel).max(0.72 * rays) * 0.82),
        )
    });
    m.eyes(HEAD, [0, 68, 21], 8, 5);
    m.leaf(CREST, WHITE, [0, 82, 19], [0, 102, 12], 3, 2);
    for (s, arm, tip, _, _) in SIDES {
        let side = s as f32;
        m.hinge(arm, [s * 11, 65, -4]);
        m.hinge(tip, [s * 30, 60, -9]);
        // The ribbon first doubles back under the star, then fans out.
        m.surface(arm, "streamer", [32, 22], |row, a| {
            let t = row as f32 / 22.;
            let (f, u) = a.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.62);
            let ripple = (7. * u + 3. * t).sin();
            let p = Vec3::new(
                side * 44. * t,
                68. - 12. * t + span * (4. - side * u * 12.),
                -3. - 10. * t + span * (9. * f + 3. * ripple),
            );
            (
                p,
                dark.lerp(light, 0.74 * span * (0.5 + 0.5 * ripple).powi(3)),
            )
        });
        for i in 0..=stage {
            let strand = i as f32;
            m.surface(tip, "aurora", [24, 28], |row, a| {
                let t = row as f32 / 28.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.56);
                let point = Vec3::new(
                    side * (19. + strand * 9. + 19. * t + 11. * (7. * t + strand).sin())
                        - 14. * span * x,
                    65. - t * (40. + 8. * strand + 4. * side),
                    -10. + t * 9. + span * (5. * f + 4. * (7. * x + 4. * t + side).cos()),
                );
                let stripe = (1. - 3. * (x - 0.25 * side).abs()).max(0.);
                let ripple = (0.5 + 0.5 * (13. * x + 6. * t).sin()).powi(4);
                (
                    point,
                    dark.lerp(light, stripe.max(0.74 * x.abs().powi(5)))
                        .lerp(white, 0.29 * ripple * span),
                )
            });
        }
    }
    m.surface(BODY, "tail", [20, 28], |row, a| {
        let t = row as f32 / 28.;
        let (f, x) = a.sin_cos();
        let w = (PI * t).sin().max(0.).sqrt() * (6. + 5. * t);
        (
            Vec3::new(8. * (9. * t).sin() + w * x, 64. * t, -5. + f * w),
            dark.lerp(light, 0.8 * x.abs()),
        )
    });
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
    let (lid, _) = m.eye_joints(HEAD, 91, 4);
    m.pair(lid, WHITE, [7, 91, 22], [4, 5, 3]);
    m.eyes(HEAD, [0, 91, 24], 7, 4);
    for s in [-1, 1] {
        m.brow([s * 7, 96, 22], DARK, [6, 2, 3], s * 25);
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
        m.finish();
        assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }
}
