//! Shelled crawlers, bellows and lake-bottom fossils.

mod trilobites;
use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::super::{
    BODY, CREST, DARK, HEAD, INK, LEFT_TIP, LIGHT, Model, RIGHT_CREST, RIGHT_TIP, WHITE,
};
use super::{SIDES, curve, eyes, mantle, mouth, point, sweep};

mod karst;
mod orthocone;
mod snail;
pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "snugslug" => snail::sculpt(m, 0),
        "mantlsnail" => snail::sculpt(m, 1),
        "cloisterra" => snail::sculpt(m, 2),
        "clinklaw" => crayfish(m, false),
        "trapnack" => crayfish(m, true),
        "driptip" => karst::sculpt(m, 0),
        "sinknook" => karst::sculpt(m, 1),
        "karstalker" => karst::sculpt(m, 2),
        "trilume" | "panoplite" => trilobites::sculpt(m, name),
        "siphlet" => orthocone::sculpt(m, false),
        "obelurk" => orthocone::sculpt(m, true),
        "leechimp" => leech(m, false),
        "leechurge" => leech(m, true),
        "rondive" => whirligig(m),
        _ => return false,
    }
    true
}

fn crayfish(m: &mut Model, trapped: bool) {
    super::super::starter_sculpts::append(m, if trapped { "trapnack" } else { "clinklaw" });
    let jaw = mouth(m, LIGHT, [37, 63], 14, 18, 3);
    for (s, arm, _, _) in SIDES {
        let feeler = if s < 0 { CREST } else { RIGHT_CREST };
        m.hinge(feeler, [s * 7, 46, 51]);
        m.taper(jaw, DARK, [s * 13, 39, 52], [s * 6, 32, 64], 5, 2);
        m.taper(HEAD, LIGHT, [s * 10, 50, 52], [s * 7, 41, 63], 5, 2);
        let claw = if s < 0 { LEFT_TIP } else { RIGHT_TIP };
        m.hinge(arm, [s * 19, 47, 24]);
        m.hinge(claw, [s * 41, 43, 46]);
    }
    eyes(m, [78, 47], 20, 7);
    m.brush([0, 33, -35]);
}

fn leech(m: &mut Model, adult: bool) {
    let rings = if adult { 6 } else { 3 };
    // A second, smaller sucker forms the trailing anchor.
    let [ring, body, inside] = [LIGHT, DARK, INK].map(|i| m.pigment(i));
    let section = [
        (0., 9., body),
        (15., 10., body),
        (21., 21., ring),
        (18., 29., ring),
        (14., 32., ring),
        (11., 30., body),
        (9., 26., inside),
        (0., 24., inside),
    ];
    m.surface(BODY, "rear sucker", [32, 7], |row, theta| {
        let (r, d, c) = section[row as usize];
        let (y, x) = theta.sin_cos();
        let radius = r * (0.94 + 0.06 * (theta * 8.).cos());
        (Vec3::new(x * radius, 25. + y * radius, -10. - d), c)
    });
    for i in 0..rings {
        let center = [0, 26 + i * 8, -14 + i * 8];
        m.tilt(
            BODY,
            if i % 2 == 0 { DARK } else { LIGHT },
            center,
            [25, 24, 13],
            [-42, 0, 0],
        );
    }
    let y = 23 + rings * 8;
    let z = -9 + rings * 8;
    m.ball(HEAD, DARK, [0, y, z], [27, 25, 25]);
    eyes(m, [y + 8, z + 14], 20, 8);
    // A corrugated feeding funnel turns inward behind a rounded lip.
    let [mouth, rim, ink] = [DARK, LIGHT, INK].map(|i| m.pigment(i));
    let cup = [
        (0., 9., mouth),
        (17., 12., mouth),
        (21., 18., rim),
        (22., 25., rim),
        (20., 30., rim),
        (17., 32., rim),
        (15., 31., mouth),
        (13., 29., ink),
        (10., 27., ink),
        (0., 26., ink),
    ];
    let jaw = m.jaw([0, y - 3, z + 12]);
    m.surface(jaw, "sucker", [48, 9], |row, theta| {
        let (radius, depth, paint) = cup[row as usize];
        let (down, x) = theta.sin_cos();
        let pleat = (theta * 8.).cos();
        let petal = if adult { 0.11 } else { 0.038 };
        let r = radius * (1. + petal * pleat);
        let fringe = if adult && (2..=6).contains(&row) {
            3.5 * pleat
        } else {
            0.
        };
        (
            Vec3::new(x * r, (y - 3) as f32 - down * r, z as f32 + depth + fringe),
            paint * (0.9 + 0.1 * pleat),
        )
    });
    for (dx, dy) in [
        (0, 15),
        (0, -15),
        (15, 0),
        (-15, 0),
        (10, 10),
        (-10, 10),
        (10, -10),
        (-10, -10),
    ] {
        m.taper(
            jaw,
            if adult { LIGHT } else { DARK },
            [dx, y - 3 + dy, z + 27],
            [dx / 3, y - 3 + dy / 3, z + 33],
            3,
            1,
        );
    }
    for (s, arm, foot, hind) in SIDES {
        m.hinge(arm, [s * 17, 37, -4]);
        if adult {
            m.brow([s * 19, y + 16, z + 14], LIGHT, [10, 4, 5], s * 24);
        }
        m.taper(
            arm,
            DARK,
            [s * 14, 37, -4],
            [s * 39, if adult { 23 } else { 48 }, 15],
            10,
            7,
        );
        let hand = if adult { 23 } else { 48 };
        m.ball(arm, LIGHT, [s * 39, hand, 15], [12, 12, 9]);
        m.ball(arm, INK, [s * 39, hand, 21], [8, 8, 4]);
        m.taper(foot, DARK, [s * 9, 26, -7], [s * 19, 6, 9], 11, 7);
        m.ball(foot, LIGHT, [s * 21, 5, 11], [16, 5, 15]);
        if adult {
            m.taper(hind, DARK, [s * 13, 26, -13], [s * 29, 4, -29], 12, 8);
            m.ball(hind, LIGHT, [s * 30, 5, -26], [17, 5, 13]);
        }
    }
}

fn whirligig(m: &mut Model) {
    m.ball(BODY, DARK, [0, 46, -8], [41, 30, 50]);
    let [dark, light, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    for s in [-1, 1] {
        mantle(m, BODY, [s * 17, 55, -13], [24, 23, 46], |p| {
            let stripe = (p.x * s as f32 - 0.44 - 0.25 * p.z).abs();
            let glint = ((0.13 - stripe) * 4.).clamp(0., 1.) * p.y.max(0.);
            let border = ((0.36 - p.y - 0.28 * p.z) * 6.).clamp(0., 1.);
            light.lerp(white, glint).lerp(dark, border)
        });
    }
    m.ball(BODY, DARK, [0, 50, -10], [4, 27, 48]);
    for s in [-1, 1] {
        m.leaf(BODY, LIGHT, [s * 12, 69, 6], [s * 14, 52, -66], 13, 7);
        m.leaf(BODY, DARK, [s * 7, 68, 2], [s * 10, 54, -62], 6, 6);
    }
    for y in [32, 57] {
        m.ball(HEAD, DARK, [0, y, 33], [32, 17, 20]);
        eyes(m, [y, 47], 14, 9);
    }
    m.block(HEAD, LIGHT, [0, 45, 39], [34, 3, 17]);
    let jaw = m.jaw([0, 26, 38]);
    m.ball(jaw, DARK, [0, 23, 43], [16, 7, 11]);
    for (s, arm, foot, hind) in SIDES {
        let crest = if s < 0 { CREST } else { RIGHT_CREST };
        m.taper(jaw, LIGHT, [s * 13, 26, 41], [s * 6, 21, 57], 5, 2);
        m.hinge(crest, [s * 10, 64, 29]);
        m.hinge(arm, [s * 29, 44, 5]);
        m.taper(crest, LIGHT, [s * 10, 64, 29], [s * 25, 88, 16], 4, 2);
        m.ball(crest, LIGHT, [s * 25, 86, 17], [5; 3]);
        m.leaf(arm, LIGHT, [s * 26, 45, 7], [s * 66, 21, -16], 12, 8);
        m.leaf(arm, DARK, [s * 34, 42, 5], [s * 70, 20, -25], 6, 6);
        m.tilt(foot, LIGHT, [s * 25, 18, 26], [10, 6, 23], [36, 29 * s, 0]);
        m.tilt(
            hind,
            LIGHT,
            [s * 33, 21, -21],
            [11, 7, 23],
            [-27, -32 * s, 0],
        );
    }
}
