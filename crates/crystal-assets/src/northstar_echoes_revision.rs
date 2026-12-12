//! Publish the story, station trail and environmental art as one coherent edition.

use anyhow::Result;

use crate::northstar_journey_revision::build_pair;
use crate::{CompiledGamePack, LoadedCompiledGamePack};

const PARENTS: [(&str, &str); 2] = [
    (
        "77345f29e3a9293c4c8671e219023229c849393d3c4b93ea314876888e5179ac",
        "e51608298ab831e2341dffc0a927f038acacb1d4ae8e668edc7ef4fb5ee10d26",
    ),
    (
        "839aaa963822c3ebd173991a2540af783014b35a3be6c0c1302b7d58024e4f8d",
        "00ee87aede5f0e4545ce9a55f9e3b347a12333104e275b105f2913a28ffcd6be",
    ),
];

/// Builds both Echoes editions and inherits Fieldwork checkpoint compatibility.
///
/// # Errors
/// Rejects unknown Fieldwork archives, changed inputs, invalid scripts or art,
/// and hosted overlays that diverge from the independently revised parent.
pub fn build_northstar_echoes_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    build_pair(
        raw_parent,
        hosted_parent,
        PARENTS,
        14,
        "northstar-echoes-v1",
        |pack| {
            crate::northstar_echoes_story::apply(pack)?;
            crate::northstar_echoes_trail::apply(pack)?;
            crate::northstar_echoes_art::apply(pack)
        },
    )
}
