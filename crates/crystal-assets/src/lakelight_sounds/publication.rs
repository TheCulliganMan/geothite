use anyhow::{Context, Result, ensure};
use crystal_audio::original_cry::CryScore;
use crystal_audio::synth::{self, SynthContext};

use super::scores;
use crate::lakelight_animations::LAKELIGHT_MOVES;
use crate::{CompiledGamePack, ModpackAudioAsset, ModpackAudioKind, ModpackAudioManifest};
use crate::{ModpackAudioSource, ModpackMidiAudioProgram};

/// Append two new, non-looping SFX per move and refresh the audio manifest.
/// Reject duplicate IDs, non-MIDI parents, invalid scores, and overlong cues.
pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    ensure!(
        pack.audio_compression.as_deref() == Some(crate::PACK_AUDIO_COMPRESSION_MIDI),
        "Lakelight attacks require a MIDI pack"
    );
    // Borrow the existing contact priority. Equal priority lets impact replace
    // a late launch sound even if the audio device is behind the VM.
    let priority = pack
        .data
        .audio
        .iter()
        .find(|a| a.kind == ModpackAudioKind::SoundEffect && a.id == "SFX_COMET_PUNCH")
        .and_then(|a| a.sfx_priority)
        .context("missing battle contact SFX priority")?;
    let context = SynthContext::cartridge()?;
    for id in LAKELIGHT_MOVES {
        for asset in pair(id, priority, &context)? {
            crate::insert_audio_asset(&mut pack.data.audio, asset)?;
        }
    }
    pack.audio_manifest =
        ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
    Ok(())
}

fn pair(id: &str, priority: u8, context: &SynthContext) -> Result<[ModpackAudioAsset; 2]> {
    let scores = scores::for_move(id)?;
    Ok([
        effect(
            format!("SFX_MN_{id}_CAST"),
            scores.cast,
            40,
            priority,
            context,
        )?,
        effect(
            format!("SFX_MN_{id}_HIT"),
            scores.hit,
            27,
            priority,
            context,
        )?,
    ])
}

fn effect(
    id: String,
    score: CryScore,
    budget: usize,
    priority: u8,
    context: &SynthContext,
) -> Result<ModpackAudioAsset> {
    // Reuse the two-pulse and noise score compiler at native pitch and tempo.
    // Clear both optional register words so the hardware clock treats this
    // as an ordinary effect, with no species pitch or cry-length flags.
    let mut program = score
        .program(0, 256)
        .with_context(|| format!("score {id}"))?;
    program.cry_pitch = None;
    program.cry_length = None;
    let rendered =
        synth::render(&program, context.clone()).with_context(|| format!("render {id}"))?;
    ensure!(
        rendered.loop_samples.is_empty()
            && rendered
                .channel_frames
                .values()
                .all(|&frames| frames <= budget)
            && rendered
                .channel_nonzero
                .values()
                .all(|&samples| samples > 0),
        "silent, looping or overlong sound effect {id}"
    );
    let pcm = rendered.downsample();
    let bytes = pcm.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<_>>();
    Ok(ModpackAudioAsset {
        path: format!("audio/sfx/{id}.mid"),
        id,
        kind: ModpackAudioKind::SoundEffect,
        source: ModpackAudioSource::Midi,
        sfx_priority: Some(priority),
        pcm_format: Some(crate::canonical_pcm_format()),
        pcm_frame_count: Some(pcm.len() / 2),
        payload_hash: Some(format!("{:08x}", crate::fnv1a32_bytes(&bytes))),
        loop_start_sample: None,
        loop_end_sample: None,
        midi_program: Some(ModpackMidiAudioProgram {
            midi_base64: synth::encode_midi(&program)?,
            profile: program.profile,
        }),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crystal_audio::synth::{self, SynthContext};
    use crystal_audio::{AudioPcmFormat, pcm};

    use crate::{ModpackAudioKind, lakelight_animations};

    // Collect actual animation cue slots in VM frames. The wait instruction
    // itself consumes one frame in addition to its operand.
    fn sound_slots(script: &[String]) -> anyhow::Result<Vec<(&str, usize)>> {
        let mut events = Vec::new();
        let mut frame = 0;
        for command in script {
            if let Some(wait) = command.strip_prefix("anim_wait ") {
                frame += wait.parse::<usize>()? + 1;
            } else if let Some(sound) = command.strip_prefix("anim_sound ") {
                events.push((
                    sound.rsplit(',').next().expect("sound operand").trim(),
                    frame,
                ));
            }
        }
        events.push(("", frame));
        Ok(events
            .windows(2)
            .map(|pair| (pair[0].0, pair[1].1 - pair[0].1))
            .collect())
    }

    #[test]
    fn lakelight_effects_round_trip_as_distinct_finite_sounds() -> anyhow::Result<()> {
        let context = SynthContext::cartridge()?;
        let mut hashes = BTreeSet::new();
        for (id, script) in lakelight_animations::programs() {
            let slots = sound_slots(&script)?;
            assert_eq!(slots.len(), 2, "{id} needs both launch and contact");
            for (asset, (sound, frames)) in super::pair(id, 78, &context)?.into_iter().zip(slots) {
                asset.validate()?;
                assert_eq!(asset.id, sound);
                assert_eq!(asset.kind, ModpackAudioKind::SoundEffect);
                assert_eq!(asset.sfx_priority, Some(78));
                let midi = asset.midi_program.expect("embedded battle score");
                let program = synth::decode_midi(&midi.midi_base64)?;
                assert_eq!((program.cry_pitch, program.cry_length), (None, None));
                let timing = synth::source_channel_timing(&program)?;
                assert!(timing.looping_channels.is_empty());
                assert!(
                    timing
                        .channel_frames
                        .values()
                        .all(|&duration| duration <= frames),
                    "{sound} exceeds its {frames}-frame animation slot"
                );
                assert_eq!(
                    timing.channel_frames.keys().copied().collect::<Vec<_>>(),
                    [5, 6, 8]
                );
                let hash = asset.payload_hash.expect("PCM hash");
                let format = asset.pcm_format.expect("PCM format");
                let decoded = pcm::decode_midi_pcm(
                    &midi.midi_base64,
                    AudioPcmFormat {
                        sample_rate_hz: format.sample_rate_hz,
                        channels: format.channels,
                        bits_per_sample: format.bits_per_sample,
                    },
                    asset.pcm_frame_count.expect("PCM frame count") * 4,
                    &hash,
                    asset.loop_start_sample,
                    asset.loop_end_sample,
                )?;
                assert!(decoded.loop_range.is_none());
                assert!(hashes.insert(hash), "repeated PCM for {}", asset.id);
                let pcm = decoded.samples;
                assert!(
                    pcm.iter().any(|x| x.unsigned_abs() > 8000),
                    "quiet {}",
                    asset.id
                );
                assert!(
                    pcm.iter().all(|x| x.unsigned_abs() <= 24576),
                    "peak {}",
                    asset.id
                );
                assert!(
                    pcm[pcm.len() - 2..].iter().all(|x| x.unsigned_abs() <= 16),
                    "tail {}",
                    asset.id
                );
            }
        }
        assert_eq!(hashes.len(), 24);
        Ok(())
    }
}
