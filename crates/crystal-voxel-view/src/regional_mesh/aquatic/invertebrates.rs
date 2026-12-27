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

#[path = "leech_sculpt.rs"]
mod leech_sculpt;

fn leech(m: &mut Model, adult: bool) {
    let rings = if adult { 6 } else { 3 };
    let y = 23 + rings * 8;
    let z = -9 + rings * 8;
    m.jaw([0, y - 3, z + 12]);
    for (s, arm, _, _) in SIDES {
        m.hinge(arm, [s * 17, 37, -4]);
        if adult {
            m.brow([s * 19, y + 16, z + 14], LIGHT, [10, 4, 5], s * 24);
        }
    }
    leech_sculpt::append(m, if adult { "leechurge" } else { "leechimp" });
    eyes(m, [y + 8, z + 14], 20, 8);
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
