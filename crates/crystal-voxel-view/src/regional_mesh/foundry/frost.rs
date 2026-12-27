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
    let rails = match name { "driftpeg" => 1, "fencicle" => 2, _ => 3 };
    let span = 23 + 8 * rails;
    let neck = 36 + 3 * rails;
    m.eye_joints(HEAD, neck + 2, 6);
    m.jaw([0, neck - 9, 40]);
    for (s, arm, _, _, _) in SIDES {
        m.hinge(arm, [s * span, 32 + 6 * rails, 0]);
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 11, neck + 10, 43]);
    }
    super::super::starter_sculpts::append(m, name);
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
