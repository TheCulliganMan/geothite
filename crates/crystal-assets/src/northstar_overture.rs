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

/// Extend the Gym Leader theme in both published Encore editions.
///
/// # Errors
/// Rejects unrecognized parents, a missing or invalid arrangement, a loop
/// that did not grow, or differences in the hosted overlay.
pub fn build_northstar_crescendo_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::ENCORE,
        28,
        "northstar-crescendo-v1",
        |pack| {
            let tune = northstar_score::NO_GROUND_GIVEN;
            let original = pack
                .data
                .audio
                .iter()
                .find(|asset| asset.id == tune.id)
                .context("missing Encore Gym Leader theme")?;
            let old_start = original
                .loop_start_sample
                .context("missing Encore loop start")?;
            let old_end = original
                .loop_end_sample
                .context("missing Encore loop end")?;
            let (start, end) = minnesota_music::install_program(pack, &tune)?;
            ensure!(
                start > 0 && (start..end).len() > (old_start..old_end).len(),
                "expected a longer Gym Leader loop after the opening"
            );
            pack.audio_manifest =
                ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
            Ok(())
        },
    )
}
