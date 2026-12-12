//! First Light is a music-only revision of the two photography campaigns.
use std::collections::BTreeSet;

use anyhow::{Result, ensure};
use crystal_audio::synth;

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MinnesotaTune, ModpackAudioManifest, minnesota_music,
    northstar_friend, northstar_journey_revision, northstar_score,
};

/// Refresh the map and event music and add both of Josie's cues.
/// The caller supplies the regional album in the same order as the Explorer.
///
/// # Errors
/// Rejects different parent archives, missing or duplicate music, unequal parts,
/// or changes to the hosted edition outside the soundtrack.
pub fn build_northstar_first_light_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
    album: &[MinnesotaTune],
) -> Result<[CompiledGamePack; 2]> {
    let mut ids = BTreeSet::new();
    let mut updates = Vec::new();
    let data = standard.pack().data();
    for tune in album.iter().chain(&northstar_score::LOOPS) {
        ensure!(ids.insert(tune.id), "repeated tune {}", tune.id);
        let old = data
            .audio
            .iter()
            .find(|a| a.id == tune.id)
            .and_then(|a| a.midi_program.as_ref());
        let encoded = synth::encode_midi(&tune.program()?)?;
        if !old.is_some_and(|program| program.midi_base64 == encoded) {
            updates.push(*tune);
        }
    }
    ids.extend(northstar_score::FINITE.map(|(tune, _)| tune.id));
    let original: BTreeSet<_> = data
        .audio
        .iter()
        .map(|a| a.id.as_str())
        .filter(|id| id.starts_with("MUSIC_MN_"))
        .collect();
    ensure!(ids == original, "album differs from the Friend campaign");
    updates.extend([
        northstar_score::FRIEND,
        northstar_score::FRIEND_BATTLE,
        northstar_score::GRAND_MARAIS,
    ]);
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        if standard.pack_content_hash()? == northstar_friend::FRIEND_V02[0].1 {
            northstar_friend::FRIEND_V02
        } else {
            northstar_friend::FRIEND
        },
        19,
        "northstar-first-light-v1",
        |pack| {
            for tune in &updates {
                minnesota_music::install_program(pack, tune)?;
            }
            for name in [
                "MnGrandMarais",
                "MnMaraisCedarApproach",
                "MnGrandMaraisShoreGate",
            ] {
                ensure!(
                    pack.data().map_music(name)? == Some("MUSIC_MN_ARTIST_POINT"),
                    "unexpected previous music in {name}"
                );
                minnesota_music::assign_music(pack, name, northstar_score::GRAND_MARAIS.id)?;
            }
            pack.audio_manifest =
                ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
            Ok(())
        },
    )
}
