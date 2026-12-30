//! Tributaries, creeks and lake outlets in the numbered route layouts.

use bevy::math::Vec2;

use super::{channel_tangent, tangent};
use crate::minnesota;

pub(super) fn direction(map: &str, local: Vec2) -> Vec2 {
    // A stroke spans the whole route, even where a bridge straddles two
    // source charts. Keep isolated ponds and the lake sides of outlets
    // outside the strokes. Coordinates below are metatile centers.
    let point = || {
        (local + Vec2::from_array(minnesota::habitat::origin(map))) * 0.25 - Vec2::splat(0.5)
    };
    match map {
        "MnR01C00R00" if local.y >= 60. => {
            tangent(point(), &[[1, 17], [5, 17], [8, 16], [10, 17]])
        }
        "MnR02C00R00" if (60.0..68.0).contains(&local.x) => Vec2::Y,
        // The Minnesota runs north from the southern trestle to the
        // eastbound Mississippi. The pond past that trestle is enclosed.
        "MnR03C00R00" if local.y < 16. => tangent(point(), &[[7, -1], [8, 2], [24, 2]]),
        "MnR03C00R01" if local.y >= 20. => Vec2::ZERO,
        "MnR03C00R00" | "MnR03C00R01" => tangent(
            point(),
            &[[15, 29], [15, 26], [11, 23], [11, 12], [16, 8], [16, 2]],
        ),
        // Needle Lake ends on the north side of the crossing.
        "MnR06C00R01" if local.y >= 32. => {
            tangent(point(), &[[15, 32], [15, 36], [16, 39], [16, 43]])
        }
        // The two Leech Lake narrows open into a much wider lake to the
        // east. Confine bulk motion to the slots under the trestles.
        "MnR07C00R00" if (48.0..88.0).contains(&local.x) && (68.0..84.0).contains(&local.y) => {
            Vec2::Y
        }
        "MnR07C00R01" if (52.0..88.0).contains(&local.x) && (32.0..52.0).contains(&local.y) => {
            Vec2::Y
        }
        "MnR09C00R00" | "MnR09C00R01" => tangent(
            point(),
            &[[13, 10], [14, 14], [12, 17], [12, 24], [14, 28], [12, 32]],
        ),
        // Follow the Young Mississippi across the reed basin and around
        // the boardwalk. Survey Pond and the eastern fen are separate.
        "MnR14C00R00" | "MnR14C00R01" if local.x >= 68. => channel_tangent(
            point(),
            &[[22, 1], [23, 6], [22, 10], [22, 17], [24, 21], [22, 25], [22, 30]],
            6.,
        ),
        "MnR15C00R00" if local.x >= 60. && local.y >= 40. => {
            tangent(point(), &[[16, 9], [18, 10], [21, 12], [21, 15], [24, 16]])
        }
        // The Red River flows north. The narrow seam crossing to the
        // east belongs to a separate farm drain and settling basin.
        "MnMoorhead" if local.x < 20. => Vec2::NEG_Y,
        "MnR16C00R00" if local.x < 80. => {
            channel_tangent(point(), &[[10, 22], [10, 17], [8, 14], [9, 7], [8, 1]], 6.)
        }
        "MnR16C00R00" | "MnR16C01R00" if (30.5..32.5).contains(&point().x) => Vec2::Y,
        "MnR17C00R01" => tangent(
            point(),
            &[[6, 26], [10, 28], [12, 29], [12, 34], [14, 36], [14, 39]],
        ),
        // Both Rainy Lake outlets start south of the broad border lake.
        // The eastern bridge extends a little beyond the water on each bank.
        "MnR20C00R00" | "MnR20C00R01" if point().y >= 13.5 && (80.0..96.0).contains(&local.x) => {
            Vec2::Y
        }
        "MnR20C01R00" | "MnR20C01R01" if point().y >= 12.5 && (52.0..72.0).contains(&local.x) => {
            Vec2::Y
        }
        _ => Vec2::ZERO,
    }
}
