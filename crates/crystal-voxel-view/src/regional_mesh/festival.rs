//! State Fair food, winter clothing, paper sculpture and rhythm.

mod crafts;

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_TIP, LIGHT, Model, RIGHT, RIGHT_FOOT,
    RIGHT_TIP, WHITE,
};

const SIDES: [(i32, usize, usize, usize); 2] = [
    (-1, LEFT, LEFT_TIP, LEFT_FOOT),
    (1, RIGHT, RIGHT_TIP, RIGHT_FOOT),
];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "flapip" | "stackajack" => griddle(m, name),
        "totlit" | "casserogre" => hotdish(m, name),
        "curdlet" | "squeakurd" => curd(m, name),
        "berryboo" | "muffiend" => muffin(m, name),
        "mitwist" | "mispair" | "shawlter" => crafts::mittens(m, name),
        "jotlet" | "memofold" | "recallisk" => crafts::paper(m, name),
        "doughlin" | "crumcone" | "pailbaron" => cookies(m, name),
        "pipulse" | "cadenset" | "valorythm" => rhythm(m, name),
        "chislet" | "buttermuse" => crafts::butter(m, name),
        "pipcorn" | "pufflare" | "popummel" => popcorn(m, name),
        _ => return false,
    }
    true
}

fn stance(m: &mut Model, span: i32) {
    let light = m.pigment(LIGHT);
    let dark = m.pigment(DARK);
    for (s, _, _, foot) in SIDES {
        m.taper(foot, DARK, [s * span / 2, 30, 0], [s * span, 8, 5], 9, 8);
        // A low, flared toe rolls up to meet a much narrower ankle.
        let side = s as f32;
        m.surface(foot, "toe", [32, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, u) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.46) * (1.16 - 0.36 * t);
            let dx = 11.8 * u * r * (1. + 0.22 * f);
            let dz = 17. * f * r + 8. - 10. * t;
            let p = Vec3::new(
                side * span as f32 + 0.92 * dx + 0.39 * side * dz,
                t * (17. - 4. * f * r),
                8. + 0.92 * dz - 0.39 * side * dx,
            );
            (p, light.lerp(dark, 0.44 * (1. - 4. * t).max(0.)))
        });
    }
}

fn face(m: &mut Model, y: i32, z: i32, [width, bend]: [f32; 2]) {
    m.eyes(HEAD, [0, y, z], 11, 6);
    smile(m, [y - 8, z], width, bend);
}

fn smile(m: &mut Model, [y, z]: [i32; 2], width: f32, bend: f32) {
    let lip = m.jaw([0, y, z - 3]);
    let ink = m.pigment(INK);
    let tint = m.pigment(LIGHT);
    m.surface(lip, "mouth", [18, 14], |row, a| {
        let t = row as f32 / 14.;
        let (f, x) = a.sin_cos();
        let w = (PI * t).sin().max(0.).powf(0.63);
        let point = Vec3::new(
            width * (2. * t - 1.),
            y as f32 + 1.5 * (t - 0.5) - w * (bend + 2.7 * x),
            z as f32 - 2. + w * (2.6 + 2.6 * f),
        );
        let tongue = ((x - 0.3) * 2.3).clamp(0., 1.) * w;
        (point, ink.lerp(tint, 0.68 * tongue))
    });
}

fn griddle(m: &mut Model, name: &str) {
    let tall = name == "stackajack";
    // Actual baked porous crumb, irregular toasted rims and maple
    // syrup drape on three offset cake layers. Keep original native
    // arm/wrist, butter crest, feet and facial expression owners.
    for (s, arm, tip, _) in SIDES {
        m.hinge(arm, [s * 25, 43, 1]);
        m.hinge(tip, [s * 55, 37, 9]);
    }
    super::starter_sculpts::append(m, name);
    let y = if tall { 69 } else { 52 };
    let z = if tall { 37 } else { 17 };
    if tall {
        for s in [-1, 1] {
            m.brow([s * 12, 76 + s, 34], WHITE, [10, 4, 6], s * 20 - 6);
        }
    }
    face(m, y, z, if tall { [9., -0.7] } else { [8., 3.4] });
}
fn hotdish(m: &mut Model, name: &str) {
    let large = name == "casserogre";
    let w = if large { 32 } else { 21 };
    stance(m, w - 4);
    let crust = m.pigment(DARK);
    let gold = m.pigment(LIGHT);
    m.surface(BODY, "crust", [48, 26], |row, a| {
        let t = row as f32 / 26.;
        let (f, x) = a.sin_cos();
        let seam = (8. * a + 9. * t).cos() * (5. * a - 16. * t).sin();
        let fleck = (0.5 + 0.5 * (17. * a + 7. * t).cos()).powi(3)
            * (0.5 + 0.5 * (39. * t - 4. * a).cos()).powi(3);
        let r = (PI * t).sin().max(0.).powf(0.52) * (w as f32 + 6. + 3. * seam + 3.5 * fleck);
        let point = Vec3::new(r * x, 8. + 66. * t, r * f);
        (
            point,
            crust.lerp(gold, (t + 0.21 * seam + 0.55 * fleck).clamp(0., 1.)),
        )
    });
    m.tilt(
        HEAD,
        LIGHT,
        [0, 54, 6],
        [w + 1, 27, w],
        [0, 0, if large { 0 } else { 14 }],
    );
    if large {
        m.eyes(HEAD, [0, 56, w + 5], 11, 6);
    } else {
        face(m, 56, w + 5, [7., 2.5]);
    }
    for (s, arm, tip, _) in SIDES {
        if large {
            m.hinge(tip, [s * 36, 37, 8]);
            m.brow([s * 12, 64, 34], DARK, [10, 3, 5], s * 27);
            m.tilt(arm, LIGHT, [s * w, 43, 0], [16, 25, 17], [0, 0, 31 * s]);
            m.tilt(
                tip,
                DARK,
                [s * (w + 9), 30, 11],
                [14, 17, 15],
                [0, 0, -23 * s],
            );
        } else {
            m.leaf(arm, LIGHT, [s * 11, 39, -3], [s * 30, 32, 13], 9, 8);
            m.tilt(tip, DARK, [s * 26, 35, 6], [5, 7, 6], [0, 0, -16 * s]);
        }
        for i in 0..3 {
            // A few unbroken potato ridges stand proud of the crust.
            m.surface(HEAD, "crisp", [20, 14], |row, a| {
                let t = row as f32 / 14.;
                let (f, u) = a.sin_cos();
                let cut = (6. * a + 3. * t + i as f32).cos();
                let r = (1. - (2. * t - 1.).powi(4)).max(0.).sqrt() * (9. + 1.3 * cut);
                let point = Vec3::new(
                    s as f32 * (w as f32 - 6. * t - 3.) + r * u,
                    (34 + 12 * i) as f32 + 21. * t,
                    -12. + r * f + (3 * s * i) as f32,
                );
                (point, gold.lerp(crust, 0.21 * (1. - cut)))
            });
            if large {
                // Irregular edges and a toasted top on each baked tot.
                m.surface(CREST, "tot", [24, 16], |row, a| {
                    let t = row as f32 / 16.;
                    let (f, x) = a.sin_cos();
                    let ridge = (6. * a + 13. * t + i as f32).sin();
                    let r = (1. - (2. * t - 1.).powi(6)).max(0.).powf(0.42) * (10.8 + 0.9 * ridge);
                    let point = Vec3::new(
                        (s * (12 + i * 5)) as f32 + 3. * s as f32 * t + x * r,
                        (67 - i * 6) as f32 + 27. * t,
                        (1 - i * 13) as f32 + r * f,
                    );
                    (
                        point,
                        gold.lerp(crust, 0.11 * (1. + ridge) + 0.43 * t.powi(4)),
                    )
                });
                m.ball(tip, LIGHT, [s * (w + 2 + 6 * i), 26, 24], [5, 9, 5]);
            }
        }
    }
    if large {
        let jaw = m.jaw([0, 50, 30]);
        m.block(jaw, INK, [0, 44, 37], [16, 7, 4]);
        for x in [-12, -4, 4, 12] {
            m.taper(HEAD, WHITE, [x, 51, 41], [x, 44, 41], 4, 0);
        }
    }
}

fn curd(m: &mut Model, name: &str) {
    let fighter = name == "squeakurd";
    // Authored pressed dairy curds have actual uneven folds and pores;
    // the adult batter fists grow thumb, knuckle and crust relief. Native
    // jaw/eyes and the original stance, arm, tip and crest owners remain.
    if fighter {
        for (s, _, tip, _) in SIDES {
            m.hinge(tip, [s * 33, 38, 9]);
        }
    }
    super::starter_sculpts::append(m, name);
    face(m, 60, 25, if fighter { [8., -1.] } else { [6., 2.7] });
}
fn muffin(m: &mut Model, name: &str) {
    let baked = name == "muffiend";
    stance(m, 19);
    if baked {
        let paper = m.pigment(LIGHT);
        let berry = m.pigment(DARK);
        m.surface(BODY, "wrapper", [64, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, x) = a.sin_cos();
            let pleat = (16. * a).cos();
            let r =
                (23. + 12. * t + 1.8 * pleat) * (1. - (2. * t - 1.).powi(18)).max(0.).powf(0.37);
            (
                Vec3::new(x * r, 14. + 42. * t + 2.8 * pleat * t, f * r),
                paper.lerp(berry, 0.53 * (0.5 + 0.5 * pleat)),
            )
        });
        m.surface(HEAD, "split-top", [52, 26], |row, a| {
            let t = row as f32 / 26.;
            let (f, x) = a.sin_cos();
            let ridge = (6. * a + 2. * t).sin();
            let span = (PI * t).sin().max(0.).powf(0.6);
            let point = Vec3::new(
                x * span * (42. + 2. * ridge),
                39. + 47. * t + span * ridge * 3.,
                f * span * 35.,
            );
            let freckle = (0.5 + 0.5 * (11. * a + 5. * t).cos()).powi(5)
                * (0.5 + 0.5 * (21. * t - 2. * a).sin()).powi(4);
            (
                point,
                paper.lerp(berry, 0.11 * (1. + ridge) + 0.7 * freckle),
            )
        });
        let jaw = m.jaw([0, 58, 28]);
        m.tilt(jaw, INK, [0, 55, 33], [22, 7, 4], [0, 0, -5]);
        for s in [-1, 1] {
            m.brow([s * 14, 75 + s, 25], DARK, [9, 3, 6], s * 23 - 6);
        }
        for i in -2..=2 {
            m.taper(HEAD, WHITE, [i * 8, 60, 35], [i * 8, 52, 35], 4, 0);
            m.ball(CREST, DARK, [i * 14, 80 - i * i * 2, 8 - i * i * 6], [9; 3]);
        }
        m.eyes(HEAD, [0, 69, 31], 13, 5);
    } else {
        let blue = m.pigment(LIGHT);
        let indigo = m.pigment(DARK);
        let white = m.pigment(WHITE);
        m.surface(HEAD, "blueberry", [44, 28], |row, a| {
            let t = row as f32 / 28.;
            let (f, x) = a.sin_cos();
            let span = (PI * t).sin().max(0.).sqrt();
            let r = span * (32.7 + 0.9 * (6. * a).cos());
            let point = Vec3::new(x * r, 12. + 66. * t, r * f);
            let bloom = (1. - ((t - 0.8) * 14.).powi(2) - ((x + 0.54) * 5.).powi(2)).max(0.);
            (
                point,
                blue.lerp(indigo, 0.78 * (1. - t).powi(3))
                    .lerp(white, 0.88 * bloom),
            )
        });
        for s in [-1, 1] {
            m.tilt(BODY, DARK, [s * 12, 29, -18], [16, 20, 15], [0, 0, -s * 31]);
            m.leaf(CREST, DARK, [0, 64, 0], [s * 22, 88, -5], 7, 7);
        }
        face(m, 46, 31, [6., 2.4]);
        for i in -2..=2 {
            m.leaf(
                CREST,
                DARK,
                [0, 68, 0],
                [i * 11, 91 - 4 * i * i, i * 6],
                8,
                9,
            );
        }
    }
    let bloom = m.pigment(LIGHT);
    let berry = m.pigment(DARK);
    for (s, arm, tip, _) in SIDES {
        m.hinge(tip, [36 * s, 36, 12]);
        m.taper(arm, DARK, [s * 20, 36, 4], [s * 42, 36, 16], 7, 9);
        // A five-lobed calyx folds into the end of each blueberry.
        m.surface(tip, "calyx", [40, 20], |row, a| {
            let t = row as f32 / 20.;
            let (f, u) = a.sin_cos();
            let span = (PI * t).sin().max(0.);
            let crown = (0.5 + 0.5 * (5. * a).cos()).powi(2);
            let r = (12. + 1.5 * crown) * span;
            let p = Vec3::new(
                s as f32 * (39. + 5. * t) + u * r,
                36. - f * r,
                19. - 10. * (PI * t).cos() + span * (3. + 2. * crown),
            );
            let star = ((t - 0.79) * 10. + 1.4 * crown).clamp(0., 1.);
            (p, berry.lerp(bloom, 0.8 * star))
        });
    }
}

fn cookies(m: &mut Model, name: &str) {
    let cone = name != "doughlin";
    let pail = name == "pailbaron";
    if cone {
        let z = if pail { 32 } else { 25 };
        m.eye_joints(HEAD, 43, 6);
        m.jaw([0, 35, z - 1]);
    } else {
        m.eye_joints(HEAD, 57, 6);
        m.jaw([0, 49, 26]);
    }
    for (s, _, tip, _) in SIDES {
        m.hinge(tip, [s * 30, 37, 1]);
    }
    super::starter_sculpts::append(m, name);
}

fn rhythm(m: &mut Model, name: &str) {
    let n = match name {
        "pipulse" => 1,
        "cadenset" => 2,
        _ => 3,
    };
    let y = if n == 1 { 52 } else { 69 };
    // The exact source evolution owns one/two beat paddles, two/four
    // arms and a living paired-lobe body. All mesh parts remain bound
    // to the same native pulse gesture, gaze and moving hand joints.
    for (s, arm, tip, _) in SIDES {
        m.hinge(arm, [s * 15, 44, 0]);
        m.hinge(tip, [s * 34, 35, 9]);
    }
    m.hinge(CREST, [4, y + 12, 3]);
    super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, y, 6);
    m.pair(lid, WHITE, [12, y, 20], [7, 8, 5]);
    m.eyes(HEAD, [0, y, 26], 12, 6);
    let jaw = m.jaw([0, y - 6, 23]);
    m.taper(jaw, DARK, [0, y - 6, 24], [0, y - 9, 30], 4, 2);
    if n > 1 {
        for side in [-1, 1] {
            m.brow([side * 12, y + 7, 23], LIGHT, [8, 2, 4], side * 18);
        }
    }
}

fn popcorn(m: &mut Model, name: &str) {
    let stage = match name { "pipcorn" => 0, "pufflare" => 1, _ => 2 };
    m.eye_joints(HEAD, 49, 6);
    m.jaw([0, 41, 22]); // exact original face(m,49,25) -> smile pivot
    for (s, _, tip, _) in SIDES {
        if stage > 0 { m.hinge(tip, [s * 28, 43, 6]); }
        if stage == 2 {
            let brow = if s < 0 {
                crate::regional_species::LEFT_BROW
            } else {
                crate::regional_species::RIGHT_BROW
            };
            m.hinge(brow, [s * 11, 57, 23]);
        }
    }
    super::starter_sculpts::append(m, name);
}

#[cfg(test)]
mod native_identity_tests {
    use super::*;
    use crate::regional_mesh::Gaze;

    fn model(name: &str) -> Model {
        let mut m = Model::new(
            [[255, 255, 255], [247, 194, 91], [34, 75, 146], [0, 0, 0]],
            Gaze::for_species(name),
        );
        assert!(sculpt(&mut m, name));
        m.finish();
        assert_eq!(m.owners.len(), m.mesh.positions.len());
        assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        m
    }

    fn count(m: &Model, label: &str) -> usize {
        m.parts
            .iter()
            .filter(|p| p.name.contains(&format!("/{label}-")))
            .count()
    }

    #[test]
    fn rhythm_native_hand_counts_and_counterweights_match_art() {
        for (name, arms, hands, weights) in [
            ("pipulse", 2, 0, 1),
            ("cadenset", 2, 2, 2),
            ("valorythm", 4, 4, 2),
        ] {
            let m = model(name);
            assert_eq!(count(&m, "rhythm arm"), arms, "{name}");
            assert_eq!(count(&m, "electrode palm"), hands, "{name}");
            assert_eq!(count(&m, "beat counterweight"), weights, "{name}");
            for p in m
                .parts
                .iter()
                .filter(|p| p.name.contains("/electrode palm-"))
            {
                assert!(
                    m.owners[p.vertices.clone()]
                        .iter()
                        .all(|owner| matches!(*owner, LEFT_TIP | RIGHT_TIP))
                );
            }
        }
    }

    #[test]
    fn haunted_knit_line_has_complete_cuffs_and_only_native_faces() {
        for (name, mittens, folds) in [("mitwist", 1, 0), ("mispair", 2, 0), ("shawlter", 2, 1)] {
            let m = model(name);
            assert_eq!(count(&m, "mitten"), mittens, "{name}");
            assert_eq!(count(&m, "knit cuff"), mittens, "{name}");
            assert_eq!(count(&m, "thumb"), mittens, "{name}");
            assert_eq!(count(&m, "smiling fold"), folds, "{name}");
            // Each mitten has just one face (no extra face on shawl).
            assert_eq!(m.eyes.len(), mittens, "{name}");
        }
    }
}
