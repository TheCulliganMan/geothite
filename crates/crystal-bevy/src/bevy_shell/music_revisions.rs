//! Update specific shipped recordings without changing the pack or its save identity.

use std::sync::OnceLock;

use anyhow::{Result, anyhow};
use crystal_assets::MinnesotaTune;
use crystal_audio::{AudioPcmFormat, AudioProgramSource, synth};

const FORMAT: AudioPcmFormat = AudioPcmFormat {
    sample_rate_hz: 22_050,
    channels: 2,
    bits_per_sample: 16,
};

#[derive(Clone, Copy)]
struct Recording {
    hash: &'static str,
    loop_start: usize,
    frames: usize,
}

impl Recording {
    const fn new(hash: &'static str, loop_start: usize, frames: usize) -> Self {
        Self {
            hash,
            loop_start,
            frames,
        }
    }

    fn matches(self, source: &AudioProgramSource) -> bool {
        matches!(source, AudioProgramSource::Midi {
            format,
            byte_len,
            payload_hash,
            loop_start_sample: Some(start),
            loop_end_sample: Some(end),
            ..
        } if *format == FORMAT && *byte_len == self.frames * 4
            && payload_hash == self.hash && *start == self.loop_start && *end == self.frames)
    }

    fn source(self, midi_base64: String) -> AudioProgramSource {
        AudioProgramSource::Midi {
            midi_base64,
            format: FORMAT,
            byte_len: self.frames * 4,
            payload_hash: self.hash.into(),
            loop_start_sample: Some(self.loop_start),
            loop_end_sample: Some(self.frames),
        }
    }
}

struct Revision {
    tune: MinnesotaTune,
    shipped: Recording,
    current: Recording,
    midi: OnceLock<Result<String>>,
}

// Only compile a score when requested. The browser can poll the same request
// for several frames while its worker renders and verifies the new PCM.
static REVISIONS: [Revision; 4] = [
    Revision {
        tune: MinnesotaTune::HEADWATERS,
        shipped: Recording::new("1d12f7a1", 141_764, 1_417_639),
        current: Recording::new("79dfcbf8", 141_764, 1_417_639),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::JACKRABBIT,
        shipped: Recording::new("e32afce5", 118_137, 2_008_321),
        current: Recording::new("31f7d925", 94_509, 2_740_768),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::WHITECAPS,
        shipped: Recording::new("31cf139d", 124_043, 2_108_738),
        current: Recording::new("ab6892c9", 106_323, 2_658_072),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::SWITCHBACK,
        shipped: Recording::new("85f2ef71", 141_764, 2_409_986),
        current: Recording::new("08d72a15", 94_509, 3_118_805),
        midi: OnceLock::new(),
    },
];

pub(super) fn music_source(
    id: &str,
    title: Option<&str>,
    source: &AudioProgramSource,
) -> Result<AudioProgramSource> {
    if id == MinnesotaTune::HEADWATERS.id && title != Some(id) {
        return Ok(source.clone());
    }
    let Some(revision) = REVISIONS
        .iter()
        .find(|r| r.tune.id == id && r.shipped.matches(source))
    else {
        return Ok(source.clone());
    };
    let midi = revision
        .midi
        .get_or_init(|| synth::encode_midi(&revision.tune.program()?))
        .as_ref()
        .map_err(|error| anyhow!("compile revised {id}: {error:#}"))?;
    Ok(revision.current.source(midi.clone()))
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use crystal_assets::MinnesotaTune;
    use crystal_audio::pcm;

    use super::{REVISIONS, music_source};

    #[test]
    fn shipped_recordings_use_the_verified_scores() -> Result<()> {
        for revision in &REVISIONS {
            let original = revision.shipped.source("pack-provided program".into());
            let source = music_source(
                revision.tune.id,
                Some(MinnesotaTune::HEADWATERS.id),
                &original,
            )?;
            let song = pcm::decode_program_source(source)?;
            let expected = revision.current;
            assert_eq!(
                song.loop_range,
                Some((expected.loop_start, expected.frames))
            );
            assert_eq!(song.samples.len(), expected.frames * 2);
        }
        Ok(())
    }

    #[test]
    fn custom_music_and_other_titles_retain_their_own_programs() -> Result<()> {
        let title = MinnesotaTune::HEADWATERS.id;
        let other = "MUSIC_MN_NORTH_STAR";
        for revision in &REVISIONS {
            let id = revision.tune.id;
            let mut custom_hash = revision.shipped;
            custom_hash.hash = "12345678";
            let mut custom_loop = revision.shipped;
            custom_loop.loop_start = 0;
            for recording in [custom_hash, custom_loop, revision.current] {
                let source = recording.source("custom".into());
                assert_eq!(music_source(id, Some(title), &source)?, source);
            }
            let source = revision.shipped.source("original".into());
            assert_eq!(music_source(other, Some(other), &source)?, source);
            if id == title {
                assert_eq!(music_source(id, Some(other), &source)?, source);
                assert_eq!(music_source(id, None, &source)?, source);
            }
        }
        Ok(())
    }
}
