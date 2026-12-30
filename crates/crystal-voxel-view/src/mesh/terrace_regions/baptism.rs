//! The upper Baptism River and the slope behind Ryan's cabin.

use super::ease;
use crate::mesh::new_bark::meadow_noise;

// MN_R11's first water is in the woods at (18, 8). The stream turns
// east across rows 12–13 and west across 16–17 before the lip at 20.
// Two diagonal riffles fall with those turns. Both terms decrease south
// at every x, including the outside corners of the two wide water blocks.
pub(super) fn spring(x: f32, z: f32) -> f32 {
    let offset = (x - 40.).clamp(-4., 4.);
    let east = ease(21., 29., z + 0.64 * offset);
    let west = ease(29., 37., z - 0.64 * offset);
    let channel = 0.025 * (40. - z).clamp(0., 24.) + 0.54 * (1. - east) + 0.56 * (1. - west);
    // Crest the wooded divide north of the spring. Trees behind the
    // first water stand above it, then descend away on the far side.
    let ridge = (1. - ease(10., 16., z)) * (1.9 + 0.6 * meadow_noise(x * 0.21, z * 0.16));
    // A little ground rises on both dry sides before the hill rolls
    // away. Include the dry spur *between* the turns. Each term is zero
    // on all four corners of every wet source cell.
    let outer = (x - x.clamp(36., 44.)).abs();
    let upper = (x - 40.).min(24. - z).max(0.);
    let spur = (40. - x).min(2. - (z - 30.).abs()).max(0.);
    let dry = outer.max(upper).max(spur);
    let margin = ease(0., 2.5, dry) * (1. - ease(3., 8., dry));
    let rim = margin * (1. - ease(32., 38., z))
        * (1.08 + 0.32 * meadow_noise(0.23 * x + 10., 0.31 * z));
    channel + ridge + rim
}

// Follow the diagonal rib of basalt into the woods. Its end projects
// farther above the upper bend and recedes toward the spring and sill.
fn rib(x: f32, z: f32) -> f32 {
    let strike = z - 29.7 + (x - 45.) * 0.49;
    1. - ease(0.35, 5.7, strike.abs())
}

pub(super) fn east_bank(x: f32, z: f32, water: f32) -> f32 {
    let east = super::BAPTISM.pool[1] as f32;
    let forest = super::BAPTISM.banks[1] as f32;
    // Keep the foundation, door and sign on the same bench. The lawn
    // rolls down to the lower cove beyond the first step off the sill.
    let cove = ease(45., 52., z) * (1. - ease(east, east + 8., x));
    let bench = 2.2 * (1. - cove) * (1. - ease(50., 60., z)) * (1. - ease(55., forest, x));

    // Keep the last wet corner at (44,36) fixed. The channel then
    // retreats four cells, leaving room for the cabin's retaining wall.
    let turn = ease(36., 39., z);
    let lip = east - 2. * turn - 2. * ease(39., 42., z);
    let wall = ease(lip, east + 2. * (1. - turn), x);
    let woods = 1. - ease(30., 38., z);
    if woods == 0. {
        return water + (bench - water) * wall;
    }

    // Upstream the outer slope crosses a wide dry rock drawing. Let
    // part of the descent continue under the trees beyond its edge.
    // Both ramps are level through the last corner of the wet square.
    let reach = rib(x, z);
    let width = 6.6 + 4.2 * reach + 1.65 * meadow_noise(0.15 * x, z * 0.22);
    let face = ease(east + 0.18 + 1.14 * reach, east + width, x);
    let apron = ease(east + 0.52, east + 11.8 + 3.2 * reach, x);
    let shoulder = 0.59 * face + 0.41 * apron;
    water + (bench - water) * (wall + (shoulder - wall) * woods)
}

// The terrain already supplies the relief here. Settle the dry mineral
// cap into it so the rectangular source tile cannot add a second cliff.
pub(super) fn wear([x, z]: [f32; 2]) -> f32 {
    let along = ease(20., 25., z) * (1. - ease(32., 37., z));
    let across = ease(42., 46., x) * (1. - ease(51., 55., x));
    let spur = ease(33., 36., x) * (1. - ease(38., 40., x))
        * ease(27., 29., z) * (1. - ease(30., 33., z));
    (along * across * (1. - 0.25 * rib(x, z))).max(0.85 * spur)
}
