//! Nightfall gives the dining room at Mothlight Lodge its own score.

use anyhow::{Result, ensure};

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, ModpackAudioManifest, minnesota_music,
    northstar_friend, northstar_journey_revision, northstar_score,
};

/// Add the lodge theme to the standard and hosted Voices editions.
///
/// # Errors
/// Rejects other parents, unexpected map assignments, invalid audio or a hosted
/// overlay that differs from the independently updated hosted parent.
pub fn build_northstar_nightfall_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::VOICES,
        22,
        "northstar-nightfall-v1",
        |pack| {
            let tune = northstar_score::MOTHLIGHT_LODGE;
            ensure!(
                tune.map == "MnMothlightLodge"
                    && pack.data().map_music(tune.map)? == Some("MUSIC_MN_TUCK_IN")
                    && !pack.data().audio.iter().any(|asset| asset.id == tune.id),
                "unexpected Mothlight Lodge score"
            );
            minnesota_music::install_program(pack, &tune)?;
            minnesota_music::assign_music(pack, tune.map, tune.id)?;
            pack.audio_manifest =
                ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
            Ok(())
        },
    )
}
