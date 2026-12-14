//! Overture revises the regional score and adds three trainer music pairs.

use anyhow::{Context, Result, ensure};

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MinnesotaTune, ModpackAudioManifest, minnesota_music,
    northstar_friend, northstar_journey_revision, northstar_score,
};

/// Reorchestrated Halls cues, in listening order. Map assignments stay intact.
pub const OVERTURE_ARRANGEMENTS: &[&str] = &[
    "MUSIC_MN_PORCH_LIGHT",
    "MUSIC_MN_KITE_STRING",
    "MUSIC_MN_GRASS_STAINS",
    "MUSIC_MN_ROUTE_06",
    "MUSIC_MN_ROUTE_07",
    "MUSIC_MN_ROUTE_09",
    "MUSIC_MN_ROUTE_15",
    "MUSIC_MN_POSTCARDS",
    "MUSIC_MN_COTTONWOOD",
    "MUSIC_MN_LAKE_STREET",
    "MUSIC_MN_MIDWAY",
    "MUSIC_MN_ELEVATOR",
    "MUSIC_MN_SCREEN_DOOR",
    "MUSIC_MN_KITCHEN_WINDOW",
    "MUSIC_MN_SUNPATCH",
];

/// Update both Halls editions from the current album and retain their save lineage.
///
/// # Errors
/// Rejects unexpected parents, duplicate or invalid cues, and differences between
/// the hosted overlay and the independently updated hosted archive.
pub fn build_northstar_overture_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
    album: &[MinnesotaTune],
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::HALLS,
        26,
        "northstar-overture-v1",
        |pack| {
            for &id in OVERTURE_ARRANGEMENTS {
                let mut matches = album.iter().filter(|tune| tune.id == id);
                let tune = matches
                    .next()
                    .with_context(|| format!("missing score {id}"))?;
                ensure!(matches.next().is_none(), "duplicate score {id}");
                ensure!(
                    pack.data.audio.iter().any(|asset| asset.id == id),
                    "missing Halls cue {id}"
                );
                minnesota_music::install_program(pack, tune)?;
            }
            for tune in northstar_score::TRAINER_THEMES {
                ensure!(
                    !pack.data.audio.iter().any(|asset| asset.id == tune.id),
                    "trainer cue {} would replace existing audio",
                    tune.id
                );
                minnesota_music::install_program(pack, &tune)?;
            }
            pack.audio_manifest =
                ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
            Ok(())
        },
    )
}

/// Battle arrangements revised after Overture. The approach cues stay intact.
pub const ENCORE_BATTLES: [MinnesotaTune; 4] = [
    northstar_score::WHITECAPS,
    northstar_score::JACKRABBIT,
    northstar_score::SWITCHBACK,
    northstar_score::NO_GROUND_GIVEN,
];

/// Build the Encore mix for both published Overture editions.
///
/// # Errors
/// Rejects unrecognized parent archives, absent cues and any change to
/// the hosted overlay beyond the four battle recordings.
pub fn build_northstar_encore_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::OVERTURE,
        27,
        "northstar-encore-v1",
        |pack| {
            for tune in ENCORE_BATTLES {
                ensure!(
                    pack.data.audio.iter().any(|asset| asset.id == tune.id),
                    "missing Overture cue {}",
                    tune.id
                );
                minnesota_music::install_program(pack, &tune)?;
            }
            pack.audio_manifest =
                ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
            Ok(())
        },
    )
}
