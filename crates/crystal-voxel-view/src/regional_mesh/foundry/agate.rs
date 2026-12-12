//! Silica bands wrap the body. The final evolution exposes the cut face
//! of the stone on both sides of its shell.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, SIDES, WHITE};

pub(super) fn agate(m: &mut Model, name: &str) {
    if name == "fortigard" {
        shield(m);
        return;
    }
    let long = name == "bandrake";
    let z = if long { 33 } else { 0 };
    let [base, quartz, cap] = [LIGHT, WHITE, DARK].map(|slot| m.pigment(slot));
    for (joint, y, depth, extent) in [(HEAD, 45, z, 29), (BODY, 39, -10, 42)] {
        if joint == BODY && !long {
            continue;
        }
        m.surface(joint, "agate bands", [48, 40], |row, angle| {
            let latitude = PI * (row as f32 / 40. - 0.5);
            let wave = latitude.sin();
            let (dy, r) = (latitude
                - latitude.cos() * (0.18 * (3. * angle - 0.4).sin() - 0.065 * (6. * angle).cos()))
            .sin_cos();
            let (front, x) = angle.sin_cos();
            // Flats left by tumbling interrupt the round dome. Follow
            // the polished corner with a narrow band of reflected light.
            let facet = (angle * 7. + 1.4 * dy).cos();
            let bevel = 1. - 0.038 * r * (1. + facet);
            let p = Vec3::new(
                34. * r * x * bevel,
                y as f32 + 30. * dy,
                depth as f32 + extent as f32 * r * front * (bevel + 0.034),
            );
            let band = ((0.15 - (wave + 0.34).abs()) * 26.).clamp(0., 1.);
            let seam = ((0.045 - (wave + 0.62).abs()) * 28.).clamp(0., 1.);
            let helmet = ((wave - 0.53 + 0.24 * (1. - front) * r) * 16.).clamp(0., 1.);
            let coat = base.lerp(quartz, band.max(seam)).lerp(cap, helmet);
            let flash = ((dy + front - 1.01) * 4.).clamp(0., 1.) * (0.32 - facet.abs()).max(0.);
            (p, coat.lerp(quartz, flash))
        });
    }
    let (lid, _) = m.eye_joints(HEAD, 51, 6);
    m.pair(lid, WHITE, [12, 51, z + 26], [8, 8, 4]);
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
    if long {
        m.pair(HEAD, DARK, [16, 64, z + 19], [5, 5, 4]);
    }
    if long {
        for (y, depth, size) in [(66, 3, 13), (61, -18, 15), (54, -36, 12)] {
            m.tilt(BODY, DARK, [0, y, depth], [size, 13, 13], [-24, 0, 0]);
            m.tilt(BODY, WHITE, [-5, y + 11, depth - 5], [4, 2, 5], [-24, 0, 0]);
        }
    }
    for (s, arm, _, foot, hind) in SIDES {
        if long {
            for (j, d) in [(foot, 22), (hind, -25)] {
                m.taper(j, LIGHT, [s * 20, 36, d], [s * 23, 13, d], 12, 9);
                m.block(j, DARK, [s * 23, 9, d + 3], [14, 9, 15]);
            }
            m.tilt(arm, DARK, [s * 25, 55, -8], [11, 13, 18], [-32, 0, -s * 28]);
        } else {
            m.taper(foot, DARK, [s * 12, 34, z], [s * 18, 11, z], 9, 10);
            m.block(foot, DARK, [s * 18, 10, z], [14, 10, 15]);
            m.tilt(arm, DARK, [s * 33, 34, 2], [10, 13, 12], [0, 0, s * 19]);
        }
    }
}

fn shield(m: &mut Model) {
    let [rim, quartz, heart] = [LIGHT, WHITE, DARK].map(|i| m.pigment(i));
    m.block(BODY, DARK, [0, 42, 0], [31, 33, 22]);
    // Loft outwards from the back of each plate to its jewel. In the
    // front view the lower half narrows into a point between the feet.
    for sign in [-1., 1.] {
        m.surface(BODY, "cut agate", [48, 32], |i, a| {
            let t = i as f32 / 32.;
            let (dy, x) = a.sin_cos();
            let r = if i < 5 { t * 6.4 } else { (1. - t) * 32. / 27. };
            // Bend the rings themselves. Each closed row now follows
            // the vein without a staircase of mismatched triangles.
            let cut = 1. - 0.055 * (4. * a).cos();
            let band = r * (1. + 0.036 * (5. * a + r * 3.).cos());
            let p = Vec3::new(
                -sign * x * band * 35. * cut * (1. + 0.32 * dy),
                47. + 39. * band * dy,
                sign * (14. + t * 29. + (1. - r) * 2.),
            );
            let color = if r < 0.4 {
                // A crystal rosette at the centre of each slice. The
                // facets converge toward the pole without a colour seam.
                let ray = (9. * a + 1.8 * r).cos();
                heart.lerp(quartz, (0.24 + 0.19 * ray) * (r * 2.5))
            } else if (0.49..0.68).contains(&r) || r > 0.84 {
                rim
            } else {
                quartz
            };
            let fleck = (r - 0.26).abs() * 9.;
            let facet = ((5. * a).cos() - fleck).max(0.);
            (p + Vec3::Z * (sign * 1.9 * facet), color)
        });
        let side = sign as i32;
        m.tilt(
            BODY,
            WHITE,
            [-4 * side, 55, 42 * side],
            [2, 4, 2],
            [0, 0, -27 * side],
        );
    }
    m.block(HEAD, DARK, [0, 82, 2], [19, 16, 17]);
    m.block(HEAD, LIGHT, [0, 88, 16], [17, 10, 6]);
    super::visor(m, 88, 20, 8);
    m.block(CREST, LIGHT, [0, 99, 0], [11, 5, 14]);
    m.block(CREST, WHITE, [0, 103, 0], [7, 2, 10]);
    for s in [-1, 1] {
        m.tilt(BODY, WHITE, [s * 31, 57, 16], [3, 4, 5], [0, 0, s * 27]);
        m.tilt(BODY, DARK, [s * 24, 42, -21], [6, 9, 5], [0, 0, s * 22]);
        m.taper(HEAD, LIGHT, [s * 13, 78, 10], [s * 20, 91, 5], 4, 2);
    }
    for (s, arm, tip, foot, _) in SIDES {
        m.tilt(HEAD, DARK, [s * 24, 81, 1], [10, 16, 14], [0, 0, s * 26]);
        m.tilt(HEAD, WHITE, [s * 27, 91, 5], [4, 4, 6], [0, 0, s * 26]);
        m.tilt(arm, LIGHT, [s * 36, 53, 3], [13, 22, 14], [0, 0, s * 17]);
        for (y, c) in [(51, WHITE), (42, WHITE), (37, LIGHT)] {
            m.tilt(arm, c, [s * 39, y, 4], [13, 4, 15], [0, 0, s * 24]);
        }
        m.block(tip, DARK, [s * 43, 28, 9], [12, 13, 13]);
        for i in -1..=1 {
            m.ball(tip, INK, [s * (43 + i * 6), 24, 20], [3, 5, 3]);
        }
        m.block(foot, DARK, [s * 20, 10, 6], [15, 10, 18]);
    }
}
