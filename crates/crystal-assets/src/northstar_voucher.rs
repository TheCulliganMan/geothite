//! Refresh the Trails conversations without changing any event or battle scripts.

use anyhow::Result;
use serde_json::Value;

use crate::{CompiledGamePack, LoadedCompiledGamePack, northstar_friend, northstar_journey_revision};

/// Builds the standard and hosted campaigns with the Rochester Gym voucher.
///
/// The bluff victory already unlocks the second journal print and admission.
/// Both new and returning trainers use that same event as proof of entry.
///
/// # Errors
/// Rejects unexpected parents, missing or conflicting text owners, invalid
/// native pages and differences between the standard and hosted overlays.
pub fn build_northstar_voucher(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::TRAILS_PAIR,
        37,
        northstar_friend::VOUCHER,
        |pack| {
            northstar_journey_revision::install_dialogue_section(pack, &story["voucher_dialogue"])
        },
    )
}
