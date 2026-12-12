//! Slipperina's lavender hood and Cyprielle's pink-veined crown.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LEFT_FOOT, LIGHT, Model, RIGHT_FOOT, SIDES, WHITE};

/// Trace the stem continuously through its bends. Every section turns
/// with the tangent, including the nearly horizontal trailing root.
fn stem(m: &mut Model, joint: usize, curve: [[f32; 3]; 4], [base, pinch, tip]: [f32; 3]) {
    let [a, b, c, d] = curve.map(Vec3::from_array);
    let green = m.pigment(DARK);
    let white = m.pigment(WHITE);
    m.surface(joint, "stem", [16, 22], |row, angle| {
        let t = row as f32 / 22.;
        let ab = a.lerp(b, t);
        let bc = b.lerp(c, t);
        let cd = c.lerp(d, t);
        let lower = ab.lerp(bc, t);
        let upper = bc.lerp(cd, t);
        let tangent = upper - lower;
        let across = Vec3::new(tangent.y, -tangent.x, 0.).normalize();
        let (front, side) = angle.sin_cos();
        let arch = (PI * t).sin().max(0.);
        let cap = (6. * arch).min(1.).sqrt();
        let radius = (base + (tip - base) * t - pinch * arch) * cap;
        let point = lower.lerp(upper, t) + radius * (side * across + front * Vec3::Z);
        let stripe = (1. - 4. * (side - 0.28).abs()).max(0.);
        (point, green.lerp(white, 0.092 * stripe))
    });
}

/// Fold a bract lengthwise so its central ridge catches light from the back.
fn bract(m: &mut Model, joint: usize, from: [f32; 3], to: [f32; 3], [width, depth, bow]: [f32; 3]) {
    let start = Vec3::from_array(from);
    let end = Vec3::from_array(to);
    let direction = end - start;
    let across = Vec3::new(direction.y, -direction.x, 0.).normalize();
    let green = m.pigment(DARK);
    let white = m.pigment(WHITE);
    m.surface(joint, "bract", [24, 16], |row, angle| {
        let t = row as f32 / 16.;
        let (front, side) = angle.sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.78);
        let fold = bow + depth * (front + 0.70 * side.abs());
        let point = start.lerp(end, t) + span * (width * side * across + fold * Vec3::Z);
        let rib = (1. - 5. * side.abs()).max(0.);
        (point, green.lerp(white, 0.09 * rib * span))
    });
}

/// Sweep up the toe and roll the rim inward. The stems penetrate the
/// recessed floor so there is no gap around the root as it lifts.
fn slipper(m: &mut Model, foot: usize, side: f32, center: [f32; 3]) {
    let center = Vec3::from_array(center);
    let (turn, forward) = (side * 0.59).sin_cos();
    let light = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    let ink = m.pigment(INK);
    // Height, half-width, depth, forward offset and dip at the toe.
    let sections = [
        (-8., 0., 0., 3., 0.),
        (-7.7, 4., 7., 3., 0.),
        (-6.4, 7., 12., 3., 0.),
        (-4., 9., 15., 3., 0.),
        (-1., 10., 17., 3., -0.6),
        (2., 10., 17.5, 3., -0.8),
        (4., 9.5, 17., 2.5, -0.6),
        (6., 8.7, 15., 1., 0.4),
        (7., 7.5, 13., 0., 1.7),
        (8., 7.7, 13.3, 0., 2.4),
        (9.4, 7.6, 13., 0., 2.5),
        (10., 6.2, 11.6, -0.5, 2.5),
        (9., 5., 10., -1., 2.5),
        (7., 4.8, 9.6, -1., 2.5),
        (4., 5.3, 10., -1., 1.8),
        (1., 5., 9., -0.5, 1.3),
        (-1., 4., 7., 0., 0.4),
        (-2., 0., 0., 0., 0.),
    ];
    m.surface(
        foot,
        "slipper",
        [40, sections.len() as u32 - 1],
        |row, angle| {
            let (y, w, depth, offset, dip) = sections[row as usize];
            let (front, across) = angle.sin_cos();
            let flute = (8. * angle + 0.07 * y).cos();
            let x = w * across * (1. + 0.022 * flute + 0.08 * front);
            let z = offset + depth * front * (1. + 0.025 * flute);
            let point = center
                + Vec3::new(
                    x * forward + z * turn,
                    y - dip * (front + 0.23 * across * side + 0.12 * flute),
                    z * forward - x * turn,
                );
            let vein = (0.5 + 0.5 * flute).powi(4);
            let color = match row {
                8 => light.lerp(ink, 0.16),
                10..=11 => light.lerp(white, 0.48 + 0.26 * vein),
                12 => light.lerp(ink, 0.18),
                13.. => ink.lerp(light, 0.065),
                _ => light.lerp(white, (0.13 + 0.36 * vein) * ((y + 1.) / 9.).clamp(0., 1.)),
            };
            (point, color)
        },
    );
    bract(
        m,
        foot,
        (center + Vec3::new(-3. * side, 5., -6.)).to_array(),
        (center + Vec3::new(-15. * side, -3., -14.)).to_array(),
        [4.3, 3.7, -2.],
    );
}

pub(super) fn slipperina(m: &mut Model) {
    stem(
        m,
        BODY,
        [
            [-5., 34., 1.],
            [-12., 44., -2.],
            [12., 50., 0.],
            [1., 70., 4.],
        ],
        [5.2, 1.1, 5.8],
    );
    stem(
        m,
        LEFT_FOOT,
        [
            [-6., 43., 0.],
            [0., 28., 6.],
            [-17., 27., 6.],
            [-15., 5., 8.],
        ],
        [4.7, 0.35, 3.2],
    );
    stem(
        m,
        RIGHT_FOOT,
        [
            [-8., 40., 1.],
            [14., 36., -9.],
            [20., 48., -12.],
            [19., 20., -10.],
        ],
        [4.8, 0.4, 3.2],
    );
    slipper(m, LEFT_FOOT, -1., [-16., 8., 9.]);
    slipper(m, RIGHT_FOOT, 1., [20., 23., -10.]);
    bract(m, BODY, [-3., 47., 1.], [-15., 32., -13.], [6., 4., -2.]);
    m.ball(HEAD, LIGHT, [0, 69, 5], [16, 15, 15]);
    m.eyes(HEAD, [0, 68, 18], 7, 5);
    let lip = m.jaw([0, 64, 15]);
    m.ball(lip, INK, [0, 62, 18], [3, 2, 2]);
    m.pair(HEAD, WHITE, [10, 64, 15], [2, 1, 2]);
    hood(m);
    for (s, arm, tip, _, _) in SIDES {
        m.hinge(arm, [1, 51, 2]);
        m.hinge(tip, [18 * s, 58 - 4 * s, 6]);
        let side = s as f32;
        let y = 58. - 4. * side;
        bract(
            m,
            arm,
            [1., 50., 2.],
            [26. * side, y + 4., 6.],
            [7.5, 6., 2.],
        );
        bract(
            m,
            arm,
            [2., 48., 2.],
            [17. * side, 67., -14.],
            [8., 6., -2.],
        );
        bract(
            m,
            HEAD,
            [0., 61., -4.],
            [13. * side, 82., -15.],
            [9., 6., -2.],
        );
        hanging_petal(m, tip, side, y);
    }
}

fn hood(m: &mut Model) {
    let lavender = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    // One low point and one high shoulder frame the eyes. A rolled edge
    // projects beyond the face at the front and curls inward at the back.
    m.surface(CREST, "hood", [56, 32], |row, angle| {
        let t = row as f32 / 32.;
        let (front, across) = angle.sin_cos();
        let arch = (PI * t).sin().max(0.);
        let span = arch.powf(0.69);
        let pleat = (6. * angle + 2.4 * t).cos();
        let point = Vec3::new(
            -28. + 61. * t,
            81. - 18. * t + 16. * arch + span * (-14. * across - 3. * front * front),
            4. + 7. * t + span * (17. * front + 2. * pleat + 5. * across),
        );
        let glint = (1. - 4. * (across + 0.25).abs()).max(0.);
        let crease = (0.5 + 0.5 * pleat).powi(3);
        let sheen = 0.23 * crease + 0.39 * glint * front.abs();
        (point, lavender.lerp(white, span * sheen))
    });
    m.surface(CREST, "hood-fold", [40, 26], |row, angle| {
        let t = row as f32 / 26.;
        let (front, across) = angle.sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.71);
        let point = Vec3::new(
            15. - 26. * t + span * 18. * across,
            63. + 36. * t + span * 7. * across,
            -9. + 10. * t + span * (8. * front - 9. + 6. * across.abs()),
        );
        let rib = (1. - 3.5 * (across + 0.18).abs()).max(0.);
        (point, lavender.lerp(white, span * (0.06 + 0.44 * rib)))
    });
    bract(m, CREST, [0., 85., -4.], [27., 58., -8.], [12., 7., -1.]);
}

/// A narrow lavender midrib follows the fluted white blade on both faces.
fn hanging_petal(m: &mut Model, joint: usize, side: f32, y: f32) {
    let lavender = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    m.surface(joint, "petal", [44, 30], |row, angle| {
        let t = row as f32 / 30.;
        let (front, across) = angle.sin_cos();
        let arch = (PI * t).sin().max(0.);
        let span = arch.powf(0.67) * (0.68 + 0.74 * t);
        let fold = (9. * across - t + 0.62 * side).cos();
        let point = Vec3::new(
            side * (15. + 25. * t + 6. * arch + 4. * side * t * t) - 9.2 * span * across,
            y + 2. - (36. - 3. * side) * t - side * 6.8 * span * across,
            6. + 7. * t * t + span * (5.6 * front + 6. * across * across - 1.1 * fold),
        );
        let rib = (1.3 - 5. * across.abs()).clamp(0., 1.);
        let shadow = 0.13 * (0.5 + 0.5 * fold).powi(3);
        (
            point,
            white.lerp(lavender, (1. - 0.16 * t) * rib + shadow * (1. - rib)),
        )
    });
}

pub(super) fn cyprielle(m: &mut Model) {
    stem(
        m,
        BODY,
        [[1., 32., 0.], [-8., 48., 0.], [6., 53., 2.], [0., 71., 3.]],
        [7.5, 0.6, 5.],
    );
    m.leaf(BODY, LIGHT, [0, 59, 7], [-1, 46, 8], 4, 3);
    m.ball(HEAD, DARK, [0, 70, 5], [17, 14, 15]);
    let lip = m.jaw([0, 66, 15]);
    m.ball(lip, INK, [0, 64, 18], [4, 2, 2]);
    m.ball(lip, LIGHT, [0, 63, 19], [2, 1, 1]);
    let (lid, _) = m.eye_joints(HEAD, 70, 4);
    let white = m.pigment(WHITE);
    for s in [-1, 1] {
        // Slanted, pointed outer corners follow the curve of the face.
        let side = s as f32;
        m.surface(lid, "eye-white", [16, 14], |row, angle| {
            let t = row as f32 / 14.;
            let (front, across) = angle.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.73);
            let point = Vec3::new(
                side * (3. + 11. * t),
                67. + 6.5 * t - side * 4.6 * across * span,
                19. - 7.5 * t * t + 2.35 * front * span,
            );
            (point, white)
        });
        m.eye(HEAD, [s * 7, 70, 20], 4);
        m.tilt(
            HEAD,
            LIGHT,
            [s * 12, 65, 14],
            [3, 1, 2],
            [0, s * 31, s * 22],
        );
    }
    crown(m);
    for (s, arm, tip, crest, foot) in SIDES {
        m.hinge(arm, [s * 4, 54, 2]);
        m.hinge(tip, [s * 40, 53 - s * 9, 11]);
        m.hinge(crest, [s * 7, 78, -1]);
        let side = s as f32;
        lateral_petal(m, crest, side);
        m.leaf(crest, LIGHT, [11 * s, 73, -3], [20 * s, 54, 2], 7, 6);
        bract(
            m,
            HEAD,
            [0., 77., -5.],
            [16. * side, 57., -13.],
            [7., 6., -1.],
        );
        stem(
            m,
            foot,
            [
                [-3. * side, 46., 2.],
                [-2. * side, 28., 13.],
                [24. * side, 26., 3.],
                [21. * side, 5., 7.],
            ],
            [4.2, 0.38, 3.3],
        );
        slipper(m, foot, side, [22. * side, 8., 8.]);
        lower_petals(m, side);
        m.hinge(tip, [s * 40, 54 - s * 9, 11]);
        tendril(m, arm, tip, side);
    }
}

/// The midrib forks twice on its way out from the green column.
/// Both faces share this pattern through the turning edge of the petal.
fn ribs(t: f32, across: f32) -> f32 {
    let center = (1.44 - across.abs() * 4.2).clamp(0., 1.);
    let inner = (1.2 - (across.abs() - t * 0.78).abs() * 5.2).clamp(0., 1.);
    let outer = (1.1 - (across.abs() - t * 1.35).abs() * 6.2).clamp(0., 1.);
    center.max(0.9 * inner).max(0.68 * outer) * (1. - t.powi(4))
}

fn crown(m: &mut Model) {
    let pink = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    // Turn the sections through a quarter circle as the tip hooks over.
    m.surface(CREST, "standard", [52, 36], |row, angle| {
        let t = row as f32 / 36.;
        let (front, across) = angle.sin_cos();
        let (rise, lateral) = (1.63 * t).sin_cos();
        let arch = (PI * t).sin().max(0.);
        let span = arch.powf(0.68) * (1.27 - 0.54 * t);
        let fold = (9. * across).cos();
        let point = Vec3::new(
            3. + 14. * arch - 36. * t * t + span * 16. * across * lateral,
            75. + 28. * t + 14. * arch - 6. * t.powi(9) + span * 16. * across * rise,
            -2. + 11. * t * t + span * (8. * front + 5. * across * across - 1.3 * fold),
        );
        (point, white.lerp(pink, ribs(t, across)))
    });
    bract(m, CREST, [1., 71., -4.], [4., 99., -10.], [6., 5., -2.]);
}

fn lateral_petal(m: &mut Model, joint: usize, side: f32) {
    let pink = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    m.surface(joint, "petal", [40, 26], |row, angle| {
        let t = row as f32 / 26.;
        let (front, across) = angle.sin_cos();
        let arch = (PI * t).sin().max(0.);
        let span = arch.powf(0.76) * (0.8 + 0.52 * t);
        let point = Vec3::new(
            side * (4. + 36. * t + 4. * arch) - 4. * across * span,
            79. - 16. * t + 6. * arch - side * 12. * across * span,
            -2. + 8. * t * t + span * (6. * front + 6. * across * across - (10. * across).cos()),
        );
        (point, white.lerp(pink, ribs(t, across)))
    });
}

fn lower_petals(m: &mut Model, side: f32) {
    let pink = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    // Wide, recurved pink lips flank a second pair folded behind
    // the crossed roots. A dark sepal cups the base of each lip.
    bract(
        m,
        BODY,
        [0., 51., 0.],
        [39. * side, 23., -13.],
        [12., 7., -5.],
    );
    bract(
        m,
        BODY,
        [0., 54., -3.],
        [26. * side, 31., -24.],
        [6., 5., -6.],
    );
    m.surface(BODY, "lip", [40, 26], |row, angle| {
        let t = row as f32 / 26.;
        let (front, across) = angle.sin_cos();
        let arch = (PI * t).sin().max(0.);
        let span = arch.powf(0.61) * (0.5 + 1.02 * t);
        let fold = (8. * across + 0.65 * t).cos();
        let point = Vec3::new(
            side * (1. + 43. * t) - 8.5 * across * span,
            49. - (26. + 4. * side) * t - 3. * arch - side * 12.4 * across * span,
            -3. + 9. * t * t + span * (8. * front + 4. * across * across - 1.25 * fold),
        );
        let glint = (1. - 3.2 * (side * across + 0.32).abs()).max(0.);
        let vein = (0.5 + 0.5 * fold).powi(3);
        (point, pink.lerp(white, span * (0.59 * glint + 0.11 * vein)))
    });
    m.surface(BODY, "rear-petal", [32, 22], |row, angle| {
        let t = row as f32 / 22.;
        let (front, across) = angle.sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.61) * (0.68 + 0.68 * t);
        let point = Vec3::new(
            side * (2. + 14. * t) - 12. * span * across,
            48. - 28. * t - side * 6. * span * across,
            -3. - 24. * t + span * (7. * front + 4. * across.abs() - 3.),
        );
        let vein = (1. - 4. * across.abs()).max(0.);
        (point, pink.lerp(white, 0.40 * vein * span))
    });
}

fn tendril(m: &mut Model, arm: usize, tip: usize, side: f32) {
    let y = 54. - side * 9.;
    stem(
        m,
        arm,
        [
            [0., 54., 1.],
            [11. * side, 61. - side * 8., 8.],
            [22. * side, y - 2., 9.],
            [44. * side, y - 1., 11.],
        ],
        [4., 1.35, 5.],
    );
    let green = m.pigment(DARK);
    let white = m.pigment(WHITE);
    m.surface(tip, "curl", [20, 32], |row, angle| {
        let t = row as f32 / 32.;
        let (front, across) = angle.sin_cos();
        let (rise, reach) = (PI * (1.52 * t - 0.61)).sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.36);
        let width = (7.8 - 6.9 * t) * span;
        let radius = 12. - 4. * t + side * width * across;
        let point = Vec3::new(
            side * (41. + radius * reach),
            y + 10. + radius * rise,
            11. + 8. * t + width * front,
        );
        let ridge = (1. - 4. * (across + 0.28 * side).abs()).max(0.);
        (point, green.lerp(white, 0.08 * span * ridge))
    });
}
