//! Slag, exposed furnace cores and the peat bog's glowing seams.

mod mining_starters;
use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, SIDES, WHITE, visor};

pub(super) fn furnace(m: &mut Model, name: &str) {
    mining_starters::sculpt(m,name);
}

pub(super) fn peat(m: &mut Model, name: &str) {
    let n = match name {
        "emberm" => 1,
        "smoulden" => 2,
        _ => 3,
    };
    let [coal, fire, crust] = [DARK, LIGHT, INK].map(|i| m.pigment(i));
    for k in 0..n {
        let y = 24 + 21 * k;
        let radius = (29 + 4 * k) as f32;
        // The fire follows the seam in the clinker instead of cutting
        // through it as a level ring when the slab changes direction.
        m.surface(BODY, "broken seam", [36, 14], |i, a| {
            let t = i as f32 / 14.;
            let (front, x) = a.sin_cos();
            let phase = k as f32 * 2.;
            let edge = (t.min(1. - t) * 6.).min(1.);
            let warp = (a * 5. + phase).sin() + 0.4 * (a * 9. - phase).cos();
            let r = radius * edge * (0.77 + 0.33 * t + 0.09 * warp);
            // Recess the upper slab behind the visor, including the
            // corners of the face as it dips forward during a strike.
            let socket = if k == n - 1 {
                front.max(0.).powi(2) * 0.39 * t
            } else {
                0.
            };
            let p = Vec3::new(
                x * r,
                y as f32 + 30. * (t - 0.5) + edge * (warp * 2. - x * 6.),
                front * r * (0.88 - socket),
            );
            let tint = if (10..=12).contains(&i) {
                fire.lerp(coal, 0.25 * (a * 7. + phase).cos().max(0.))
            } else {
                coal.lerp(crust, 0.32 * (1. - t))
            };
            (p, tint)
        });
    }
    let h = 14 + n * 21;
    m.tilt(HEAD, DARK, [0, h, 5], [24, 13, 22], [0, 0, 9]);
    visor(m, h, 27, 11);
    m.hinge(CREST, [0, h + 10, 0]);
    for s in [-1, 1] {
        m.tilt(HEAD, LIGHT, [s * 12, h + 8, 20], [12, 2, 4], [0, 0, s * 24]);
        // These paired embers sweep back in the same direction as the
        // crest's recoil, with a tapering core visible from behind.
        let core = m.pigment(WHITE);
        m.surface(CREST, "ember", [18, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, x) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.64) * (10. - 8.4 * t);
            let sweep = 15. + 5. * (t * 5.).sin() + 8. * t;
            let p = Vec3::new(
                s as f32 * sweep + r * x,
                h as f32 + 14. + (9. + 2. * n as f32) * t,
                r * f - 13. * t * t,
            );
            let glow = ((0.72 - t - x.abs() * 0.62) * 4.).clamp(0., 1.);
            (p, fire.lerp(core, glow * 0.74))
        });
    }
    for (s, arm, tip, foot, _) in SIDES {
        m.tilt(
            CREST,
            DARK,
            [s * 15, h + 10, 0],
            [11, 10, 10],
            [0, 0, -s * 24],
        );
        m.tilt(
            CREST,
            LIGHT,
            [s * 15, h + 16, 0],
            [10, 5, 10],
            [0, 0, -s * 24],
        );
        if n < 3 {
            m.taper(foot, DARK, [s * 10, 27, 0], [s * 21, 8, 5], 10, 8);
            m.block(foot, DARK, [s * 21, 7, 7], [12, 7, 13]);
            for offset in [-4, 4] {
                m.ball(foot, LIGHT, [s * 21 + offset, 5, 18], [4, 4, 4]);
            }
        }
        if n > 1 {
            m.tilt(arm, DARK, [s * 32, h - 12, 2], [13, 17, 16], [0, 0, s * 29]);
            m.tilt(
                tip,
                DARK,
                [s * 41, h - 27, 8],
                [12, 15, 13],
                [0, 0, -s * 17],
            );
            m.tilt(
                tip,
                LIGHT,
                [s * 40, h - 22, 8],
                [13, 4, 14],
                [0, 0, -s * 17],
            );
        }
    }
    if n == 3 {
        m.surface(BODY, "cinder curl", [16, 24], |i, a| {
            let t = i as f32 / 24.;
            let r = (PI * t).sin().max(0.).powf(0.45) * (5. + t * 16.);
            let (front, x) = a.sin_cos();
            let p = Vec3::new(
                r * x + 6. * (t * 8.).sin(),
                t * 29.,
                r * front + 5. * (t * 8.).cos(),
            );
            (p, if i % 8 == 0 { fire } else { coal })
        });
        m.taper(CREST, LIGHT, [0, 78, 0], [-5, 104, 4], 10, 2);
        m.leaf(CREST, WHITE, [-2, 79, 5], [1, 99, 8], 5, 4);
    }
}
