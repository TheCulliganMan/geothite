//! Lakeside buildings whose native drawings also serve unrelated roles.

use super::{Drawing, Harbor, J, Timber, shop};

#[cfg(test)]
mod tests;

// Each drawing occurs once in its owner. Keep the entire signature so a
// partial roof at a connection never takes ownership of its neighbour.
pub(super) fn drawings(owner: &str) -> &'static [Drawing] {
    match owner {
        "MnMankato" => const { &[shop(Timber, &[J(0x08), J(0x09)], &[J(0x1a), J(0x11)])] },
        "MnBrainerd" => const { &[shop(Timber, &[J(0x18), J(0x19)], &[J(0x16), J(0x1e)])] },
        "MnDetroitLakes" => {
            const {
                &[
                    shop(Timber, &[J(0x18), J(0x19)], &[J(0x16), J(0x1e)]),
                    shop(Timber, &[J(0x08), J(0x09)], &[J(0x16), J(0x1e)]),
                    shop(Timber, &[J(0x2c), J(0x2d)], &[J(0x2e), J(0x2f)]),
                ]
            }
        }
        // The Pie Shop at (31, 35) shares its frontage with a route gate.
        // Keep the door under a striped awning and the ridge facing the lake.
        "MnR11C00R01" => const { &[shop(Harbor, &[J(0x18), J(0x19)], &[J(0x1a), J(0x11)])] },
        // The field station at (6, 7) carries the painted sail loft. Its
        // middle bay distinguishes it from the three-bay gym drawing.
        "MnGrandMarais" => {
            const {
                &[shop(
                    Timber,
                    &[J(0x18), J(0x1f), J(0x19)],
                    &[J(0x1c), J(0x77), J(0x1e)],
                )]
            }
        }
        _ => &[],
    }
}
