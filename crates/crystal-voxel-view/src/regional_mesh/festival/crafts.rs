//! Garments, curled reminder sheets and carved butter.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LEFT_FOOT, LIGHT, Model, SIDES, WHITE};

#[path = "mittens_sculpt.rs"]
mod mittens_sculpt;

pub(super) fn mittens(m: &mut Model, name: &str) {
    let shawl = name == "shawlter";
    let single = name == "mitwist";
    // Original editable textile anatomy, with the same independent native
    // thumb pivots and one animated eye per mitten. The final shawl contains
    // only its sewn fold, never an extra face.
    mittens_sculpt::append(m, name);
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
        if !single {
            m.hinge(tip, [x + 13 * s, y - 7, 3]);
        }
        let (lid, _) = m.eye_joints(j, y + 7, 7);
        m.ball(lid, WHITE, [x, y + 8, 13], [8, 11, 6]);
        m.eye(j, [x - 2 * s, y + 7, 17], 7);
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
    m.eye_joints(HEAD, 60, 5);
    m.jaw([0, 52, 22]); // original festival::smile helper pivot
    super::super::starter_sculpts::append(m, name);
}
