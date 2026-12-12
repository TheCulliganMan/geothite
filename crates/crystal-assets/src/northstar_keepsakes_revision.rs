//! Publish The Blue Slip and the field phone as one coherent edition.

use anyhow::Result;

use crate::northstar_journey_revision::build_pair;
use crate::{CompiledGamePack, LoadedCompiledGamePack};

const PARENTS: [(&str, &str); 2] = [
    (
        "9c9c9937d903401ee02aab1ae9bea497569d6a1460ae244ca0d84bd60fe4baa2",
        "6d235dbd23751e53d9c5a13ab735c6f81ec8c468562deef252720c16a3054124",
    ),
    (
        "8ab5c02b4e3ffcad244ac3d92f4ad5431f7a7939b5567543b568cff6b56ab070",
        "1bad749a3e18cb57c225998e168fe8276da199d3009e306a96fc468d50ec490d",
    ),
];

/// Builds both Keepsakes editions and inherits Echoes checkpoint compatibility.
///
/// # Errors
/// Rejects unknown Echoes archives, changed inputs, invalid scripts or art,
/// and hosted overlays that diverge from the independently revised parent.
pub fn build_northstar_keepsakes_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    build_pair(
        raw_parent,
        hosted_parent,
        PARENTS,
        15,
        "northstar-keepsakes-v1",
        crate::northstar_keepsakes_story::apply,
    )
}
