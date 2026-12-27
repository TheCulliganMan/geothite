//! Garments, curled reminder sheets and carved butter.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LEFT_FOOT, LIGHT, Model, SIDES, WHITE};

pub(super) fn mittens(m: &mut Model, name: &str) {
    let shawl = name == "shawlter";
    let single = name == "mitwist";
    for (s, arm, tip, _) in SIDES {
        if single && s > 0 {
            continue;
        }
        let j = if single { HEAD } else { arm };
        let x = if single {
            0
        } else {
            s * if shawl { 33 } else { 26 }
        };
        let y = if shawl { 72 - 7 * s } else { 48 - s * 6 };
        let thumb_side = if single { 1 } else { s };
        if !single {
            m.hinge(tip, [x + 13 * s, y - 7, 3]);
        }
        let c = if s < 0 && !single { DARK } else { LIGHT };
        let wool = m.pigment(c);
        let band = m.pigment(3 - c);
        // The two mittens have different cuffs. Knit ribs follow
        // the hem all the way round rather than ending at the thumb.
        m.surface(j, "mitten", [48, 32], |row, a| {
            let t = row as f32 / 32.;
            let (f, u) = a.sin_cos();
            let palm = (1. - (2. * t - 1.).powi(6)).max(0.).sqrt();
            let knit = (12. * a).cos();
            let cuff = if t < 0.22 { 0.91 } else { 1. };
            let r = cuff * palm;
            let point = Vec3::new(
                x as f32 + 20. * u * r + s as f32 * t.powi(3) * 4.,
                y as f32 + 58. * t - 23.,
                14. * f * r + 7. * t.powi(4) - 3.5 * (PI * t).sin(),
            );
            let color = match row {
                5..=9 if single || s > 0 => band,
                _ => {
                    // Small chevrons run down the backs of the mittens
                    // and stop before the face on the palm side.
                    let stitches = (0.5 + 0.5 * (50. * t + 4. * u.abs()).cos()).powi(3);
                    let seam = 0.48 * u.powi(16) + 0.27 * stitches * (-f).max(0.);
                    wool.lerp(band, seam)
                }
            };
            (point, color)
        });
        // A complete, visible rectangular ribbed cuff with closed ends.
        // The palm overlaps its lip, preserving a single clothing piece.
        m.surface(j, "knit cuff", [32, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, u) = a.sin_cos();
            let r = (5. * (PI * t).sin()).clamp(0., 1.).powf(0.45);
            let rib = (12. * a).cos();
            let p = Vec3::new(
                x as f32 + 18. * r * u.signum() * u.abs().powf(0.44),
                y as f32 - 34. + 17. * t,
                13. * r * f.signum() * f.abs().powf(0.57),
            );
            (p, band.lerp(wool, 0.16 * (1. + rib)))
        });
        let thumb = if single { HEAD } else { tip };
        // Knit out from the palm in a gusset. The tucked tip leans
        // back in over the palm as the cuff swings forward.
        m.surface(thumb, "thumb", [28, 20], |row, a| {
            let t = row as f32 / 20.;
            let (f, u) = a.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.48);
            let p = Vec3::new(
                x as f32 + thumb_side as f32 * (12. + 19. * t + 4. * span) + 10. * span * u,
                y as f32 - 8. + 31. * t,
                2. + 10. * span * f + 7. * t * t,
            );
            let gusset = (1. - 10. * (t - 0.38 + 0.2 * f).abs()).max(0.);
            (p, wool.lerp(band, 0.29 * gusset + 0.36 * u.powi(14)))
        });
        let (lid, _) = m.eye_joints(j, y + 7, 7);
        m.ball(lid, WHITE, [x, y + 8, 13], [8, 11, 6]);
        m.eye(j, [x - 2 * s, y + 7, 17], 7);
    }
    if shawl {
        let white = m.pigment(WHITE);
        let blue = m.pigment(DARK);
        let gold = m.pigment(LIGHT);
        m.surface(BODY, "shawl", [48, 28], |row, a| {
            let t = row as f32 / 28.;
            let (f, x) = a.sin_cos();
            let span = (1. - (2. * t - 1.).powi(12)).max(0.).sqrt();
            let ripple = (11. * x + 2. * t).cos();
            let point = Vec3::new(
                56. * t * span * x,
                4. + 53. * t + span * (15. * x * x - 5. * x),
                -12. + span * (12. * f - 9. * x * x + 4. * ripple),
            );
            let trim = if x < 0. { blue } else { gold };
            let patch = (x + 0.29).abs() + 1.8 * (t - 0.48).abs();
            let color = if patch < 0.24 {
                blue
            } else if x.abs() > 0.90 || row > 24 {
                trim
            } else {
                white
            };
            (point, color)
        });
        // Three actual hanging cloth tabs, not a pair of fake feet.
        // The center tab hangs lowest, the others are tied into the folds.
        for (x, y) in [(-18, 22), (0, 12), (18, 22)] {
            m.taper(BODY, LIGHT, [x, y + 6, -5], [x, y - 8, -4], 4, 4);
            m.ball(BODY, LIGHT, [x, y - 7, -4], [4, 5, 3]);
        }
        // One broad black sewn U-shaped fold on the fabric itself. No
        // face disk, extra head, teeth or facial features on the shawl.
        let ink = m.pigment(INK);
        m.surface(BODY, "smiling fold", [16, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, u) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.42);
            let p = Vec3::new(
                12. + 11. * (2. * t - 1.),
                27. - 5. * (PI * t).sin() + 1.8 * r * u,
                0.5 + 2. * r * f,
            );
            (p, ink)
        });
    }
}

pub(super) fn paper(m: &mut Model, name: &str) {
    let n = match name {
        "jotlet" => 1,
        "memofold" => 2,
        _ => 3,
    };
    let y = 29 + n * 10;
    // The face sheet is joined by a pair of reminders, then a second
    // layer of four. Each has a different bent tip visible from behind.
    sheet(m, HEAD, [0, y, 5], [26, 25], 0);
    m.eyes(HEAD, [0, y, 7], 11, 6);
    super::smile(m, [y - 8, 8], 5. + n as f32, 2.2 - n as f32);
    m.hinge(CREST, [13, y + 14, 4]);
    sheet_corner(m, CREST, [14, y + 15, 6]);
    // The folded base turns up behind the face, overlapping both
    // the feet and side sheets even as the head leans forward.
    let page = m.pigment(LIGHT);
    let shadow = m.pigment(DARK);
    m.surface(BODY, "folded-base", [32, 18], |row, a| {
        let t = row as f32 / 18.;
        let (f, x) = a.sin_cos();
        let span = (1. - (2. * t - 1.).powi(14)).max(0.).powf(0.24);
        let point = Vec3::new(
            23. * span * x,
            y as f32 - 25. + 22. * t,
            1. + span * (5. * f - 3. * x * x) - 2. * (PI * t).sin(),
        );
        (point, page.lerp(shadow, if row > 14 { 0.46 } else { 0.13 }))
    });
    for (s, arm, tip, foot) in SIDES {
        // A zigzag of dark backing paper continues into the upturned toe.
        m.surface(foot, "paper-leg", [16, 16], |row, a| {
            let t = row as f32 / 16.;
            let (f, u) = a.sin_cos();
            let span = (5. * (PI * t).sin()).clamp(0., 1.).sqrt();
            let fold = (2. * t - 1.).abs();
            let p = Vec3::new(
                s as f32 * (18. - 6. * t) + 6. * span * u,
                5. + (y - 15) as f32 * t,
                8. - 8. * t - 6. * (1. - fold) + span * (4. * f + 2. * u.abs()),
            );
            (
                p,
                shadow.lerp(
                    page,
                    0.39 * (1. - 5. * fold).max(0.) + 0.28 * u.abs().powi(8),
                ),
            )
        });
        sheet(m, foot, [s * 19, 7, 10], [10, 7], -s * 2);
        if n > 1 {
            m.hinge(arm, [s * 13, y - 10, 1]);
            // An accordion pleat ties the root of the moving page to
            // the folded base while the upper sheet swings out.
            let side = s as f32;
            m.surface(arm, "pleat", [20, 16], |row, a| {
                let t = row as f32 / 16.;
                let (f, x) = a.sin_cos();
                let span = (1. - (2. * t - 1.).powi(8)).max(0.).sqrt();
                let ridge = (2. * PI * t).cos();
                let point = Vec3::new(
                    side * (5. + 26. * t),
                    y as f32 - 12. + 8. * t - side * x * span * 7.,
                    -2. - 2. * t + span * (4.5 * f + 1.8 * ridge),
                );
                (point, page.lerp(shadow, 0.23 * (1. - ridge)))
            });
            sheet(m, arm, [s * 29, y - 2 + 3 * s, -4], [19, 18], -s * 19 + 6);
            m.hinge(tip, [s * 37, y - 9, -3]);
            sheet_corner(m, tip, [s * 38, y - 7, -4]);
        } else {
            m.leaf(arm, DARK, [s * 10, y - 12, 2], [s * 33, y - 15, 11], 5, 5);
        }
        if n == 3 {
            sheet(m, arm, [s * 39, y + 16, -12], [17, 17], s * 26);
            sheet(m, tip, [s * 40, y - 21, -5], [16, 17], -s * 24);
        }
    }
}

fn sheet(m: &mut Model, joint: usize, [x, y, z]: [i32; 3], [w, h]: [i32; 2], tilt: i32) {
    let paper = m.pigment(LIGHT);
    let shadow = m.pigment(DARK);
    let (rise, run) = (tilt as f32).to_radians().sin_cos();
    m.surface(joint, "reminder", [40, 26], |row, a| {
        let t = row as f32 / 26.;
        let (f, u) = a.sin_cos();
        let v = 2. * t - 1.;
        let span = (1. - v.powi(16)).max(0.).powf(0.22);
        let edge = span * u;
        let curl = ((edge + v - 1.16) * 1.2).max(0.);
        let crease = (1. - 12. * (edge + v - 1.13).abs()).max(0.);
        let dx = w as f32 * (edge - 0.42 * curl);
        let dy = h as f32 * (v - 0.38 * curl);
        let point = Vec3::new(
            x as f32 + dx * run - dy * rise,
            y as f32 + dx * rise + dy * run,
            z as f32 + span * (3. * f - 3. * u * u - 0.9 * crease) + 10. * curl + 4. * v * v,
        );
        let shade = if f < 0. && t > 0.79 {
            0.86
        } else {
            let dogear = (1. - 9. * (edge + v + 1.14).abs()).max(0.);
            0.19 * edge.abs() + 0.5 * crease + 0.26 * dogear * (-f).max(0.)
        };
        (point, paper.lerp(shadow, shade))
    });
}

fn sheet_corner(m: &mut Model, joint: usize, [x, y, z]: [i32; 3]) {
    let page = m.pigment(LIGHT);
    let dark = m.pigment(DARK);
    m.surface(joint, "fold", [20, 14], |row, a| {
        let t = row as f32 / 14.;
        let (f, u) = a.sin_cos();
        let span = (1. - (2. * t - 1.).powi(8)).max(0.).sqrt();
        let point = Vec3::new(
            x as f32 + 7. * (t - 0.5) + 11. * span * t * u,
            y as f32 + 16. * t - 10.,
            z as f32 + span * (4. * f + 6. - 4. * u * u),
        );
        (point, page.lerp(dark, 0.72 * (1. - t)))
    });
}

pub(super) fn butter(m: &mut Model, name: &str) {
    let queen = name == "buttermuse";
    let gold = m.pigment(LIGHT);
    let blue = m.pigment(DARK);
    let white = m.pigment(WHITE);
    m.surface(BODY, "carving", [56, 32], |row, a| {
        let t = row as f32 / 32.;
        let (f, x) = a.sin_cos();
        let pleat = (8. * a).cos();
        let w = if queen {
            15. + (1. - t).powi(2) * (44. + 6. * pleat)
        } else {
            17.
        };
        let radius = w * (1. - (2. * t - 1.).powi(12)).max(0.).powf(0.39);
        let sash = ((t - 0.69 + 0.28 * x).abs() * 14.).min(1.);
        let hem = if queen {
            3.4 * t.sqrt() * (1. - t) * (1. + pleat)
        } else {
            0.
        };
        let point = Vec3::new(radius * x, 1. + 53. * t + hem, radius * f);
        let color = if queen {
            if row < 6 {
                blue
            } else {
                white.lerp(gold, sash)
            }
        } else {
            blue.lerp(gold, t)
        };
        (point, color)
    });
    m.block(HEAD, LIGHT, [0, 60, 6], [22, 19, 19]);
    m.eyes(HEAD, [0, 60, 24], 10, 5);
    super::smile(
        m,
        [52, 25],
        if queen { 6. } else { 4. },
        if queen { 2.4 } else { 0.6 },
    );
    m.pair(LEFT_FOOT, DARK, [14, 8, 4], [10, 8, 12]);
    for (s, arm, _, foot) in SIDES {
        if !queen {
            m.taper(foot, DARK, [s * 6, 32, 0], [s * 14, 9, 3], 7, 6);
            m.taper(arm, LIGHT, [s * 9, 50, 2], [s * 26, 41, 4], 8, 8);
        }
        // The carved sleeves fan outward into scalloped cuffs.
        m.surface(arm, "sleeve", [32, 22], |row, a| {
            let t = row as f32 / 22.;
            let (f, x) = a.sin_cos();
            let pleat = (6. * a + 2. * t).sin();
            let span = (PI * t).sin().max(0.).powf(0.52);
            let r = span * (13. - 5. * t + 1.1 * pleat);
            let point = Vec3::new(
                s as f32 * (36. - 21. * t + 5. * span) + x * r,
                27. + 28. * t,
                3. + 8. * (1. - t).powi(2) + f * r,
            );
            let trim = (1. - 9. * (t - 0.34 - 0.035 * pleat).abs()).max(0.);
            (point, gold.lerp(white, 0.73 * trim))
        });
        m.leaf(CREST, WHITE, [s * 15, 67, 1], [s * 31, 84, 4], 12, 9);
        if queen {
            m.leaf(BODY, WHITE, [s * 14, 50, 7], [s * 33, 46, 1], 9, 7);
            m.taper(BODY, DARK, [s * 11, 37, 8], [s * 21, 41, 4], 10, 8);
            m.surface(arm, "puff", [32, 20], |row, a| {
                let t = row as f32 / 20.;
                let (f, x) = a.sin_cos();
                let flute = (8. * a + 1.3 * t).cos();
                let r = (PI * t).sin().max(0.).sqrt() * (13. + 1.4 * flute);
                let p = Vec3::new(s as f32 * 32. + r * x, 37. + 26. * t, 7. + r * f);
                (p, gold.lerp(white, 0.24 * (1. + flute)))
            });
            m.taper(CREST, LIGHT, [s * 12, 75, 2], [s * 18, 95, 2], 8, 1);
        } else if s == 1 {
            m.surface(HEAD, "chip", [24, 18], |row, a| {
                let t = row as f32 / 18.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.57) * (1.4 - 0.83 * t);
                let point = Vec3::new(
                    -10. - 42. * t,
                    59. - 15. * t + span * 12. * x,
                    5. + 18. * t + span * 18. * f,
                );
                (point, if x < -0.55 { blue } else { gold })
            });
        }
    }
    for s in [-1., 1.] {
        m.surface(CREST, "shaving", [20, 28], |row, a| {
            let t = row as f32 / 28.;
            let (f, x) = a.sin_cos();
            let (rise, reach) = (t * PI * 1.68 - 1.5).sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.43);
            let r = 13. - t * 9. + s * x * span * 4.;
            let point = Vec3::new(s * (13. + r * reach), 75. + r * rise, -7. + 8. * f * span);
            (point, gold.lerp(white, 0.58 + 0.33 * x))
        });
    }
    if queen {
        // Five cuts in the sash meet at the carved star.
        m.surface(BODY, "star-cut", [50, 12], |row, a| {
            let t = row as f32 / 12.;
            let (v, u) = a.sin_cos();
            let r =
                (PI * t).sin().max(0.).sqrt() * (5. + 5. * (0.5 - 0.5 * (5. * a).sin()).powi(3));
            let p = Vec3::new(5. + u * r, 33. - v * r, 17. + 9. * t);
            (p, blue.lerp(white, 0.2))
        });
        m.taper(CREST, LIGHT, [0, 72, 0], [0, 102, 0], 11, 0);
        m.ball(CREST, DARK, [0, 86, 9], [4; 3]);
    }
}
