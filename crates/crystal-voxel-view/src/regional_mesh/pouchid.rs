//! Pouchid is a yellow lady's slipper. Its curled white hood shelters the
//! gold pouch, and two clasping leaves open as it peeks out.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LIGHT, Model, RIGHT, RIGHT_CREST, RIGHT_FOOT,
    WHITE,
};

pub(super) fn sculpt(m: &mut Model) {
    let gold = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    pouch(m, gold, white);
    hood(m, gold, white);
    face(m);
    m.tilt(BODY, DARK, [0, 39, -15], [20, 29, 11], [-15, 0, 0]);
    for (s, arm, petal, foot) in [
        (-1, LEFT, CREST, LEFT_FOOT),
        (1, RIGHT, RIGHT_CREST, RIGHT_FOOT),
    ] {
        m.hinge(petal, [s * 8, 78, -9]);
        m.hinge(arm, [s * 12, 22, 22]);
        side_petal(m, petal, s as f32, white, gold);
        leaf(m, arm, s as f32);
        // Rear bracts overlap at the stem and spread to catch the bloom.
        let green = m.pigment(DARK);
        for (reach, height, depth) in [(36., 51., 22.), (19., 68., 10.)] {
            m.surface(BODY, "sepal", [24, 20], |row, a| {
                let t = row as f32 / 20.;
                let (f, u) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.76);
                let fold = (9. * u - t + s as f32).cos();
                let p = Vec3::new(
                    reach * t * s as f32 + 16. * span * u,
                    15. + height * t,
                    -9. - depth * t + span * (8. * f - 5. + 4. * u.abs() - 1.5 * fold),
                );
                (p, green.lerp(gold, span * (0.12 + 0.1 * fold)))
            });
        }
        back_leaf(m, s as f32);
        m.tilt(foot, LIGHT, [s * 16, 8, 6], [10, 8, 13], [0, s * 28, 0]);
        for x in [18, 26] {
            m.tilt(
                foot,
                LIGHT,
                [s * x, 5, 17],
                [5, 5, 10],
                [0, s * (x - 14) * 3, 0],
            );
        }
    }
}

fn face(m: &mut Model) {
    // The column continues down into the pouch even at full extension.
    m.taper(HEAD, LIGHT, [0, 31, 6], [0, 54, 6], 10, 15);
    m.ball(HEAD, LIGHT, [0, 64, 6], [24, 23, 22]);
    m.eyes(HEAD, [0, 66, 26], 10, 4);
    m.pair(HEAD, WHITE, [15, 60, 23], [2, 1, 2]);
    let lip = m.jaw([0, 61, 25]);
    let ink = m.pigment(INK);
    m.surface(lip, "smile", [20, 12], |row, angle| {
        let t = row as f32 / 12.;
        let (front, across) = angle.sin_cos();
        let w = (PI * t).sin().max(0.).powf(0.72);
        let point = Vec3::new(
            12. * t - 6.,
            61. - 3. * w - across * 2.4 * w,
            27. + 2. * w * front,
        );
        (point, ink)
    });
    m.ball(lip, LIGHT, [0, 57, 29], [2, 1, 1]);
}

// Each section gives height, half width, depth radius, forward offset and
// the drop at the front. Traverse the outside, curl over the rim, then
// descend into the hollow. The last pole is the floor inside the cup.
fn pouch(m: &mut Model, gold: Vec3, white: Vec3) {
    let sections = [
        (7., 0., 0., 5., 0.),
        (8., 12., 13., 6., 0.),
        (11., 21., 22., 9., 0.),
        (16., 28., 29., 12., 0.),
        (22., 33., 34., 14., 0.),
        (29., 35., 36., 15., 0.),
        (36., 35., 35., 15., 1.),
        (43., 33., 31., 14., 3.),
        (49., 30., 27., 12., 5.),
        (52., 30., 26., 12., 7.),
        (53., 32., 28., 12., 7.),
        (56., 32., 28., 12., 7.),
        (58., 29., 25., 12., 7.),
        (57., 26., 22., 12., 7.),
        (54., 24., 20., 11., 7.),
        (49., 26., 22., 12., 6.),
        (41., 28., 26., 14., 3.),
        (32., 30., 29., 14., 1.),
        (24., 28., 28., 12., 0.),
        (17., 20., 21., 9., 0.),
        (14., 10., 10., 7., 0.),
        (13., 0., 0., 6., 0.),
    ];
    m.surface(
        BODY,
        "slipper",
        [80, sections.len() as u32 - 1],
        |row, angle| {
            let (y, w, depth, z, dip) = sections[row as usize];
            let (front, side) = angle.sin_cos();
            let groove = (12. * angle + 0.9 * (5. * angle).sin() + y * 0.028).cos();
            let flare = 1. + 0.024 * groove + 0.025 * front;
            // The same shallow scallops continue over the edge into
            // the throat. One side of the lip turns up toward the face.
            let lip = front
                + 0.36 * front.max(0.).powi(12)
                + 0.13 * side
                + 0.11 * (7. * angle + 0.48).cos();
            let point = Vec3::new(w * side * flare, y - dip * lip, z + depth * front * flare);
            let veins = (0.5 + 0.5 * groove).powi(4) * (0.76 + 0.24 * (7. * angle).sin());
            let streak = ((y - 13.) / 38.).clamp(0., 1.);
            let gleam = streak * (0.055 * streak + 0.22 * veins);
            let pigment = match row {
                9 => gold * 0.79,
                10 => gold.lerp(white, 0.18 + 0.21 * veins),
                11..=12 => gold.lerp(white, 0.42 + 0.21 * veins),
                13 => gold.lerp(white, 0.16),
                14.. => gold * (0.10 + 0.41 * (y - 13.) / 41.),
                _ => gold.lerp(white, gleam),
            };
            (point, pigment)
        },
    );
    // Two beads of dew sit on the projecting toe of the slipper.
    m.tilt(BODY, WHITE, [-10, 33, 50], [4, 2, 2], [0, -14, 24]);
    m.ball(BODY, WHITE, [-16, 29, 49], [1, 1, 1]);
}

// A single arch from the green mantle to the hooked tip. The gold stripe
// follows the curve on the front and back, like the two portrait views.
fn hood(m: &mut Model, gold: Vec3, white: Vec3) {
    m.surface(HEAD, "hood", [52, 38], |row, angle| {
        let t = row as f32 / 38.;
        let (front, across) = angle.sin_cos();
        let arch = (PI * t).sin().max(0.);
        let span = arch.powf(0.58);
        let width = span * (1.26 - 0.60 * t);
        let curl = (across - 0.12).powi(2);
        let point = Vec3::new(
            29. - 69. * t + 5. * arch * across,
            68. + 12. * t + 22. * arch + width * across * 14.,
            -3. + 27. * t + width * (21. * front - 7. * curl + 1.3 * (across * 8.).cos()),
        );
        let midrib = across - 0.35 + 0.31 * t;
        let stripe = (1.55 - 4.8 * midrib.abs()).clamp(0., 1.);
        let fork = (1. - 7. * (midrib.abs() - 0.67 * t).abs()).max(0.);
        (point, white.lerp(gold, stripe.max(0.44 * fork) * span))
    });
}

fn side_petal(m: &mut Model, joint: usize, side: f32, white: Vec3, gold: Vec3) {
    m.surface(joint, "petal", [32, 24], |row, angle| {
        let t = row as f32 / 24.;
        let (front, across) = angle.sin_cos();
        let arch = (PI * t).sin().max(0.);
        let width = arch.powf(0.68) * (0.77 + 0.52 * t);
        let point = Vec3::new(
            side * (4. + 44. * t),
            79. - (22. + 4. * side) * t + 7. * arch - side * across * 10. * width,
            -12. + 20. * t * t
                + width * (4. * front + 5. * across * across - 0.75 * (across * 9.).cos()),
        );
        let vein = (1. - 5. * across.abs()).max(0.);
        (point, white.lerp(gold, 0.18 + vein * width * 0.72))
    });
}

fn back_leaf(m: &mut Model, side: f32) {
    let green = m.pigment(DARK);
    let rib = green.lerp(m.pigment(LIGHT), 0.31);
    m.surface(BODY, "calyx", [28, 18], |row, angle| {
        let t = row as f32 / 18.;
        let (front, across) = angle.sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.8);
        let point = Vec3::new(
            side * (19. * t - 3.) + 15. * span * across,
            12. + 48. * t - side * span * across * 6.,
            -8. - 26. * t + span * (7. * front + 6. * across.abs() - 7.),
        );
        let stripe = (1. - 5. * across.abs()).max(0.) * span;
        let lateral = (0.5 + 0.5 * (25. * t - 7. * across.abs()).cos()).powi(4);
        (
            point,
            green.lerp(rib, 0.23 * t + 0.74 * stripe.max(lateral * 0.51)),
        )
    });
}

fn leaf(m: &mut Model, joint: usize, side: f32) {
    let green = m.pigment(DARK);
    let lime = green.lerp(m.pigment(LIGHT), 0.27);
    m.surface(joint, "bract", [32, 22], |row, angle| {
        let t = row as f32 / 22.;
        let (front, across) = angle.sin_cos();
        let width = (PI * t).sin().max(0.).powf(0.79);
        let point = Vec3::new(
            side * (3. + 29. * t + 16. * width) + 13. * width * across,
            9. + (62. + 4. * side) * t - side * 8. * width * across,
            24. - 16. * t
                + width * (15. + 10. * front - side * 11. * across - 6. * t + 1.6 * across.abs()),
        );
        let rib = (1. - 6. * across.abs()).max(0.);
        let veins = (0.5 + 0.5 * (24. * t - 7. * across.abs()).cos()).powi(4);
        (
            point,
            green.lerp(lime, 0.24 * t + width * rib.max(0.43 * veins) * 0.71),
        )
    });
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Transform, Vec3};

    use super::{BODY, HEAD};
    use crate::regional_species::tests::fixture;
    use crate::species_rig::{Clip, Playback};

    #[test]
    fn the_slipper_uses_the_portraits_gold_and_the_clasping_leaves_use_green() {
        // The fixture assigns red and blue to the two pigment slots. A
        // white glint adds equal amounts of all three color channels.
        let rig = fixture("pouchid");
        for (part, pigment) in [("/slipper-", 0), ("/bract-", 2), ("/calyx-", 2)] {
            let mut count = 0;
            for surface in rig.anatomy.iter().filter(|p| p.name.contains(part)) {
                for color in &rig.neutral.colors[surface.vertices.clone()] {
                    assert!(color[pigment] > color[2 - pigment], "{part} {color:?}");
                    if pigment == 0 {
                        assert_eq!(color[1], color[2], "pouch highlights must come from white");
                    }
                }
                count += 1;
            }
            assert_eq!(count, if pigment == 0 { 1 } else { 2 });
        }
    }

    #[test]
    fn the_slipper_has_a_recessed_throat_and_a_projecting_toe() {
        let rig = fixture("pouchid");
        let lip = rig
            .anatomy
            .iter()
            .find(|part| part.name.contains("/slipper-"))
            .expect("Pouchid's dew pouch");
        let points = &rig.neutral.positions[lip.vertices.clone()];
        let toe = points
            .iter()
            .map(|p| p[2])
            .fold(f32::NEG_INFINITY, f32::max);
        let rim = points
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let inside = points.last().expect("floor of pouch");
        assert!(toe - inside[2] > 0.3);
        assert!(rim - inside[1] > 0.3);
        // The inner and outer walls face opposite directions at the front.
        for direction in [-1., 1.] {
            assert!(lip.vertices.clone().any(|i| {
                let [x, y, z] = rig.neutral.positions[i];
                x.abs() < 0.05
                    && y < rim - 0.12
                    && z > inside[2] + 0.15
                    && rig.neutral.normals[i][2] * direction > 0.8
            }));
        }
    }

    #[test]
    fn the_face_ducks_into_the_pouch_then_the_petals_lift() {
        let rig = fixture("pouchid");
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut sample = |t| {
            rig.sample_into(
                Clip::Idle,
                t * rig.clip(Clip::Idle).duration,
                Playback::Loop,
                &mut pose,
            )
            .expect("idle pose");
            let height = pose[HEAD].translation.y - pose[BODY].translation.y;
            let spread = (pose[super::RIGHT_CREST].rotation * Vec3::X).y
                - (pose[super::CREST].rotation * Vec3::X).y;
            (height, spread)
        };
        let (rest, _) = sample(0.);
        let (low, closed) = sample(0.55);
        let (high, open) = sample(0.71);
        assert!(rest - low > 0.06 && high > rest);
        assert!(open - closed > 0.5);
    }
}
