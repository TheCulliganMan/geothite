//! Build the Roll Call story on the existing Battles release.

use anyhow::Result;

use crate::northstar_gym_spotlight::BATTLES;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, northstar_journey_revision, northstar_roll_call,
};

/// Builds standard and hosted Roll Call packs with inherited Battles saves.
///
/// # Errors
/// Rejects unexpected parent identities or save policies, invalid scenes,
/// and differences between the hosted overlays and the revised hosted pack.
pub fn build_northstar_roll_call_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        BATTLES,
        17,
        "northstar-roll-call-v1",
        northstar_roll_call::install,
    )
}
