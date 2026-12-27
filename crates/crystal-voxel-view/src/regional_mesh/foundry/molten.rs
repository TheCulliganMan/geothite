//! Slag, exposed furnace cores and the peat bog's glowing seams.

mod mining_starters;
use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, SIDES, WHITE, visor};

pub(super) fn furnace(m: &mut Model, name: &str) {
    mining_starters::sculpt(m,name);
}

pub(super) fn peat(m: &mut Model, name: &str) {
    let n = match name {
        "emberm" => 1,
        "smoulden" => 2,
        _ => 3,
    };
    let h = 14 + n * 21;
    super::super::starter_sculpts::append(m, name);
    visor(m, h, 27, 11);
    m.hinge(CREST, [0, h + 10, 0]);
}
