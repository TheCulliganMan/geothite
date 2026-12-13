//! Build the Roll Call story on the existing Battles release.

use anyhow::Result;

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, northstar_journey_revision, northstar_roll_call,
};

const BATTLES: [(&str, &str); 2] = [
    (
        "a50767eeb18431883f2dbd2fea20c764df57578c115c3021c107d7ba7f228029",
        "f3eb661281f187fffb26d587a71235029fe47e0d9cc18bbbbd851c9a3733408b",
    ),
    (
        "792546e9d19cca983bd7f99ccde6bfebd0810301905823f7cf51cd6466bd7a3f",
        "dc4155ac03c6a2cb02fedef2e5de900d1a201e0c823dcda05113b5c5dab3e025",
    ),
];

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
