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

fn whirligig(m:&mut Model) {
    super::rondive_authored::append(m,"rondive");
    for y in [32,57] {eyes(m,[y,47],14,9);}
    m.jaw([0,26,38]);
    for (s,arm,_,_) in SIDES {
        let crest=if s<0 {CREST}else{RIGHT_CREST};
        m.hinge(crest,[s*10,64,29]);
        m.hinge(arm,[s*29,44,5]);
    }
}
