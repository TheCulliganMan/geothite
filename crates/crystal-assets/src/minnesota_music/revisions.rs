//! Play new and revised scores without changing the pack or its save identity.

#[path = "games.rs"]
pub mod games;

use std::sync::OnceLock;

use crate::MinnesotaTune;
use anyhow::{Result, anyhow};
use crystal_audio::{AudioPcmFormat, AudioProgramSource, synth};

const FORMAT: AudioPcmFormat = AudioPcmFormat {
    sample_rate_hz: 22_050,
    channels: 2,
    bits_per_sample: 16,
};

#[derive(Clone, Copy)]
struct Recording {
    hash: &'static str,
    loop_start: Option<usize>,
    frames: usize,
}

impl Recording {
    const fn new(hash: &'static str, loop_start: usize, frames: usize) -> Self {
        Self {
            hash,
            loop_start: Some(loop_start),
            frames,
        }
    }

    const fn one_shot(hash: &'static str, frames: usize) -> Self {
        Self {
            hash,
            loop_start: None,
            frames,
        }
    }

    fn loop_end(self) -> Option<usize> {
        self.loop_start.map(|_| self.frames)
    }

    fn matches(self, source: &AudioProgramSource) -> bool {
        matches!(source, AudioProgramSource::Midi {
            format,
            byte_len,
            payload_hash,
            loop_start_sample: start,
            loop_end_sample: end,
            ..
        } if *format == FORMAT && *byte_len == self.frames * 4
            && payload_hash == self.hash && *start == self.loop_start && *end == self.loop_end())
    }

    fn source(self, midi_base64: String) -> AudioProgramSource {
        AudioProgramSource::Midi {
            midi_base64,
            format: FORMAT,
            byte_len: self.frames * 4,
            payload_hash: self.hash.into(),
            loop_start_sample: self.loop_start,
            loop_end_sample: self.loop_end(),
        }
    }
}

struct Revision {
    tune: MinnesotaTune,
    shipped: &'static [Recording],
    current: Recording,
    midi: OnceLock<Result<String>>,
}

// Only compile a score when requested. The browser can poll the same request
// for several frames while its worker renders and verifies the new PCM.
static REVISIONS: [Revision; 12] = [
    Revision {
        tune: MinnesotaTune::ICE_OUT,
        shipped: &[
            Recording::one_shot("01631bd1", 823_264),
            Recording::one_shot("feb2710c", 823_264),
        ],
        current: Recording::one_shot("e4dca185", 823_264),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::HEADWATERS,
        shipped: &[
            Recording::new("1d12f7a1", 141_764, 1_417_639),
            Recording::new("79dfcbf8", 141_764, 1_417_639),
        ],
        current: Recording::new("f9daa064", 141_764, 1_417_639),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::KITE_STRING,
        shipped: &[Recording::new("63683999", 35_441, 1_169_552)],
        current: Recording::new("16709949", 53_161, 1_754_328),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::GRASS_STAINS,
        shipped: &[Recording::new("b4b8d759", 41_348, 1_033_695)],
        current: Recording::new("2ca55e4d", 47_255, 1_181_366),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::ROUTE_06,
        shipped: &[Recording::new("972b05fd", 85_649, 1_284_735)],
        current: Recording::new("c98055f5", 97_463, 1_639_145),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::ROUTE_07,
        shipped: &[Recording::new("c33e68a5", 82_696, 1_405_825)],
        current: Recording::new("efd7b86d", 94_509, 1_606_657),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::ROUTE_09,
        shipped: &[Recording::new("26147c11", 70_882, 1_204_993)],
        current: Recording::new("e9355df5", 94_509, 1_606_657),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::ROUTE_15,
        shipped: &[Recording::new("d52044f5", 41_348, 1_199_086)],
        current: Recording::new("0819d465", 53_161, 1_541_682),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::JACKRABBIT,
        shipped: &[Recording::new("e32afce5", 118_137, 2_008_321)],
        current: Recording::new("e0da0d61", 118_137, 3_425_960),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::WHITECAPS,
        shipped: &[Recording::new("31cf139d", 124_043, 2_108_738)],
        current: Recording::new("73d79c09", 106_323, 2_870_718),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::SWITCHBACK,
        shipped: &[Recording::new("85f2ef71", 141_764, 2_409_986)],
        current: Recording::new("d3efece1", 94_509, 2_740_768),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::LEGENDARY,
        shipped: &[Recording::new("6ee3ddf9", 70_882, 1_151_832)],
        current: Recording::new("cd633625", 118_137, 2_480_868),
        midi: OnceLock::new(),
    },
];

fn encoded_score<'a>(
    tune: &MinnesotaTune,
    cache: &'a OnceLock<Result<String>>,
) -> Result<&'a str> {
    cache
        .get_or_init(|| synth::encode_midi(&tune.program()?))
        .as_deref()
        .map_err(|error| anyhow!("compile {}: {error:#}", tune.id))
}

/// Playback markers in stereo frames, with an exclusive end. Keep the pack's
/// original bounds for validating the recording and its individual stems.
pub fn playback_loop(
    id: &str,
    checksum: &str,
    frames: usize,
    start: Option<usize>,
    end: Option<usize>,
) -> (Option<usize>, Option<usize>) {
    match (id, checksum, frames, start, end) {
        ("MUSIC_MN_SPARK_PLUG", "bf81eb65", 1_535_775, Some(118_137), Some(1_535_775)) => {
            // Join the two rests where the filter tails meet, before the pick
            // attack. Equal offsets keep the downbeat and loop period intact.
            const PICKUP: usize = 1_842;
            (Some(118_137 - PICKUP), Some(1_535_775 - PICKUP))
        }
        _ => (start, end),
    }
}

/// Select the score for playback, retaining the supplied program for custom recordings.
///
/// # Errors
/// Returns an error if the replacement score cannot be compiled or encoded.
pub fn music_source(
    id: &str,
    title: Option<&str>,
    source: &AudioProgramSource,
) -> Result<AudioProgramSource> {
    if id == MinnesotaTune::HEADWATERS.id && title != Some(id) {
        return Ok(source.clone());
    }
    let Some(revision) = REVISIONS
        .iter()
        .find(|r| r.tune.id == id && r.shipped.iter().any(|old| old.matches(source)))
    else {
        let mut playback = source.clone();
        if let AudioProgramSource::Midi {
            format,
            byte_len,
            payload_hash,
            loop_start_sample,
            loop_end_sample,
            ..
        } = &mut playback
            && *format == FORMAT
            && *byte_len % 4 == 0
        {
            (*loop_start_sample, *loop_end_sample) = playback_loop(
                id,
                payload_hash,
                *byte_len / 4,
                *loop_start_sample,
                *loop_end_sample,
            );
        }
        return Ok(playback);
    };
    Ok(revision
        .current
        .source(encoded_score(&revision.tune, &revision.midi)?.to_owned()))
}

/// Return new game music and revised opening, title, route and battle tracks for Sound Explorer.
/// Keep the original assets intact so their metadata still identifies the source edition.
///
/// # Errors
/// Returns an error if a selected score cannot be compiled or encoded.
#[cfg(feature = "pack-authoring")]
pub fn listening_recordings(
    assets: &[crate::ModpackAudioAsset],
) -> Result<Vec<crate::ModpackAudioAsset>> {
    let mut result = games::additional_recordings(assets)?;
    for revision in &REVISIONS {
        let Some(asset) = assets.iter().find(|asset| asset.id == revision.tune.id) else {
            continue;
        };
        let Some(format) = &asset.pcm_format else {
            continue;
        };
        if asset.kind != crate::ModpackAudioKind::Music
            || format.sample_rate_hz != FORMAT.sample_rate_hz
            || format.channels != FORMAT.channels
            || format.bits_per_sample != FORMAT.bits_per_sample
            || !revision.shipped.iter().any(|old| {
                asset.payload_hash.as_deref() == Some(old.hash)
                    && asset.pcm_frame_count == Some(old.frames)
                    && asset.loop_start_sample == old.loop_start
                    && asset.loop_end_sample == old.loop_end()
            })
        {
            continue;
        }
        let mut updated = asset.clone();
        let Some(program) = updated.midi_program.as_mut() else {
            continue;
        };
        program.midi_base64 = encoded_score(&revision.tune, &revision.midi)?.to_owned();
        let current = revision.current;
        updated.payload_hash = Some(current.hash.to_owned());
        updated.pcm_frame_count = Some(current.frames);
        updated.loop_start_sample = current.loop_start;
        updated.loop_end_sample = current.loop_end();
        result.push(updated);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use crate::MinnesotaTune;
    use anyhow::Result;
    use crystal_audio::pcm;

    use super::{REVISIONS, music_source};

    #[test]
    fn shipped_recordings_use_the_verified_scores() -> Result<()> {
        for revision in &REVISIONS {
            let expected = revision.current;
            for old in revision.shipped {
                let original = old.source("pack-provided program".into());
                let source = music_source(
                    revision.tune.id,
                    Some(MinnesotaTune::HEADWATERS.id),
                    &original,
                )?;
                let song = pcm::decode_program_source(source)?;
                assert_eq!(song.loop_range, expected.loop_start.zip(expected.loop_end()));
                assert_eq!(song.samples.len(), expected.frames * 2);
            }
        }
        Ok(())
    }

    #[test]
    fn custom_music_and_other_titles_retain_their_own_programs() -> Result<()> {
        let title = MinnesotaTune::HEADWATERS.id;
        let other = "MUSIC_MN_NORTH_STAR";
        for revision in &REVISIONS {
            let id = revision.tune.id;
            let mut custom_hash = revision.shipped[0];
            custom_hash.hash = "12345678";
            let mut custom_loop = revision.shipped[0];
            custom_loop.loop_start = Some(0);
            for recording in [custom_hash, custom_loop, revision.current] {
                let source = recording.source("custom".into());
                assert_eq!(music_source(id, Some(title), &source)?, source);
            }
            for old in revision.shipped {
                let source = old.source("original".into());
                assert_eq!(music_source(other, Some(other), &source)?, source);
                if id == title {
                    assert_eq!(music_source(id, Some(other), &source)?, source);
                    assert_eq!(music_source(id, None, &source)?, source);
                }
            }
        }
        Ok(())
    }
}
