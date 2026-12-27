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
    let vortex = false;
    let upper = name == "inverveil";
    let light = m.pigment(LIGHT);
    let dark = m.pigment(DARK);
    let white = m.pigment(WHITE);
    // A sharp lower edge and a widening reflected plane distinguish
    // the mirage from the rounded channels of the waterfall.
    m.surface(HEAD, "reflection", [40, 26], |row, a| {
        let t = row as f32 / 26.;
        let (f, x) = a.sin_cos();
        let width = (PI * t).sin().max(0.).powf(0.7);
        let radius = if upper { 35. } else { 24. };
        let point = Vec3::new(
            width * radius * x + if vortex { 9. * t } else { 0. },
            56. + 43. * t + width * (7. * x.abs() + 4. * x),
            17. * f * width,
        );
        let stripe = (1. - (t - 0.23).abs() * 13.).max(0.);
        let shine = (1. - (t - 0.79 + 0.13 * x).abs() * 15.).max(0.);
        (point, light.lerp(dark, stripe).lerp(white, 0.75 * shine))
    });
    m.eyes(HEAD, [0, 78, 15], 10, 5);
    if upper || vortex {
        for s in [-1, 1] {
            m.brow([s * 11, 84, 13], DARK, [8, 2, 4], s * 24);
        }
    }
    if vortex {
        // The two currents bend apart beneath the head, leaving clear
        // air through the middle. Their blue-white seams rejoin below.
        for (s, _, _, _, _) in SIDES {
            let side = s as f32;
            m.surface(BODY, "current", [32, 30], |row, a| {
                let t = row as f32 / 30.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.);
                let w = (4. * span).min(1.).sqrt();
                let point = Vec3::new(
                    side * (28. * span - 3.) + w * 10. * x,
                    6. + 71. * t,
                    w * 12. * f + side * 8. * (6. * t).sin(),
                );
                let foam = (0.5 + 0.5 * (4. * a + 11. * t).cos()).powi(4);
                (
                    point,
                    light
                        .lerp(dark, 0.54 + 0.44 * (2. * a + 7. * t).sin())
                        .lerp(white, foam * 0.8),
                )
            });
        }
    } else {
        let layers = if upper { 3 } else { 1 };
        // Narrow connection between the mirage and its real body.
        m.surface(BODY, "inversion", [20, 26], |row, a| {
            let t = row as f32 / 26.;
            let (f, x) = a.sin_cos();
            let r = (PI * t).sin().max(0.).sqrt() * (4. + 2. * (23. * t).cos());
            (
                Vec3::new(6. * (11. * t).sin() + x * r, 11. + 65. * t, f * r),
                light.lerp(white, 0.54),
            )
        });
        for i in 0..layers {
            let width = if upper { 56 - i * 4 } else { 21 };
            for s in [-1, 1] {
                m.leaf(
                    HEAD,
                    LIGHT,
                    [0, 76 - 10 * i, -1],
                    [width * s, 96 - 11 * i, 1],
                    6,
                    7,
                );
                if upper {
                    m.leaf(
                        HEAD,
                        DARK,
                        [0, 72 - 10 * i, -2],
                        [width * s, 92 - 11 * i, 0],
                        5,
                        5,
                    );
                }
            }
        }
        m.tilt(
            BODY,
            DARK,
            [0, 17, -4],
            [if upper { 31 } else { 18 }, 12, 14],
            [0, 0, -11],
        );
    }
    for (s, arm, tip, crest, foot) in SIDES {
        let x = if upper {
            3 * s
        } else if vortex {
            -14 + 7 * s
        } else {
            21 + 5 * s
        };
        botany::blade(m, crest, LIGHT, [4 * s, 72, 0], [x, 107, -7], [9, 8, -4]);
        m.surface(foot, "undertow", [28, 20], |row, a| {
            let t = row as f32 / 20.;
            let (f, u) = a.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.59);
            let crest = (3. * a + 7. * t).cos();
            let p = Vec3::new(
                s as f32 * (36. * t - 3.),
                24. - 21. * t + span * (1.5 - 10. * s as f32 * u),
                -3. + 15. * t + span * (12. * f + 4. * crest),
            );
            (p, dark.lerp(light, 0.58 * (0.5 + 0.5 * crest).powi(4)))
        });
        if upper || vortex {
            let (root, elbow, wrist) = if upper {
                // Inverveil's arms rise from the low reflection. Keep the
                // shoulder inside the pool and the wrist within its fold.
                m.hinge(arm, [s * 12, 20, -3]);
                m.hinge(tip, [s * 34, 21, 2]);
                ([s * 2, 19, -4], [s * 52, 22, 4], [s * 27, 23, -2])
            } else {
                ([s * 6, 67, -3], [s * 52, 57, 4], [s * 32, 66, 2])
            };
            botany::blade(m, arm, LIGHT, root, elbow, [13, 12, -3]);
            botany::blade(m, tip, DARK, wrist, [s * 58, 12, 15], [10, 8, 4]);
            if vortex {
                for i in -1..=1 {
                    botany::blade(
                        m,
                        tip,
                        LIGHT,
                        [s * 47, 39, 7],
                        [s * (53 + i * 10), 10 + i * i * 5, 23],
                        [6, 5, 1],
                    );
                }
            }
        }
    }
}

/// Devil's Kettle guardian, two genuinely interlaced currents. A narrow
/// angular water-gargoyle face, broad planted feet and webbed hands replace
/// the generic mirage head and soft tapered paddles.
fn kettlurk(m: &mut Model) {
    let [cyan, navy, foam] = [LIGHT, DARK, WHITE].map(|c| m.pigment(c));
    // Sweeping, angular crest from a narrow forward-facing face.
    let sections = [
        (74., 0., 6.),
        (77., 7., 11.),
        (83., 10., 17.),
        (91., 12., 14.),
        (99., 10., 9.),
        (103., 0., 0.),
    ];
    m.surface(HEAD, "water mask", [32, 5], |row, a| {
        let (y, w, d) = sections[row as usize];
        let (f, u) = a.sin_cos();
        let p = Vec3::new(w * u, y + 2. * f * u.abs(), 6. + d * f);
        let crease = (1. - 8. * (u.abs() - 0.44).abs()).max(0.);
        (
            p,
            cyan.lerp(navy, 0.56 * (-f).max(0.))
                .lerp(foam, 0.68 * crease * f.max(0.)),
        )
    });
    m.eyes(HEAD, [0, 91, 20], 7, 4);
    for (s, arm, tip, crest, foot) in SIDES {
        m.hinge(crest, [s * 8, 97, 4]);
        m.surface(crest, "swept horn", [24, 24], |row, a| {
            let t = row as f32 / 24.;
            let (f, u) = a.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.59);
            let p = Vec3::new(
                s as f32 * (7. + 11. * t) + 6. * u * span,
                96. + 27. * t + 5. * span,
                4. - 31. * t + 8. * f * span,
            );
            (
                p,
                navy.lerp(cyan, 0.86 * f.max(0.))
                    .lerp(foam, 0.75 * u.abs().powi(8)),
            )
        });
        m.brow([s * 7, 95, 20], DARK, [5, 2, 3], s * 25);
        // The shoulder crest flows into muscular arms with actual joints.
        m.hinge(arm, [s * 16, 71, 0]);
        m.hinge(tip, [s * 37, 43, 10]);
        m.surface(arm, "upper current arm", [24, 24], |row, a| {
            let t = row as f32 / 24.;
            let (f, u) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.45);
            let x = s as f32 * (13. + 24. * t);
            let p = Vec3::new(
                x + 9. * u * r,
                72. - 29. * t + 6. * r,
                2. + 10. * t + 10. * f * r,
            );
            let ridge = (1. - 8. * (u - 0.36 * s as f32).abs()).max(0.);
            (
                p,
                cyan.lerp(navy, 0.72 * (-f).max(0.))
                    .lerp(foam, 0.82 * ridge),
            )
        });
        // From the wrist, the much broader water palm branches into three
        // connected curved webbed lobes; their shared skin weight follows it.
        m.surface(tip, "webbed palm", [28, 20], |row, a| {
            let t = row as f32 / 20.;
            let (f, u) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.43);
            let p = Vec3::new(
                s as f32 * (37. + 8. * t) + 11. * r * u,
                44. - 24. * t,
                11. + 5. * t + 8. * r * f,
            );
            (
                p,
                cyan.lerp(navy, 0.64 * (-f).max(0.))
                    .lerp(foam, 0.55 * u.abs().powi(8)),
            )
        });
        for i in -1i32..=1 {
            botany::blade(
                m,
                tip,
                LIGHT,
                [s * 43 + i * 6, 28, 15],
                [s * 48 + i * 10, 8 + i.abs() * 6, 21],
                [7, 7, -2],
            );
        }
        m.hinge(foot, [s * 12, 18, 0]);
        m.surface(foot, "braced water foot", [28, 22], |row, a| {
            let t = row as f32 / 22.;
            let (f, u) = a.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.46);
            let p = Vec3::new(
                s as f32 * (10. + 16. * t) + 12. * span * u,
                20. - 20. * t + 7. * span * f,
                4. + 18. * t + 8. * span * f,
            );
            (
                p,
                navy.lerp(cyan, 0.85 * f.max(0.))
                    .lerp(foam, 0.65 * u.abs().powi(6)),
            )
        });
    }
    // Two thick, crossing water ribbons circle the opening at different
    // depths. The crossing belongs above/below the opening, never fills it.
    for side in [-1.0f32, 1.] {
        m.surface(BODY, "interwoven current", [40, 48], |row, a| {
            let t = row as f32 / 48.;
            let (f, u) = a.sin_cos();
            let r = (5. * (PI * t).sin()).clamp(0., 1.).powf(0.45);
            let curve = (2. * PI * t - 0.35).cos();
            let offset = side * 13. * (2. * PI * t + 0.4).sin();
            // Both bands share top/bottom, while one passes behind the
            // other around the edge. The widest middle opening stays empty.
            let x = side * (PI * t).sin().max(0.).powf(0.64) * (26. + 5. * curve);
            let p = Vec3::new(
                x + 11. * r * u,
                15. + 59. * t + 2.4 * r * f,
                offset + 10. * r * f,
            );
            let seam = (1. - 6. * (u - 0.48 * side).abs()).max(0.);
            (
                p,
                cyan.lerp(navy, 0.26 + 0.55 * (-f).max(0.))
                    .lerp(foam, 0.9 * seam),
            )
        });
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
