//! Publish both State Fair editions from their verified Grandstand archives.
use anyhow::{Result, ensure};

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, minnesota_music, northstar_afterglow,
    northstar_journey_revision,
};

const GRANDSTAND: [(&str, &str); 2] = [
    (
        "f4359a43c6caa38def7234dff377e7600daeee562c059e3e7e9e0fe4a1020106",
        "f0a5337b5f5e8b35c8e1976768c5425f8a6b6dda317c6f36f0bc9f63adeeceb9",
    ),
    (
        "ff8113feb40636895e8f65aac8e971ae2e24223578be065fd02992cf8c17df54",
        "c281958bba88d22212069d43ca1584e0df0e28d1c0d74133a3004942ddd7075f",
    ),
];

/// Builds the raw and hosted Afterglow editions with Grandstand save support.
///
/// # Errors
/// Rejects unexpected parent identities, invalid fair content or music,
/// changes to inherited audio and discrepancies in the hosted overlays.
pub fn build_northstar_afterglow_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let editions = northstar_journey_revision::build_pair(
        raw_parent,
        hosted_parent,
        GRANDSTAND,
        17,
        "northstar-afterglow-v1",
        |pack| {
            northstar_afterglow::apply(pack)?;
            minnesota_music::install_midway(pack)
        },
    )?;
    for (edition, parent) in editions.iter().zip([raw_parent, hosted_parent]) {
        let audio = &parent.pack().data.audio;
        ensure!(
            edition.data.audio.len() == audio.len() + 1 && edition.data.audio.starts_with(audio),
            "Afterglow must preserve every Grandstand audio program"
        );
    }
    Ok(editions)
}
