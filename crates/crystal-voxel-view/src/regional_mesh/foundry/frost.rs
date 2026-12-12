//! Lake-ice skaters and prairie snow fences.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, SIDES, WHITE, visor};

pub(super) fn hockey(m: &mut Model, name: &str) {
    if name == "pucklet" {
        puck(m);
        return;
    }
    let goalie = name == "goalossus";
    jersey(m, goalie);
    helmet(m, goalie);
    for (s, arm, tip, foot, _) in SIDES {
        let x = if goalie { 43 } else { 29 };
        m.hinge(arm, [s * (x - 10), 62, 3]);
        m.hinge(tip, [s * (x + 8), 49, 9]);
        m.tilt(arm, DARK, [s * x, 65, 0], [18, 16, 19], [0, 0, -s * 24]);
        m.tilt(arm, LIGHT, [s * x, 71, 1], [17, 13, 17], [0, 0, -s * 24]);
        m.tilt(
            arm,
            WHITE,
            [s * (x - 2), 77, 0],
            [13, 8, 16],
            [0, 0, -s * 24],
        );
        m.taper(arm, DARK, [s * x, 64, 0], [s * (x + 9), 45, 10], 11, 9);
        if goalie {
            pad(m, tip, s);
        } else {
            m.tilt(tip, DARK, [s * 41, 43, 13], [12, 14, 13], [16, 0, 18 * s]);
            m.tilt(tip, WHITE, [s * 39, 51, 10], [14, 4, 14], [16, 0, 18 * s]);
            m.tilt(tip, LIGHT, [s * 43, 39, 15], [13, 9, 13], [16, 0, 18 * s]);
            m.tilt(tip, LIGHT, [s * 33, 43, 22], [6, 9, 6], [0, 0, 26 * s]);
        }
        skate(m, foot, s, goalie);
    }
}

fn puck(m: &mut Model) {
    let [rubber, ice, snow] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    // The two lifted edges grow into the pads in later stages.
    let profile = [
        (0., 16., rubber),
        (37., 16., rubber),
        (42., 18., rubber),
        (44., 21., rubber),
        (44., 24., rubber),
        (45., 25., rubber.lerp(ice, 0.48)),
        (45., 27., rubber.lerp(ice, 0.48)),
        (44., 28., rubber),
        (44., 37., rubber),
        (44., 40., ice),
        (42., 42., ice),
        (39., 43., snow),
        (37., 43., ice),
        (33., 44., ice),
        (24., 45., ice),
        (15., 45., ice),
        (0., 45., ice),
    ];
    m.surface(HEAD, "puck", [64, 16], |row, theta| {
        let (r, y, paint) = profile[row as usize];
        let (z, x) = theta.sin_cos();
        let lift = 6. * (x * r / 44.).powi(4);
        let gloss = if row >= 12 {
            ((z + 0.35 * x) * r + 20.).abs()
        } else {
            10.
        };
        let grip = if (7..=8).contains(&row) {
            0.84 + 0.16 * (theta * 32.).cos()
        } else {
            1.
        };
        (
            Vec3::new(x * r, y + lift, z * r),
            paint.lerp(snow, (1. - gloss / 7.).max(0.)) * grip,
        )
    });
    visor(m, 30, 41, 11);
    m.ball(BODY, DARK, [0, 22, 0], [34, 12, 26]);
    for (s, arm, tip, foot, _) in SIDES {
        m.hinge(arm, [s * 34, 30, 0]);
        m.hinge(tip, [s * 49, 25, 1]);
        m.taper(arm, DARK, [s * 31, 31, 0], [s * 53, 24, 2], 10, 7);
        m.tilt(tip, DARK, [s * 54, 23, 3], [14, 8, 12], [0, 0, -s * 27]);
        m.tilt(tip, LIGHT, [s * 54, 27, 3], [13, 7, 11], [0, 0, -s * 27]);
        m.tilt(tip, WHITE, [s * 53, 31, 6], [9, 3, 7], [0, 0, -s * 27]);
        m.ball(foot, DARK, [s * 20, 14, 3], [10, 10, 11]);
        m.tilt(foot, LIGHT, [s * 21, 5, 8], [10, 5, 13], [0, s * 26, 0]);
        m.ball(foot, WHITE, [s * 22, 5, 16], [8, 4, 7]);
    }
}

fn jersey(m: &mut Model, goalie: bool) {
    let [blue, trim, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    let width = if goalie { 37. } else { 23. };
    m.surface(BODY, "chest guard", [40, 28], |row, theta| {
        let t = row as f32 / 28.;
        let r = (PI * t).sin().max(0.).powf(0.38);
        let (z, x) = theta.sin_cos();
        let breadth = width * (0.68 + 0.57 * t);
        let p = Vec3::new(x * r * breadth, 21. + 55. * t, 21. * z * r + 8. * t);
        let v = t - 0.33 * x.abs();
        let yoke = ((v - 0.41) * 14.).clamp(0., 1.);
        let border = ((0.06 - (v - 0.47).abs()) * 23.).clamp(0., 1.);
        let belt = ((0.07 - (t - 0.17).abs()) * 27.).clamp(0., 1.);
        (p, blue.lerp(trim, yoke.max(belt)).lerp(white, border))
    });
    m.tilt(
        BODY,
        WHITE,
        [0, 61, 4],
        [if goalie { 35 } else { 22 }, 8, 21],
        [8, 0, 0],
    );
    m.ball(BODY, DARK, [0, 70, 6], [17, 17, 16]);
}

fn helmet(m: &mut Model, goalie: bool) {
    let [blue, ice, snow] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    // The lower edge narrows around the chin. The back sweeps up into
    // the skater's blade crest, while the goalie wears a full white cage.
    m.surface(HEAD, "ice mask", [48, 36], |row, theta| {
        let t = row as f32 / 36.;
        let r = (PI * t).sin().max(0.).powf(0.48);
        let (z, x) = theta.sin_cos();
        let width = if goalie { 29. } else { 22. };
        let reach = if goalie { 8. } else { 24. };
        let point = Vec3::new(
            x * r * width * (0.67 + 0.6 * t),
            55. + 53. * t - reach * t * z * r * 0.47,
            16. + 24. * r * z - reach * t * t,
        );
        let face = ((z * r + 0.09) * 12.).clamp(0., 1.);
        let crown = if goalie {
            1.
        } else {
            ((t + 0.23 * x.abs() - 0.58) * 9.).clamp(0., 1.)
        };
        let stripe = ((0.14 - (x.abs() - 0.48).abs()) * 8.).clamp(0., 1.);
        let band = if goalie {
            ((0.07 - (t - 0.52).abs()) * 23.).clamp(0., 1.)
        } else {
            ((0.18 - (t - 0.64 - 0.29 * z).abs()) * 9.).clamp(0., 1.)
        };
        let shell = ice.lerp(blue, stripe.max(band * (-z * 2.).clamp(0., 1.)));
        (point, shell.lerp(snow, crown * face))
    });
    let z = if goalie { 39 } else { 36 };
    visor(m, 83, z, 10);
    m.hinge(CREST, [0, 96, 7]);
    if goalie {
        m.block(HEAD, WHITE, [0, 67, 35], [16, 10, 6]);
        for i in -2..=2 {
            m.tilt(HEAD, DARK, [6 * i, 67, 41], [2, 6, 2], [0, 0, -6 * i]);
        }
        for s in [-1, 1] {
            m.tilt(HEAD, WHITE, [s * 18, 77, 36], [4, 14, 4], [0, 0, -s * 19]);
            for y in [86, 94] {
                m.ball(HEAD, DARK, [s * 24, y, 22], [4, 3, 4]);
            }
            m.brow([s * 10, 92, 37], WHITE, [13, 3, 4], s * 9);
            m.tilt(HEAD, LIGHT, [s * 9, 77, 42], [11, 2, 3], [0, 0, s * 8]);
            m.tilt(HEAD, DARK, [s * 20, 82, 0], [6, 5, 12], [15, 0, -s * 24]);
            m.tilt(HEAD, LIGHT, [s * 16, 76, -3], [10, 4, 9], [0, 0, s * 23]);
        }
        m.block(HEAD, DARK, [0, 82, -9], [9, 9, 4]);
        m.block(HEAD, WHITE, [0, 82, -12], [5, 5, 2]);
        m.block(HEAD, WHITE, [0, 83, 45], [2, 9, 2]);
        m.tilt(CREST, DARK, [0, 100, -2], [7, 8, 20], [14, 0, 0]);
    } else {
        m.leaf(CREST, LIGHT, [0, 94, 13], [0, 120, -39], 13, 8);
        m.leaf(CREST, WHITE, [0, 99, 14], [0, 121, -34], 7, 6);
        m.tilt(HEAD, LIGHT, [0, 69, 31], [11, 12, 7], [22, 0, 0]);
        for s in [-1, 1] {
            m.leaf(HEAD, LIGHT, [s * 11, 79, 14], [s * 30, 96, -28], 8, 6);
            m.leaf(HEAD, WHITE, [s * 13, 83, 14], [s * 29, 98, -25], 5, 4);
            m.leaf(HEAD, WHITE, [0, 86, 43], [s * 23, 103, 5], 8, 6);
            m.brow([s * 11, 90, 34], WHITE, [11, 4, 6], s * 23);
            m.tilt(HEAD, WHITE, [s * 13, 76, 35], [4, 10, 4], [15, 0, -s * 26]);
        }
    }
}

fn pad(m: &mut Model, joint: usize, s: i32) {
    // The blocker has straight reinforcing ribs. Across the crease the
    // catching glove curves around a recessed pocket and raised thumb.
    if s < 0 {
        m.block(joint, DARK, [-55, 44, 16], [16, 24, 15]);
        m.block(joint, WHITE, [-55, 44, 28], [16, 24, 6]);
        m.block(joint, LIGHT, [-55, 44, 31], [14, 22, 5]);
        for i in -1..=1 {
            m.block(joint, DARK, [-55 + i * 8, 44, 35], [3, 17, 2]);
        }
    } else {
        m.tilt(joint, DARK, [55, 45, 16], [22, 25, 16], [0, 0, 22]);
        m.tilt(joint, WHITE, [55, 45, 25], [21, 24, 11], [0, 0, 22]);
        m.tilt(joint, LIGHT, [55, 45, 28], [19, 22, 10], [0, 0, 22]);
        m.tilt(joint, DARK, [55, 45, 32], [14, 16, 7], [0, 0, 22]);
        m.tilt(joint, WHITE, [41, 41, 30], [7, 17, 8], [0, 0, 32]);
        for i in -1..=1 {
            m.tilt(joint, LIGHT, [55 + i * 5, 46, 38], [1, 14, 2], [0, 0, 22]);
        }
    }
    for y in [36, 50] {
        m.block(joint, LIGHT, [s * 55, y, 3], [13, 3, 4]);
    }
}

fn skate(m: &mut Model, joint: usize, s: i32, goalie: bool) {
    let x = if goalie { 25 * s } else { 19 * s };
    m.taper(joint, DARK, [s * 11, 42, 0], [x, 15, 1], 12, 9);
    if goalie {
        m.block(joint, DARK, [x, 24, 10], [14, 17, 13]);
        for y in [17, 32] {
            m.tilt(
                joint,
                LIGHT,
                [x - 3 * s, y, -5],
                [15, 4, 6],
                [0, 0, -11 * s],
            );
        }
        for y in [17, 26, 35] {
            m.tilt(joint, LIGHT, [x, y, 19], [13, 5, 6], [0, 0, 9 * s]);
        }
    } else {
        m.tilt(joint, LIGHT, [s * 17, 28, 6], [9, 13, 7], [0, 0, s * 17]);
    }
    m.block(joint, DARK, [x, 14, 8], [12, 9, 19]);
    m.tilt(joint, LIGHT, [x, 11, 18], [12, 6, 15], [10, 0, 0]);
    for z in [-5, 22] {
        m.block(joint, WHITE, [x, 6, z], [4, 5, 5]);
    }
    // A level blade with a rolled toe. Its central contact patch stays
    // straight even on the skater's long, strongly curved runners.
    let [edge, steel] = [WHITE, LIGHT].map(|i| m.pigment(i));
    m.surface(joint, "skate", [12, 24], |row, theta| {
        let t = row as f32 / 24.;
        let r = (PI * t).sin().max(0.).powf(0.25);
        let (down, side) = theta.sin_cos();
        let rocker = 7. * ((t - 0.73) / 0.27).max(0.).powi(2);
        let p = Vec3::new(
            x as f32 + 2.3 * side * r,
            2.6 + rocker - 2.6 * down * r,
            56. * t - 16.,
        );
        (p, edge.lerp(steel, (-down).max(0.)))
    });
}

pub(super) fn fence(m: &mut Model, name: &str) {
    let rails = match name {
        "driftpeg" => 1,
        "fencicle" => 2,
        _ => 3,
    };
    let span = 23 + 8 * rails;
    let top = 34 + 22 * rails;
    let [ice, shade, snow] = [LIGHT, DARK, WHITE].map(|i| m.pigment(i));
    // The fence goes from a lone sagging rail to an arched shelter.
    // Powder overhangs the blue ice, with a thin shadow underneath.
    for i in 0..rails {
        let height = 31 + 23 * i;
        m.surface(BODY, "snow rail", [28, 36], |row, theta| {
            let x = row as f32 / 18. - 1.;
            let r = (1. - x * x).max(0.).powf(0.2);
            let (back, up) = theta.sin_cos();
            let drift = 2.3 * (x * 7. + i as f32 * 2.).sin();
            let bow = match rails {
                1 => 4. * x * x,
                2 => 2. * (1. - x * x),
                _ => (8. + 2. * i as f32) * (1. - x * x) - 3.,
            };
            let fringe = (16. * x + i as f32).cos().max(0.).powi(4);
            let cornice = ((up - 0.24) * 4.).clamp(0., 1.);
            let y = height as f32
                + bow
                + (11. * up + drift * up.max(0.) - fringe * cornice * (1. - up) * 6.) * r;
            let p = Vec3::new(
                (span + 13) as f32 * x,
                y,
                -5. * (1. - x * x) - (11. + 5. * cornice) * back * r,
            );
            let face = shade.lerp(ice, ((up + 0.48) * 4.).clamp(0., 1.));
            (p, face.lerp(snow, ((up - 0.43) * 7.).clamp(0., 1.)))
        });
        for s in [-1, 1] {
            let x = s * (span - 15 - i * 4);
            let root = height + if rails == 3 { 3 } else { 0 };
            m.tilt(
                BODY,
                WHITE,
                [x, root + 8, -12],
                [11, 5, 7],
                [0, 0, s * (6 - 6 * rails)],
            );
            m.taper(
                BODY,
                WHITE,
                [x + 4 * s, root + 8, -15],
                [x + 5 * s, root - 3 - 2 * i, -18],
                4,
                0,
            );
            m.taper(
                BODY,
                LIGHT,
                [x, root - 2, -11],
                [x + s * 2, root - 17 - i * 2, -13],
                4,
                0,
            );
        }
    }
    let neck = 36 + 3 * rails;
    m.taper(BODY, DARK, [0, 32, -7], [0, neck, 26], 16, 14);
    m.tilt(BODY, LIGHT, [0, neck + 2, 14], [18, 15, 22], [-18, 0, 0]);
    frost_head(m, neck, rails);
    for (s, arm, _, foot, _) in SIDES {
        let x = span * s;
        let peak = top + s * (2 + rails);
        m.hinge(arm, [x, 32 + 6 * rails, 0]);
        if rails > 1 {
            // Vertical mortises keep all of the slats seated when the
            // outer ice posts swing forward to block a hit.
            m.taper(
                BODY,
                DARK,
                [x - s * 5, 29, 0],
                [x - s * 5, top - 21, 0],
                8,
                7,
            );
            m.taper(BODY, DARK, [s * 10, neck - 5, 14], [x, 31, 0], 11, 9);
            m.tilt(
                arm,
                LIGHT,
                [x - s * 4, 32, 8],
                [13, 15, 11],
                [-24, 0, -s * 21],
            );
        }
        // Split posts telescope into the planted lower legs. A bevel
        // catches light along one edge while the lee side stays blue.
        m.surface(arm, "ice post", [12, 24], |row, theta| {
            let t = row as f32 / 24.;
            let (z, side) = theta.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.21) * 12.;
            let p = Vec3::new(
                x as f32 + r * side + s as f32 * (t - 0.45) * 4.,
                14. + t * (peak - 14) as f32,
                z * 1.17 * r,
            );
            let azure = shade.lerp(ice, ((side * s as f32 + 0.86) * 1.8).clamp(0., 1.));
            let flash = ((side * s as f32 - 0.5 + 0.4 * (t * 8.).cos()).abs() * 3.).clamp(0., 1.);
            (p, azure.lerp(snow, 0.51 * (1. - flash)))
        });
        m.tilt(
            arm,
            WHITE,
            [x + 2 * s, peak - 5, 0],
            [14, 9, 16],
            [0, 0, 12 * s],
        );
        m.tilt(
            arm,
            WHITE,
            [x - 5 * s, peak - 2, -2],
            [9, 8, 12],
            [0, 0, -13 * s],
        );
        if rails == 2 {
            // Fencicle carries paired hooked spurs on its leading edges.
            m.leaf(
                arm,
                LIGHT,
                [x, peak - 8, 0],
                [x + 16 * s, peak + 15, -8],
                9,
                6,
            );
            m.leaf(
                arm,
                WHITE,
                [x, peak - 3, 3],
                [x + 13 * s, peak + 12, -3],
                6,
                5,
            );
        } else if rails == 3 {
            m.tilt(arm, DARK, [x, peak - 17, 0], [17, 10, 16], [0, 0, -s * 13]);
            m.tilt(arm, WHITE, [x, peak - 10, 2], [19, 10, 18], [0, 0, -s * 13]);
            m.taper(
                arm,
                LIGHT,
                [x + 7 * s, peak - 11, 9],
                [x + 11 * s, peak - 35, 15],
                6,
                0,
            );
            m.taper(
                arm,
                WHITE,
                [x - 5 * s, peak - 8, 14],
                [x - 7 * s, peak - 28, 18],
                6,
                0,
            );
        }
        m.taper(
            arm,
            WHITE,
            [x + s * 7, peak - 7, 9],
            [x + s * 8, peak - 20, 11],
            5,
            1,
        );
        m.taper(
            arm,
            LIGHT,
            [x - s * 4, peak - 6, 11],
            [x - s * 3, peak - 24, 14],
            4,
            0,
        );
        m.taper(foot, DARK, [x, 28 + rails * 6, 0], [x, 8, 1], 9, 11);
        m.block(foot, DARK, [x, 8, 3], [13, 8, 16]);
        m.ball(foot, LIGHT, [x, 8, 10], [15, 8, 15]);
        m.tilt(foot, WHITE, [x, 10, 15], [14, 5, 11], [11, 0, 0]);
        m.tilt(foot, WHITE, [x, 10, -8], [11, 6, 10], [-16, 0, 0]);
    }
}

fn frost_head(m: &mut Model, y: i32, rails: i32) {
    let [ice, shade, snow] = [LIGHT, DARK, WHITE].map(|i| m.pigment(i));
    let width = (17 + 2 * rails) as f32;
    // A sloping white brow runs into the cap. The eyes and nose sit low
    // on the front of the peg, clear of the snow packed onto the rails.
    m.surface(HEAD, "frost cap", [24, 24], |row, theta| {
        let t = row as f32 / 24.;
        let r = (PI * t).sin().max(0.).powf(0.61);
        let (down, side) = theta.sin_cos();
        let p = Vec3::new(
            width * side * r,
            y as f32 + 9. - 13. * t - 17. * down * r,
            9. + 41. * t,
        );
        let cap = ((0.08 - down) * 5.).clamp(0., 1.);
        let jaw = ((down - 0.38) * 2.1).clamp(0., 1.);
        (p, ice.lerp(snow, cap).lerp(shade, jaw))
    });
    for s in [-1, 1] {
        m.tilt(HEAD, WHITE, [s * 8, y + 15, 27], [12, 8, 20], [16, 0, 0]);
        if rails == 1 {
            m.tilt(
                HEAD,
                LIGHT,
                [s * 16, y + 14, 23],
                [9, 12, 8],
                [18, 0, -s * 24],
            );
            m.tilt(
                HEAD,
                DARK,
                [s * 19, y + 15, 29],
                [5, 7, 4],
                [18, 0, -s * 24],
            );
        } else {
            m.taper(
                HEAD,
                LIGHT,
                [s * 13, y + 9, 24],
                [s * (14 + 5 * rails), y + 19 + 3 * rails, 11],
                9,
                1,
            );
        }
        if rails == 3 {
            m.leaf(
                HEAD,
                LIGHT,
                [s * 10, y + 1, 24],
                [s * 32, y - 16, 24],
                11,
                7,
            );
            m.taper(HEAD, WHITE, [s * 14, y, 38], [s * 21, y - 21, 42], 6, 1);
        }
        m.taper(HEAD, WHITE, [s * 14, y + 6, 35], [s * 16, y - 11, 34], 5, 1);
        m.brow(
            [s * 11, y + 10, 43],
            if rails == 3 { LIGHT } else { WHITE },
            [10, 4, 5],
            s * (11 * rails - 8),
        );
    }
    let (lid, _) = m.eye_joints(HEAD, y + 2, 6);
    m.pair(lid, DARK, [11, y + 2, 43], [8, 8, 6]);
    m.eyes(HEAD, [0, y + 2, 47], 11, 6);
    m.tilt(HEAD, WHITE, [0, y - 5, 46], [12, 8, 11], [10, 0, 0]);
    m.block(HEAD, DARK, [0, y - 3, 55], [5, 3, 4]);
    m.pair(HEAD, WHITE, [2, y - 2, 58], [1, 1, 1]);
    let jaw = m.jaw([0, y - 9, 40]);
    m.ball(jaw, INK, [0, y - 10, 48], [9, 2, 7]);
    m.ball(jaw, LIGHT, [0, y - 12, 44], [11, 4, 10]);
}
