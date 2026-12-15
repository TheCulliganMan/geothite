//! Build paired Minnesota packs from the verified Fieldwork release.

mod battles;
mod world;

use anyhow::Result;

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, northstar_current, northstar_friend,
    northstar_journey_revision,
};

/// Applies the regional battle, habitat and field challenges to Beacon v7.
///
/// # Errors
/// Rejects mismatched parents, inconsistent scripts and differing hosted content.
pub fn build_northstar_polish(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../planning/minnesota/story.json");
    let story = serde_json::from_slice(&std::fs::read(path)?)?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::BEACON_V7_PAIR,
        34,
        northstar_friend::POLISH,
        |pack| {
            battles::apply(pack, &story)?;
            world::apply(pack, &story)?;
            northstar_current::publish(pack, standard.pack())
        },
    )
}
