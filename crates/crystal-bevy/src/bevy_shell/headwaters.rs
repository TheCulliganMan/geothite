//! Play the revised Headwaters in editions that shipped its original recording.

use std::sync::LazyLock;

use anyhow::{Result, anyhow};
use crystal_assets::MinnesotaTune;
use crystal_audio::{AudioPcmFormat, AudioProgramSource, synth};

const ORIGINAL_HASH: &str = "1d12f7a1";
const REVISED_HASH: &str = "79dfcbf8";
const LOOP_START: usize = 141_764;
const FRAMES: usize = 1_417_639;
const FORMAT: AudioPcmFormat = AudioPcmFormat {
    sample_rate_hz: 22_050,
    channels: 2,
    bits_per_sample: 16,
};

// Preserve the pack and its save identity. Only the playback copy changes,
// before either backend decodes and verifies the MIDI against its PCM hash.
pub(super) fn music_source(
    id: &str,
    title: Option<&str>,
    source: &AudioProgramSource,
) -> Result<AudioProgramSource> {
    if id == MinnesotaTune::HEADWATERS.id
        && title == Some(id)
        && let AudioProgramSource::Midi {
            format,
            byte_len,
            payload_hash,
            loop_start_sample: Some(LOOP_START),
            loop_end_sample: Some(FRAMES),
            ..
        } = source
        && payload_hash == ORIGINAL_HASH
        && *format == FORMAT
        && *byte_len == FRAMES * 4
    {
        // An uncached title can poll its audio worker over several frames.
        // Compile the staves once, even when the film preload was skipped.
        static MIDI: LazyLock<Result<String>> =
            LazyLock::new(|| synth::encode_midi(&MinnesotaTune::HEADWATERS.program()?));
        let midi = MIDI
            .as_ref()
            .map_err(|error| anyhow!("compile revised Headwaters: {error:#}"))?;
        return Ok(AudioProgramSource::Midi {
            midi_base64: midi.clone(),
            format: FORMAT,
            byte_len: *byte_len,
            payload_hash: REVISED_HASH.into(),
            loop_start_sample: Some(LOOP_START),
            loop_end_sample: Some(FRAMES),
        });
    }
    Ok(source.clone())
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use crystal_audio::{AudioProgramSource, pcm};

    use super::{FORMAT, FRAMES, LOOP_START, ORIGINAL_HASH};

    const TITLE: &str = "MUSIC_MN_HEADWATERS";

    fn midi(hash: &str) -> AudioProgramSource {
        AudioProgramSource::Midi {
            midi_base64: "pack-provided program".into(),
            format: FORMAT,
            byte_len: FRAMES * 4,
            payload_hash: hash.into(),
            loop_start_sample: Some(LOOP_START),
            loop_end_sample: Some(FRAMES),
        }
    }

    #[test]
    fn original_title_uses_the_verified_score() -> Result<()> {
        let source = super::music_source(TITLE, Some(TITLE), &midi(ORIGINAL_HASH))?;
        let song = pcm::decode_program_source(source)?;
        assert_eq!(song.loop_range, Some((LOOP_START, FRAMES)));
        assert_eq!(song.samples.len(), FRAMES * 2);
        Ok(())
    }

    #[test]
    fn custom_music_and_other_titles_retain_their_own_programs() -> Result<()> {
        let other = "MUSIC_MN_NORTH_STAR";
        for (id, title, hash) in [
            (TITLE, Some(TITLE), "12345678"),
            (TITLE, Some(TITLE), super::REVISED_HASH),
            (TITLE, Some(other), ORIGINAL_HASH),
            (TITLE, None, ORIGINAL_HASH),
            (other, Some(other), ORIGINAL_HASH),
        ] {
            let source = midi(hash);
            assert_eq!(super::music_source(id, title, &source)?, source);
        }
        let mut custom_loop = midi(ORIGINAL_HASH);
        if let AudioProgramSource::Midi {
            loop_start_sample, ..
        } = &mut custom_loop
        {
            *loop_start_sample = Some(0);
        }
        assert_eq!(
            super::music_source(TITLE, Some(TITLE), &custom_loop)?,
            custom_loop
        );
        Ok(())
    }
}
