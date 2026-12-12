//! Give the Northstar journey gentler opening practice and better returns.

use anyhow::Result;
use serde_json::Value;

use crate::northstar_journey_revision::{build_pair, install_dialogue_section};
use crate::{CompiledGamePack, LoadedCompiledGamePack};

const PARENTS: [(&str, &str); 2] = [
    (
        "e001cf23e5c0dd965d0f4402db5fb85ea4e9287e14f1d8ae1a13ff904383d208",
        "ece1160fb7a1c206314651ad854bbd3d73d07ef4de93c61778bd7ed244880735",
    ),
    (
        "a9b412c53535df70efdc202c1364da5d473a185f25974397fb6969891e39fbb5",
        "b8d59fe389c497d9de1b72739eddb96a6cb96cec686ccb1776b90298c33094b2",
    ),
];

/// Builds the Minnesota fieldwork update in raw and hosted editions.
/// Each edition approves existing Northstar journey checkpoints and inherits the
/// older release migrations. The supplied parent packs are borrowed unchanged.
///
/// # Errors
/// Rejects unapproved parents, stale map or script preimages, and invalid output.
pub fn build_northstar_fieldwork_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    build_pair(
        raw_parent,
        hosted_parent,
        PARENTS,
        13,
        "northstar-fieldwork-v1",
        |pack| {
            install_dialogue_section(pack, &story["fieldwork_route_dialogue"])?;
            install_dialogue_section(pack, &story["journey_aftermath_dialogue"])?;
            crate::northstar_driftless_training::install(pack, &story)?;
            crate::northstar_gym_courses::install(pack, &story)?;
            crate::northstar_station_flow::install(pack)?;
            crate::northstar_reminder_flow::install(pack, &story)?;
            crate::northstar_town_aftermath::install(pack, &story)
        },
    )
}
