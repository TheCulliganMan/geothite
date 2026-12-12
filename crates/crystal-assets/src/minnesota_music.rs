//! Original four-channel themes for Minnesota.
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_audio::synth::{self, SynthContext};
use crystal_audio::{AudioPcmFormat, pcm, wav};

use crate::{
    CompiledGamePack, MinnesotaTune, ModpackAudioManifest, minnesota_audio,
    minnesota_score as score,
};

/// The original twelve Minnesota themes, in Wild Rice listening order.
pub const WILD_RICE_TUNES: [MinnesotaTune; 12] = score::TUNES;

/// Publish a complete regional score, leaving legacy cues available to other regions.
/// Each location names a cue from this score. An event cue may have no location.
/// Including Headwaters selects it for the regional title, after the opening film.
///
/// # Errors
/// Rejects duplicate IDs, non-Minnesota targets, missing maps, malformed music,
/// or an invalid pack before any file is written.
pub fn build_minnesota_soundtrack(
    base: &CompiledGamePack,
    tunes: &[MinnesotaTune],
    locations: &std::collections::BTreeMap<String, &'static str>,
) -> Result<CompiledGamePack> {
    crate::verify_compiled_game_pack_for_runtime(base)?;
    let mut pack = base.clone();
    let mut ids = std::collections::BTreeSet::new();
    for tune in tunes {
        ensure!(
            tune.id.starts_with("MUSIC_MN_") && ids.insert(tune.id),
            "invalid or duplicate cue {}",
            tune.id
        );
        install_program(&mut pack, tune)?;
    }
    if ids.contains("MUSIC_MN_HEADWATERS") {
        pack.data.runtime_title_screen.title_music = Some("MUSIC_MN_HEADWATERS".into());
    }
    for (name, id) in locations {
        ensure!(
            name.starts_with("Mn") && ids.contains(id),
            "invalid cue {id} for {name}"
        );
        assign_music(&mut pack, name, id)?;
    }
    minnesota_audio::finish(pack)
}

/// Install the themes on their maps. Reinstalling replaces only the
/// authored cues with matching IDs and preserves other music and sounds.
///
/// # Errors
/// Rejects a non-MIDI pack, missing map, invalid score, or failed verification.
pub fn build_minnesota_music(base: &CompiledGamePack) -> Result<CompiledGamePack> {
    crate::verify_compiled_game_pack_for_runtime(base)?;
    let mut pack = base.clone();
    for tune in score::TUNES {
        install_tune(&mut pack, &tune)?;
    }
    minnesota_audio::finish(pack)
}

// A fair-only revision must leave the cues at all four other locations alone.
// The paired publisher refreshes the pack identity once its save policy is in place.
pub(super) fn install_midway(pack: &mut CompiledGamePack) -> Result<()> {
    let tune = score::TUNES
        .into_iter()
        .find(|tune| tune.map == "MnStateFairgrounds")
        .context("missing Midway score")?;
    let expected_loop = install_tune(pack, &tune)?;
    let decoded = decode_tune(pack, &tune)?;
    ensure!(
        decoded.loop_range == Some(expected_loop),
        "Midway loop does not match the synthesized score"
    );
    pack.audio_manifest =
        ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
    Ok(())
}

fn install_tune(pack: &mut CompiledGamePack, tune: &score::Tune) -> Result<(usize, usize)> {
    let range = install_program(pack, tune)?;
    assign_music(pack, tune.map, tune.id)?;
    Ok(range)
}

pub(super) fn install_program(
    pack: &mut CompiledGamePack,
    tune: &score::Tune,
) -> Result<(usize, usize)> {
    ensure!(
        pack.audio_compression.as_deref() == Some(crate::PACK_AUDIO_COMPRESSION_MIDI),
        "map music requires a MIDI pack"
    );
    let program = tune.program()?;
    let timing = synth::source_channel_timing(&program)?;
    ensure!(
        timing.looping_channels == [1, 2, 3, 4]
            && timing
                .channel_frames
                .values()
                .all(|&n| n == timing.channel_frames[&1]),
        "unequal parts in {}",
        tune.id
    );
    let rendered = synth::render(&program, SynthContext::cartridge()?)?;
    let start = rendered
        .loop_samples
        .get(&1)
        .context("missing music loop")?
        .div_ceil(2);
    // Each voice rounds note boundaries independently. At 22,050 Hz the
    // same tick can fall one sample either side of a rounding boundary.
    ensure!(
        rendered.loop_samples.len() == 4
            && rendered
                .loop_samples
                .values()
                .all(|n| n.div_ceil(2).abs_diff(start) <= 1),
        "parts return at different times in {}",
        tune.id
    );
    let pcm = rendered.downsample();
    minnesota_audio::install(pack, tune.id, &program, &pcm, Some(start))?;
    Ok((start, pcm.len() / 2))
}

pub(super) fn assign_music(pack: &mut CompiledGamePack, name: &str, id: &str) -> Result<()> {
    let map = pack
        .data
        .maps
        .get_mut(name)
        .with_context(|| format!("missing music location {name}"))?;
    map.attributes.music = Some(id.into());
    if let Some(attributes) = pack.data.map_attributes.get_mut(name) {
        attributes.music = Some(id.into());
    }
    Ok(())
}

/// Decode each map's published program through the player integrity checks
/// and export its introduction and one complete loop as an external WAV.
/// The complete recording separates those same tracks by one second.
///
/// # Errors
/// Returns an error for a missing or mismatched cue, invalid integrity or loop
/// metadata, an output directory in the checkout, or a failed file operation.
pub fn export_minnesota_music(pack: &CompiledGamePack, directory: &Path) -> Result<()> {
    std::fs::create_dir_all(directory)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    ensure!(
        !directory.canonicalize()?.starts_with(root),
        "choose an external WAV directory"
    );
    let mut album = Vec::new();
    for tune in score::TUNES {
        let decoded = decode_tune(pack, &tune)?;
        wav::write_canonical_wav(
            &directory.join(format!("{}.wav", tune.id)),
            &decoded.samples,
        )?;
        if !album.is_empty() {
            album.extend(std::iter::repeat_n(0, 2 * 22050));
        }
        album.extend_from_slice(&decoded.samples);
    }
    wav::write_canonical_wav(&directory.join("wildrice-suite.wav"), &album)
}

fn decode_tune(pack: &CompiledGamePack, tune: &score::Tune) -> Result<pcm::DecodedPcmAudio> {
    ensure!(
        pack.data.map_music(tune.map)? == Some(tune.id),
        "unexpected cue for {}",
        tune.map
    );
    let asset = pack
        .data
        .audio
        .iter()
        .find(|a| a.id == tune.id)
        .context("missing theme")?;
    let decoded = pcm::decode_midi_pcm(
        &asset
            .midi_program
            .as_ref()
            .context("missing program")?
            .midi_base64,
        AudioPcmFormat {
            sample_rate_hz: 22050,
            channels: 2,
            bits_per_sample: 16,
        },
        asset.pcm_frame_count.context("missing frames")? * 4,
        asset.payload_hash.as_deref().context("missing PCM hash")?,
        asset.loop_start_sample,
        asset.loop_end_sample,
    )?;
    ensure!(decoded.loop_range.is_some(), "missing music loop");
    Ok(decoded)
}
