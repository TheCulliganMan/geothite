//! Slag, exposed furnace cores and the peat bog's glowing seams.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, SIDES, WHITE, visor};

// A lumpy crust around each ore pellet. The offset shoulders leave
// small flat facets between the chipped edge and the exposed core.
fn clinker(m: &mut Model, joint: usize, center: [i32; 3], radius: f32, phase: f32) {
    let [coal, hot] = [DARK, LIGHT].map(|i| m.pigment(i));
    let center = Vec3::from_array(center.map(|i| i as f32));
    m.surface(joint, "clinker", [12, 9], |i, a| {
        let t = i as f32 / 9.;
        let x = 2. * t - 1.;
        let (front, side) = a.sin_cos();
        let ripple = (a * 4. + phase).sin();
        let r =
            (1. - x.abs().powi(3)).max(0.).sqrt() * (1. + 0.11 * ripple + 0.04 * (a * 3.).cos());
        let p = center + radius * Vec3::new(r * side + 0.22 * x, x + 0.21 * r * side, r * front);
        let tint = coal * (0.89 + 0.11 * ripple);
        let seam =
            ((x - 0.42 + 0.18 * ripple) * 3.).clamp(0., 1.) * (a + phase).sin().max(0.).powi(6);
        (p, tint.lerp(hot, 0.54 * seam * r.min(1.)))
    });
}

pub(super) fn furnace(m: &mut Model, name: &str) {
    if name == "mesablast" {
        blast(m);
        return;
    }
    let small = name == "cindore";
    let w = if small { 24 } else { 33 };
    m.taper(BODY, DARK, [0, 10, 0], [0, 55, 0], w + 5, w - 4);
    m.tilt(HEAD, DARK, [0, 55, 4], [22, 20, 21], [0, 0, -7]);
    visor(m, 54, 23, 10);
    // A splitting crown, with hot rock visible in the broken channels.
    let [rock, ore] = [DARK, LIGHT].map(|i| m.pigment(i));
    m.hinge(CREST, [0, 66, -2]);
    m.surface(CREST, "ore", [36, 22], |row, a| {
        let t = row as f32 / 22.;
        let (front, x) = a.sin_cos();
        let crack = (a * 4. + 1.5 * (t * 8.).sin()).cos().max(0.).powi(4);
        let size = if small { 16. } else { 20. };
        let r = size
            * (PI * t).sin().max(0.).powf(0.68)
            * (1.1 - 0.44 * t + 0.09 * (a * 6.).cos() - 0.12 * crack);
        let p = Vec3::new(x * r + 8. * t * t, 60. + 33. * t, front * r - 8. * t);
        let hot = (crack + (t - 0.58) * 3.5).clamp(0., 1.);
        (p, rock.lerp(ore, hot))
    });
    let glow = if small { LIGHT } else { WHITE };
    if small {
        // A jagged split runs all the way up the back.
        for (a, b) in [
            ([0, 12, -27], [-9, 30, -26]),
            ([-9, 30, -26], [6, 47, -22]),
            ([6, 47, -22], [-3, 63, -17]),
            ([-3, 63, -17], [4, 81, -13]),
        ] {
            m.taper(BODY, LIGHT, a, b, 6, 5);
        }
        m.block(HEAD, LIGHT, [0, 39, 24], [9, 4, 4]);
    } else {
        for (r, z, c) in [(19, 25, INK), (16, 29, LIGHT), (10, 32, glow)] {
            m.taper(BODY, c, [0, 33, z - 8], [0, 33, z + 4], r, r - 1);
        }
    }
    for (s, arm, tip, foot, _) in SIDES {
        m.block(foot, DARK, [s * 23, 9, 4], [17, 9, 18]);
        m.tilt(arm, DARK, [s * w, 45, 0], [14, 17, 17], [0, 0, s * 33]);
        m.tilt(
            tip,
            DARK,
            [s * (w + 10), 25, 7],
            [14, 13, 14],
            [0, 0, -s * 28],
        );
        for k in 0..3 {
            let x = w - 8 * k;
            let y = 22 + 20 * k;
            clinker(m, BODY, [s * x, y, -19 + k * 3], 14., (k + s) as f32);
            if !small {
                clinker(m, BODY, [s * (x - 7), y + 9, -23 + 3 * k], 11., k as f32);
                clinker(m, arm, [s * (x + 7), y + 8, 12], 13., (k - s) as f32);
                m.tilt(
                    arm,
                    LIGHT,
                    [s * (x + 9), y + 12, 24],
                    [4, 2, 2],
                    [0, 0, s * 36],
                );
            }
        }
        if small {
            m.taper(HEAD, LIGHT, [s * 5, 38, 25], [s * 19, 43, 18], 3, 4);
            m.tilt(BODY, DARK, [s * 10, 25, 20], [14, 10, 9], [0, 0, s * 12]);
        }
    }
}

fn blast(m: &mut Model) {
    let w = 30;
    m.block(BODY, DARK, [0, 37, -2], [w, 26, 23]);
    m.block(HEAD, DARK, [0, 62, 0], [22, 15, 20]);
    visor(m, 61, 19, 10);
    // Reinforced lintel and riveted door.
    m.block(HEAD, DARK, [0, 69, 22], [21, 3, 7]);
    for s in [-1, 1] {
        for y in [23, 43] {
            m.ball(BODY, DARK, [s * 13, y, 27], [3; 3]);
        }
        m.taper(BODY, INK, [s * 22, 35, 14], [s * 22, 58, 14], 5, 4);
        m.taper(BODY, LIGHT, [s * 22, 43, 14], [s * 22, 47, 14], 6, 6);
    }
    // Cooling louvers and the hot side of the firebox are visible
    // when looking over the trainer's shoulder.
    m.block(BODY, INK, [0, 40, -24], [19, 16, 4]);
    for y in [31, 40, 49] {
        m.block(BODY, LIGHT, [0, y, -28], [15, 2, 2]);
    }
    m.pair(BODY, DARK, [21, 49, -19], [8, 23, 11]);
    for i in 0..3 {
        m.taper(
            CREST,
            DARK,
            [0, 72 + i * 7, 0],
            [0, 80 + i * 7, 0],
            17 - 3 * i,
            15 - 3 * i,
        );
        m.taper(
            CREST,
            LIGHT,
            [0, 78 + i * 7, 0],
            [0, 80 + i * 7, 0],
            16 - 3 * i,
            15 - 3 * i,
        );
    }

    // The flue has a lip and an inset orange lining around the dark bore.
    let [soot, lining, iron] = [INK, LIGHT, DARK].map(|i| m.pigment(i));
    m.surface(CREST, "flue", [24, 8], |i, a| {
        let (r, y, paint) = [
            (0., 90., iron),
            (10., 91., iron),
            (12., 94., iron),
            (11., 98., iron),
            (9., 98., lining),
            (8., 97., lining),
            (7., 96., soot),
            (4., 95., soot),
            (0., 95., soot),
        ][i as usize];
        let (f, x) = a.sin_cos();
        (Vec3::new(x * r, y, f * r), paint)
    });
    m.block(BODY, INK, [0, 33, 22], [16, 16, 5]);
    m.block(BODY, LIGHT, [0, 33, 26], [12, 13, 4]);
    for x in [-8, 0, 8] {
        m.block(BODY, DARK, [x, 28, 30], [1, 6, 2]);
    }
    for (s, arm, tip, foot, _) in SIDES {
        m.block(foot, DARK, [s * 17, 9, 3], [16, 9, 20]);
        m.block(foot, INK, [s * 17, 4, 5], [17, 4, 20]);
        m.tilt(arm, DARK, [s * 34, 52, 0], [20, 19, 22], [0, 0, s * 34]);
        m.tilt(arm, INK, [s * 34, 53, 20], [15, 12, 4], [0, 0, s * 34]);
        m.tilt(arm, WHITE, [s * 30, 68, 8], [8, 2, 7], [0, 0, -s * 27]);
        m.block(tip, DARK, [s * 44, 29, 8], [16, 16, 17]);
        m.block(tip, INK, [s * 44, 24, 24], [14, 10, 3]);
        for i in -1..=1 {
            m.tilt(
                arm,
                LIGHT,
                [s * (34 + i * 6), 53 + i * 3, 24],
                [2, 7, 2],
                [0, 0, -s * 18],
            );
            m.block(tip, DARK, [s * (44 + i * 9), 24, 26], [4, 8, 4]);
            m.block(foot, DARK, [s * (17 + i * 9), 9, 23], [4, 7, 3]);
        }
    }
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
