//! Verified installation metadata. Keep authored order and exact MIDI bytes,
//! sharing one on-disk payload between playback and source-clock consumers.
use anyhow::{Context, Result};
use crystal_assets::{
    ModpackAudioAsset, ModpackAudioKind, ModpackAudioSource, ModpackMidiAudioProgram,
    ModpackPcmAudioFormat,
};
use crystal_audio::AudioProgramSource;
use serde::{Deserialize, Serialize};

use crate::RuntimeAudioCatalog;

#[derive(Serialize, Deserialize)]
pub(super) enum Binding {
    Independent(ModpackAudioAsset),
    Playback {
        id: String,
        path: String,
        kind: ModpackAudioKind,
        priority: Option<u8>,
        format: Option<ModpackPcmAudioFormat>,
        frames: Option<usize>,
        hash: Option<String>,
        start: Option<usize>,
        end: Option<usize>,
        profile: String,
    },
}

fn program<'a>(catalog: &'a RuntimeAudioCatalog, kind: ModpackAudioKind, id: &str) -> Option<&'a str> {
    let programs = match kind {
        ModpackAudioKind::Music => catalog.music(),
        ModpackAudioKind::SoundEffect => catalog.sound_effects(),
        ModpackAudioKind::Cry => catalog.cries(),
    };
    match &programs.get(id)?.source {
        AudioProgramSource::Midi { midi_base64, .. } => Some(midi_base64),
        _ => None,
    }
}

pub(super) fn bind(assets: Vec<ModpackAudioAsset>, catalog: &RuntimeAudioCatalog) -> Vec<Binding> {
    assets.into_iter().map(|asset| {
        if asset.source == ModpackAudioSource::Midi
            && let Some(midi) = &asset.midi_program
            && program(catalog, asset.kind, &asset.id) == Some(midi.midi_base64.as_str())
        {
            Binding::Playback {
                id: asset.id,
                path: asset.path,
                kind: asset.kind,
                priority: asset.sfx_priority,
                format: asset.pcm_format,
                frames: asset.pcm_frame_count,
                hash: asset.payload_hash,
                start: asset.loop_start_sample,
                end: asset.loop_end_sample,
                profile: midi.profile.clone(),
            }
        } else {
            Binding::Independent(asset)
        }
    }).collect()
}

pub(super) fn restore(bindings: Vec<Binding>, catalog: &RuntimeAudioCatalog) -> Result<Vec<ModpackAudioAsset>> {
    bindings.into_iter().map(|binding| match binding {
        Binding::Independent(asset) => Ok(asset),
        Binding::Playback { id, path, kind, priority, format, frames, hash, start, end, profile } => {
            let bytes = program(catalog, kind, &id).context("missing installed MIDI program")?;
            Ok(ModpackAudioAsset {
                id,
                path,
                kind,
                source: ModpackAudioSource::Midi,
                sfx_priority: priority,
                pcm_format: format,
                pcm_frame_count: frames,
                payload_hash: hash,
                loop_start_sample: start,
                loop_end_sample: end,
                midi_program: Some(ModpackMidiAudioProgram {
                    profile,
                    midi_base64: bytes.to_owned(),
                }),
            })
        }
    }).collect()
}
