//! Coils, scales and decoy tails of the prairie and river bluffs.

use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_HIND, LIGHT, Model, RIGHT, RIGHT_CREST,
    RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP, WHITE,
};
use super::{eyes, mantle, mouth, sweep};

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "hushiss" => rattler(m, false),
        "castanake" => rattler(m, true),
        "knotlet" => twine(m, 1),
        "lasserp" => twine(m, 2),
        "knotitan" => twine(m, 3),
        "rekink" => skink(m, false),
        "revertail" => skink(m, true),
        "riffbit" => runner(m, 1),
        "dynarill" => runner(m, 2),
        "cascavolt" => runner(m, 3),
        _ => return false,
    }
    true
}

fn rattler(m: &mut Model, adult: bool) {
    let r = if adult { 13 } else { 10 };
    m.tail_pivots([19, r, -23], [61, 46, -18]);
    let [light, dark] = [LIGHT, DARK].map(|i| m.pigment(i));
    sweep(
        m,
        BODY,
        Vec3::Y,
        64,
        |t| {
            let (x, z) = (4.51 * t).sin_cos();
            Vec3::new(-25. * x, r as f32, 19. * z - 18.)
        },
        |t, z| {
            let saddle = (t * TAU * 3.3 - z * 1.76).cos();
            (
                r as f32,
                light.lerp(dark, ((saddle - 0.1) * 2.).clamp(0., 1.)),
            )
        },
    );
    sweep(
        m,
        BODY,
        Vec3::X,
        32,
        |t| Vec3::new(5. * (t * PI).sin(), r as f32 + (49 - r) as f32 * t, 17. * t),
        |t, z| {
            let collar = (t * TAU * 2. - z * 0.57).cos();
            (
                r as f32,
                light.lerp(dark, ((collar - 0.16) * 2.).clamp(0., 1.)),
            )
        },
    );
    // Ventral shields widen below the jaw. Behind the head the adult's
    // scales flare out into a pair of keeled ridges.
    for i in 0..4 {
        m.tilt(
            BODY,
            WHITE,
            [4, 21 + i * 6, r + 4 + i * 3],
            [r - 3 + i, 4, 6],
            [23, 0, 0],
        );
    }
    if adult {
        for s in [-1, 1] {
            m.leaf(HEAD, DARK, [s * 9, 69, 29], [s * 20, 63, -1], 7, 5);
            m.leaf(HEAD, LIGHT, [s * 13, 65, 20], [s * 27, 51, 7], 8, 6);
        }
    }
    mantle(m, HEAD, [0, 57, 25], [r + 12, 17, 20], |p| {
        let arrow = (p.x.abs() + (p.z - 0.23).abs() * 0.76 - 0.55).abs();
        let temple = (p.y - 0.1 - p.z * 0.26).abs();
        light.lerp(dark, ((0.2 - arrow.min(temple)) * 8.).clamp(0., 1.))
    });
    let jaw = mouth(m, WHITE, [48, 52], 19, 22, if adult { -1 } else { 4 });
    m.ball(jaw, WHITE, [0, 46, 34], [17, 6, 12]);
    // The tongue emerges below the upper lip and follows the moving jaw.
    if !adult {
        m.taper(jaw, DARK, [0, 49, 46], [0, 46, 58], 2, 2);
        for s in [-1, 1] {
            m.taper(jaw, DARK, [0, 46, 57], [s * 4, 45, 63], 2, 0);
        }
    }
    m.ball(HEAD, LIGHT, [0, 54, 35], [18, 9, 15]);
    m.pair(HEAD, INK, [5, 56, 49], [2; 3]);
    eyes(m, [62, 37], 13, 7);
    m.pair(HEAD, DARK, [10, 70, 25], [6, 4, 8]);
    sweep(
        m,
        RIGHT,
        Vec3::Z,
        48,
        |t| {
            let x = (t * PI * 0.53).sin();
            Vec3::new(
                15. + 46. * x,
                r as f32 + (46 - r) as f32 * t.powi(4),
                -25. + 7. * t + 13. * (t * PI).sin(),
            )
        },
        |t, z| {
            let chevron = (t * TAU * 3. - z.abs() * 1.8).cos();
            (
                r as f32 - 2. - t,
                light.lerp(dark, ((chevron - 0.12) * 2.).clamp(0., 1.)),
            )
        },
    );
    if adult {
        m.tilt(RIGHT, DARK, [44, r, -9], [7, r, r], [0, -12, 0]);
        for s in [-1, 1] {
            m.brow([s * 14, 68, 35], LIGHT, [13, 4, 9], s * 21);
            m.taper(HEAD, WHITE, [s * 11, 51, 46], [s * 10, 43, 47], 3, 0);
        }
        m.tilt(RIGHT_TIP, DARK, [70, 56, -18], [11, 17, 10], [-10, 0, -26]);
        m.tilt(RIGHT_TIP, LIGHT, [73, 61, -17], [11, 7, 10], [-10, 0, -26]);
    }
    sweep(
        m,
        RIGHT_TIP,
        Vec3::Z,
        36,
        |t| Vec3::new(61. - 9. * t, 45. + 26. * t, -18.),
        |t, _| {
            let ring = (t * TAU * 2.7).cos();
            (
                10.5 - 3.8 * t + 1.9 * ring,
                dark.lerp(light, (-ring * 1.2).clamp(0., 1.)),
            )
        },
    );
}

fn twine(m: &mut Model, stage: i32) {
    m.tail_pivots([10, 32, -3], [58, 50, -37]);
    let radius = if stage == 3 { 40 } else { 23 };
    let y = if stage == 1 { 51 } else { 83 };
    let [rope, shade] = [LIGHT, DARK].map(|i| m.pigment(i));
    if stage == 2 {
        sweep(
            m,
            BODY,
            Vec3::Y,
            80,
            |t| {
                let (x, z) = (t * TAU - 3.5).sin_cos();
                let rise = (1. - t).powi(7);
                let y = 12. + 23. * rise + 13. * t.powi(6);
                Vec3::new(25. * x, y, (22. + 9. * rise) * z - 3.)
            },
            |t, z| {
                let twist = (t * TAU * 6. + z * 1.8).cos();
                let rib = 0.84 * (t * TAU * 15. + z * 2.5).sin();
                (
                    12. + rib * (z + 1.) * 0.5,
                    rope.lerp(shade, (-twist * 1.12).clamp(0., 1.)),
                )
            },
        );
    } else {
        mantle(m, BODY, [0, radius, 0], [radius; 3], |p| {
            let winding = (p.x * 15. + p.y * 21. - p.z * 8.).cos();
            shade.lerp(rope, ((winding - 0.06) * 1.6).clamp(0., 1.))
        });
        // Actual windings follow the ball in alternating planes. Vary
        // their radial distance at crossings for the over-under weave.
        for (i, angle) in [-0.76_f32, 0.72, -0.34].into_iter().enumerate() {
            let (dy, dx) = angle.sin_cos();
            let phase = i as f32 * 2.09;
            sweep(
                m,
                BODY,
                Vec3::new(-dy, dx, 0.),
                72,
                |t| {
                    let a = t * TAU + phase;
                    let (x, z) = a.sin_cos();
                    let r = radius as f32 - 1.8 + 3. * (a * 4. + phase).cos();
                    Vec3::new(x * dx * r, radius as f32 + x * dy * r, z * r)
                },
                |t, z| {
                    let twist = (t * TAU * 13. + z * 2.6).cos();
                    (
                        4. + stage as f32 * 0.57 + 0.5 * twist,
                        rope.lerp(shade, 0.47 * twist.max(0.)),
                    )
                },
            );
        }
    }
    m.taper(BODY, LIGHT, [0, 24, 1], [0, y, 12], 16, 11);
    if stage >= 2 {
        for i in 0..3 {
            m.tilt(
                BODY,
                if i % 2 == 0 { DARK } else { LIGHT },
                [0, y - 11 - i * 9, 12 - i * 2],
                [16, 8, 14],
                [0, 0, if i % 2 == 0 { 23 } else { -23 }],
            );
        }
    }
    mantle(m, HEAD, [0, y, 20], [22, 17, 21], |p| {
        let hood = p.x.abs() + 0.33 * p.z - p.y * 0.66;
        let stripe = ((0.18 - (hood - 0.63).abs()) * 7.).clamp(0., 1.);
        rope.lerp(shade, stripe)
    });
    m.ball(HEAD, LIGHT, [0, y - 6, 34], [15, 10, 16]);
    let knot = mouth(m, LIGHT, [y - 11, 52], 12 + stage, 18, 5 - stage * 2);
    if stage > 1 {
        // A twisted chin tassel is short on Lasserp and splits on Knotitan.
        for s in [-1, 1] {
            sweep(
                m,
                knot,
                Vec3::Z,
                18,
                |t| {
                    let fork = (stage - 2) as f32 * 6. * t * t;
                    Vec3::new(
                        s as f32 * (2. + fork + 1.4 * (t * TAU).sin()),
                        (y - 13) as f32 - 5. * stage as f32 * t,
                        43. + 6. * t,
                    )
                },
                |t, z| {
                    (
                        3.5 - 2. * t,
                        rope.lerp(shade, ((t * TAU + z).cos() * 0.8).max(0.)),
                    )
                },
            );
        }
    }
    m.pair(HEAD, DARK, [6, y - 4, 48], [2; 3]);
    eyes(m, [y + 4, 33], 13, 7);
    for (s, arm, foot, crest) in [
        (-1, LEFT, LEFT_FOOT, CREST),
        (1, RIGHT, RIGHT_FOOT, RIGHT_CREST),
    ] {
        m.hinge(crest, [s * 12, y + 10, 18]);
        m.taper(
            crest,
            LIGHT,
            [s * 12, y + 10, 18],
            [s * 19, y + 22 + stage * 3, 4],
            6,
            1,
        );
        if stage >= 2 {
            m.brow([s * 14, y + 10, 33], LIGHT, [11, 4, 8], s * 24);
            m.hinge(arm, [s * 10, 48, 1]);
            m.taper(arm, LIGHT, [s * 8, 48, 0], [s * 41, 53, 20], 11, 7);
            // Return through the knot, with alternating strands around the bight.
            sweep(
                m,
                arm,
                Vec3::Z,
                80,
                |t| {
                    let (x, y) = (t * 5.97 - 0.96).sin_cos();
                    Vec3::new(
                        s as f32 * (56. + 18. * x),
                        43. + 19. * y,
                        29. + 7. * x - 3. * y,
                    )
                },
                |t, z| {
                    let twist = (t * TAU * 11. + z * 2.6).cos();
                    (
                        5.5 + 0.55 * twist,
                        rope.lerp(shade, (-twist * 0.71).max(0.)),
                    )
                },
            );
            m.tilt(arm, DARK, [s * 39, 52, 20], [7, 11, 9], [0, 0, 21 * s]);
        }
        if stage != 2 {
            m.taper(
                foot,
                DARK,
                [s * (radius - 13), radius, 3],
                [s * (radius - 7), 8, 10],
                9,
                8,
            );
            m.ball(foot, DARK, [s * (radius - 7), 7, 12], [12, 7, 13]);
            m.ball(foot, LIGHT, [s * (radius - 7), 8, 17], [10, 6, 12]);
        }
    }
    sweep(
        m,
        RIGHT,
        Vec3::Z,
        44,
        |t| {
            Vec3::new(
                9. + 49. * (1.6 * t).sin(),
                23. + 27. * t * t - 13. * (t * PI).sin(),
                -8. - 29. * (1.6 * t).sin(),
            )
        },
        |t, z| {
            let twist = (t * TAU * 3. + z * 1.2).cos();
            (9. - 2. * t, rope.lerp(shade, (-twist * 1.2).clamp(0., 1.)))
        },
    );
    m.ball(RIGHT_TIP, DARK, [57, 53, -37], [10; 3]);
    if stage == 3 {
        m.tilt(RIGHT_TIP, LIGHT, [57, 53, -37], [12, 6, 12], [0, 0, 35]);
        m.tilt(RIGHT_TIP, LIGHT, [57, 53, -37], [6, 12, 12], [0, 0, 35]);
    } else {
        m.taper(RIGHT_TIP, LIGHT, [58, 58, -36], [52, 72, -36], 7, 2);
    }
}

fn skink(m: &mut Model, adult: bool) {
    m.tail_pivots([0, 32, -31], [57, 71, -30]);
    let [dark, stripe] = [DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 31, -4], [25, 19, 51], |p| {
        let line = (p.y - 0.13 * p.z - 0.12 * (p.z * 8.).sin()).abs();
        let ridge = p.x.abs() + 0.16 * p.z * p.z;
        dark.lerp(stripe, ((0.21 - line.min(ridge)) * 8.).clamp(0., 1.))
    });
    m.ball(BODY, LIGHT, [0, 24, -1], [23, 15, 48]);
    mantle(m, HEAD, [0, 35, 42], [26, 18, 25], |p| {
        let blaze = (p.x.abs() - 0.29 + 0.25 * p.z).abs();
        dark.lerp(stripe, ((0.17 - blaze) * 9.).clamp(0., 1.))
    });
    m.ball(HEAD, LIGHT, [0, 30, 52], [23, 12, 26]);
    let jaw = mouth(m, LIGHT, [26, 82], 19, 24, 3);
    if adult {
        m.pair(jaw, WHITE, [13, 27, 72], [2, 4, 3]);
    }
    m.pair(HEAD, INK, [6, 34, 75], [2; 3]);
    eyes(m, [40, 57], 16, 7);
    for (s, front, hind) in [(-1, LEFT_FOOT, LEFT_HIND), (1, RIGHT_FOOT, RIGHT_HIND)] {
        m.leaf(BODY, LIGHT, [s * 17, 46, 36], [s * 12, 42, -45], 6, 5);
        if adult {
            m.brow([s * 16, 47, 56], LIGHT, [9, 4, 6], s * 18);
            m.taper(HEAD, DARK, [s * 14, 44, 39], [s * 15, 64, 14], 8, 1);
            m.leaf(HEAD, LIGHT, [s * 10, 44, 54], [s * 22, 57, 23], 6, 5);
        }
        for (joint, z) in [(front, 29), (hind, -32)] {
            m.taper(joint, DARK, [s * 9, 30, z], [s * 30, 19, z - 6], 11, 8);
            m.taper(joint, LIGHT, [s * 28, 22, z - 7], [s * 32, 4, z + 5], 8, 6);
            for i in -1..=1 {
                m.tilt(
                    joint,
                    LIGHT,
                    [s * 32 + i * 6, 4, z + 10],
                    [4, 4, 10],
                    [0, i * 22, 0],
                );
            }
        }
    }
    sweep(
        m,
        RIGHT,
        Vec3::Y,
        56,
        |t| {
            Vec3::new(
                63. * (t * 2.01).sin(),
                32. + 39. * t * t,
                -31. - 32. * (t * PI).sin(),
            )
        },
        |t, z| {
            let pattern = ((0.2 - (z - 0.21).abs()) * 8.).clamp(0., 1.);
            let bands = (t * TAU * 4.).cos().max(0.) * t;
            (14. - 5. * t, dark.lerp(stripe, pattern.max(bands)))
        },
    );
    if adult {
        for s in [-1, 1] {
            m.tilt(
                RIGHT_TIP,
                DARK,
                [55 + s * 10, 83, -20],
                [11, 23, 7],
                [26, 0, -s * 35],
            );
            m.tilt(
                RIGHT_TIP,
                LIGHT,
                [55 + s * 10, 86, -13],
                [8, 13, 4],
                [26, 0, -s * 35],
            );
            m.eye(RIGHT_TIP, [55 + s * 11, 88, -10], 5);
            // Repeat the false eye on the back of each folded lobe.
            m.tilt(
                RIGHT_TIP,
                LIGHT,
                [55 + s * 11, 83, -26],
                [8, 14, 4],
                [26, 0, -s * 35],
            );
            m.tilt(
                RIGHT_TIP,
                DARK,
                [55 + s * 12, 84, -29],
                [4, 7, 3],
                [26, 0, -s * 35],
            );
        }
    } else {
        sweep(
            m,
            RIGHT_TIP,
            Vec3::Y,
            28,
            |t| {
                Vec3::new(
                    58. - 32. * t,
                    69. + 14. * (t * 2.).sin(),
                    -33. + 20. * t * t,
                )
            },
            |t, z| {
                (
                    12. - 11. * t,
                    dark.lerp(stripe, ((1. - z.abs() * 3.) + t * 0.35).clamp(0., 1.)),
                )
            },
        );
    }
}

fn runner(m: &mut Model, stage: i32) {
    let coil = m.brush([0, 33, -19]);
    let y = [0, 47, 76, 96][stage as usize];
    let [dark, bolt] = [DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 35, -6], [29, 30, 32], |p| {
        let flash = (p.x.abs() - 0.49 + 0.35 * (p.y * 5.).sin()).abs();
        dark.lerp(bolt, ((0.21 - flash) * 8.).clamp(0., 1.))
    });
    m.ball(BODY, WHITE, [0, 30, 6], [21, 21, 24]);
    sweep(
        m,
        BODY,
        Vec3::Z,
        40,
        |t| Vec3::new(0., 34. + (y - 34) as f32 * t, 4. + 15. * t),
        |t, z| {
            let lightning = (z + 0.53 + 0.23 * (t * TAU * 2.).sin()).abs();
            let bib = ((z - 0.53) * 3.).clamp(0., 1.);
            (
                21. - 8. * t,
                dark.lerp(bolt, bib.max(((0.23 - lightning) * 7.).clamp(0., 1.))),
            )
        },
    );
    for i in 0..stage {
        if stage > 1 {
            let height = 47 + i * 14;
            m.leaf(
                BODY,
                LIGHT,
                [0, height - 9, 5 + i * 3],
                [0, height + 13, -29 + i * 5],
                8,
                5,
            );
            m.leaf(
                BODY,
                DARK,
                [0, height - 9, 4 + i * 3],
                [0, height + 5, -25 + i * 5],
                5,
                6,
            );
        }
        m.tilt(
            BODY,
            LIGHT,
            [0, 32 + 14 * i, 20 + 2 * i],
            [21 - i * 3, 10, 11],
            [-19, 0, 0],
        );
    }
    mantle(m, HEAD, [0, y, 21], [27, 21, 24], |p| {
        let slash = (p.y - 0.56 * p.z - 0.27 * (p.z * 6.).sin()).abs();
        let blaze = ((0.18 - slash) * 8.).clamp(0., 1.);
        dark.lerp(bolt, blaze)
    });
    let jaw = mouth(m, WHITE, [y - 8, 57], 20, 19, 5 - stage * 2);
    m.ball(jaw, WHITE, [0, y - 9, 32], [22, 10, 17]);
    m.ball(HEAD, DARK, [0, y - 2, 33], [20, 10, 21]);
    m.pair(HEAD, INK, [6, y + 1, 52], [2, 2, 3]);
    eyes(m, [y + 2, 39], 15, 7);
    for (s, arm, foot, crest) in [
        (-1, LEFT, LEFT_FOOT, CREST),
        (1, RIGHT, RIGHT_FOOT, RIGHT_CREST),
    ] {
        m.brow(
            [s * 14, y + 12, 42],
            LIGHT,
            [12, 4, 6],
            s * (10 + stage * 6),
        );
        m.leaf(
            HEAD,
            LIGHT,
            [s * 12, y + 10, 43],
            [s * 29, y + 22, 18],
            6,
            5,
        );
        m.hinge(arm, [s * 13, 38 + stage * 4, 11]);
        if stage > 1 {
            m.hinge(crest, [s * 6, y + 11, 24]);
            m.leaf(
                crest,
                LIGHT,
                [s * 6, y + 11, 24],
                [s * 12, y + 27 + 5 * stage, -22],
                10,
                8,
            );
            m.tilt(crest, DARK, [s * 13, y + 18, 1], [7, 10, 18], [27, 0, 0]);
        }
        m.ball(foot, DARK, [s * 22, 21, -5], [16, 19, 22]);
        m.ball(foot, LIGHT, [s * 26, 7, 9], [14, 7, 21]);
        for toe in -1..=1 {
            m.tilt(
                foot,
                LIGHT,
                [s * 26 + toe * 8, 5, 24],
                [5, 5, 12],
                [0, 18 * toe, 0],
            );
        }
        m.taper(
            arm,
            DARK,
            [s * 12, 38 + stage * 4, 11],
            [s * 38, 29, 30],
            12,
            10,
        );
        if stage == 2 {
            for i in -1..=1 {
                m.leaf(
                    arm,
                    LIGHT,
                    [s * 34, 33, 29],
                    [s * (49 + i * 12), 13, 46 - i * 11],
                    10,
                    6,
                );
            }
        } else {
            let width = if stage == 1 { 16 } else { 21 };
            m.tilt(
                arm,
                LIGHT,
                [s * 43, 20, 39],
                [width, 10, 26],
                [21, 22 * s, 0],
            );
            m.tilt(
                arm,
                DARK,
                [s * 42, 27, 42],
                [width - 5, 7, 20],
                [21, 22 * s, 0],
            );
        }
    }
    sweep(
        m,
        coil,
        Vec3::Z,
        56,
        |t| {
            let (x, y) = (t * 4.45 - 1.29).sin_cos();
            Vec3::new(
                45. + (41. - 19. * t) * x,
                45. - 22. * y,
                -19. - 8. * t - 13. * (t * PI).sin(),
            )
        },
        |t, z| {
            let rings = (t * TAU * (stage + 1) as f32 + z).cos();
            (
                12. - 2. * t,
                dark.lerp(bolt, ((rings - 0.35) * 2.).clamp(0., 1.)),
            )
        },
    );
    m.taper(coil, LIGHT, [53, 68, -27], [33, 51, -24], 11, 5);
    m.leaf(coil, LIGHT, [50, 68, -26], [26, 66, -24], 8, 7);
    m.leaf(coil, DARK, [59, 68, -27], [38, 78, -27], 10, 8);
    if stage > 1 {
        m.tilt(coil, LIGHT, [55, 27, -31], [16, 9, 15], [0, 0, 18]);
        m.tilt(coil, LIGHT, [73, 43, -27], [10, 18, 15], [0, 0, 12]);
        if stage == 3 {
            m.taper(coil, DARK, [36, 55, -24], [43, 25, -30], 10, 10);
            m.leaf(CREST, LIGHT, [0, 108, 21], [0, 149, -12], 12, 7);
        }
    }
}
