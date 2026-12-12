//! Apply the revised Minnesota dialogue to both Keepsakes editions.

use anyhow::Result;

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, northstar_dialogue_pages, northstar_journey_revision,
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

/// Builds the raw and hosted dialogue editions with inherited save compatibility.
///
/// # Errors
/// Rejects unexpected Keepsakes parents, incompatible save policies, invalid
/// dialogue and differences between the two ways of building the hosted pack.
pub fn build_northstar_dialogue_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        raw_parent,
        hosted_parent,
        KEEPSAKES,
        16,
        "northstar-dialogue-v1",
        northstar_dialogue_pages::install,
    )
}

const DIALOGUE: [(&str, &str); 2] = [
    (
        "5607414b11b5760a89d94e2ae12e7c0321774c546a71ba97dcb39ca81190fcf5",
        "e4d892529e2f87ffd24c44f75b0d9198731db278ae42b8286fb65da5373e51c0",
    ),
    (
        "3076349306393034bafdc39bf1637f04afe7abf4a1952e29576684172b178686",
        "6a0df51a9360e8c78ad8a217ab0abd8d67799475bc41f92d1d0b0bec621c5a47",
    ),
];

/// Adds milestone conversations to the two verified dialogue v1 archives.
///
/// # Errors
/// Rejects any other pair of parents, broken script references, invalid pages
/// or an edition that cannot retain the inherited save policy.
pub fn build_northstar_dialogue_visits(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        raw_parent,
        hosted_parent,
        DIALOGUE,
        17,
        "northstar-dialogue-v2",
        crate::northstar_dialogue_visits::install,
    )
}

/// Builds the Minnesota encounters edition with milestone replies intact.
///
/// # Errors
/// Rejects unexpected dialogue v1 archives, invalid pages, incompatible
/// scripts, or different native and hosted results.
pub fn build_northstar_encounters(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        raw_parent,
        hosted_parent,
        DIALOGUE,
        17,
        "northstar-encounters-v1",
        |pack| {
            northstar_dialogue_pages::install_encounters(pack)?;
            // First lines specifically paired with new answers take precedence.
            crate::northstar_dialogue_visits::install(pack)
        },
    )
}
