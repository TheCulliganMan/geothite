//! Overture revises the regional score and adds three trainer music pairs.

use anyhow::{Context, Result, ensure};

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MinnesotaTune, ModpackAudioManifest, minnesota_music,
    northstar_friend, northstar_journey_revision, northstar_score,
};

/// Reorchestrated Halls cues, in listening order. Map assignments stay intact.
pub const OVERTURE_ARRANGEMENTS: &[&str] = &[
    "MUSIC_MN_PORCH_LIGHT",
    MinnesotaTune::KITE_STRING.id,
    MinnesotaTune::GRASS_STAINS.id,
    MinnesotaTune::ROUTE_06.id,
    MinnesotaTune::ROUTE_07.id,
    MinnesotaTune::ROUTE_09.id,
    MinnesotaTune::ROUTE_15.id,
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

/// Replace Screen Door Morning in both Cadence editions without changing map assignments.
///
/// # Errors
/// Rejects unrecognized parents, missing or unchanged music, invalid loop
/// points, or differences in the hosted overlay.
pub fn build_northstar_daybreak_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::CADENCE,
        31,
        "northstar-daybreak-v1",
        |pack| {
            let tune = minnesota_music::WILD_RICE_TUNES
                .iter()
                .find(|tune| tune.id == "MUSIC_MN_SCREEN_DOOR")
                .context("missing Screen Door Morning score")?;
            let index = pack
                .data
                .audio
                .iter()
                .position(|asset| asset.id == tune.id)
                .context("missing Cadence recording of Screen Door Morning")?;
            let previous_hash = pack.data.audio[index].payload_hash.clone();
            let (start, end) = minnesota_music::install_program(pack, tune)?;
            ensure!(start > 0 && start < end, "invalid Screen Door Morning loop");
            ensure!(
                pack.data.audio[index].payload_hash != previous_hash,
                "unchanged Screen Door Morning recording"
            );
            pack.audio_manifest =
                ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
            Ok(())
        },
    )
}
