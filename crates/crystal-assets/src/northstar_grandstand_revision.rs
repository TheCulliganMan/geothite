//! Publish the State Fair update on top of both Keepsakes editions.

use anyhow::Result;

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, northstar_grandstand, northstar_journey_revision,
};

const KEEPSAKES: [(&str, &str); 2] = [
    (
        "f4b3bbc3b451154a7361fe32f3829b6025ae9d91541385c8fdbce4b34041c583",
        "c692079fe22b516afe71424914b11eaf518ccb6ed6107d2902d64cf7dd494640",
    ),
    (
        "7b236778d5c0a09d944e176475e6fbc6f5cd32564275bc52c091cb1edf903e72",
        "9fd25d570876ab444f53ec3f7f891309cb6e87fc211dec1cd66711b249c77c2c",
    ),
];

/// Builds the raw and hosted Grandstand editions, preserving prior save sources.
///
/// # Errors
/// Rejects mismatched Keepsakes archives or save policies, invalid Fair content
/// and any divergence between the hosted overlays and the revised hosted parent.
pub fn build_northstar_grandstand_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        raw_parent,
        hosted_parent,
        KEEPSAKES,
        16,
        "northstar-grandstand-v1",
        northstar_grandstand::apply,
    )
}
