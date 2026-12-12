//! Shared publication path for synthesized Minnesota cries and map music.
use anyhow::{Result, ensure};
use crystal_audio::synth::{self, Program};

use crate::{CompiledGamePack, ModpackAudioAsset, ModpackAudioKind, ModpackAudioManifest};
use crate::{ModpackAudioSource, ModpackMidiAudioProgram, ModpackPcmAudioFormat};

fn pcm_hash(pcm: &[i16]) -> u32 {
    pcm.iter()
        .flat_map(|sample| sample.to_le_bytes())
        .fold(2166136261u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(16777619)
        })
}

pub(super) fn install(
    pack: &mut CompiledGamePack,
    id: &str,
    program: &Program,
    pcm: &[i16],
    loop_start: Option<usize>,
) -> Result<u32> {
    let hash = pcm_hash(pcm);
    let (directory, kind) = if id.starts_with("MUSIC_MN_") {
        ("music", ModpackAudioKind::Music)
    } else {
        ensure!(loop_start.is_none(), "unexpected loop on {id}");
        ("cries", ModpackAudioKind::Cry)
    };
    let frames = pcm.len() / 2;
    let asset = ModpackAudioAsset {
        id: id.into(),
        path: format!("audio/{directory}/{id}.mid"),
        kind,
        source: ModpackAudioSource::Midi,
        sfx_priority: None,
        pcm_format: Some(ModpackPcmAudioFormat {
            sample_rate_hz: 22050,
            channels: 2,
            bits_per_sample: 16,
        }),
        pcm_frame_count: Some(frames),
        payload_hash: Some(format!("{hash:08x}")),
        loop_start_sample: loop_start,
        loop_end_sample: loop_start.map(|_| frames),
        midi_program: Some(ModpackMidiAudioProgram {
            profile: program.profile.clone(),
            midi_base64: synth::encode_midi(program)?,
        }),
    };
    asset.validate()?;
    if let Some(existing) = pack.data.audio.iter_mut().find(|a| a.id == id) {
        ensure!(existing.kind == kind, "audio kind conflict for {id}");
        *existing = asset;
    } else {
        pack.data.audio.push(asset);
    }
    Ok(hash)
}

pub(super) fn finish(mut pack: CompiledGamePack) -> Result<CompiledGamePack> {
    pack.audio_manifest =
        ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
    pack.identity = crate::derive_compiled_game_pack_identity_from_manifest(
        pack.format_version,
        &pack.data,
        &pack.audio_manifest,
        &pack.runtime_files,
        &pack.report,
    )?;
    crate::verify_compiled_game_pack_for_runtime(&pack)?;
    Ok(pack)
}
