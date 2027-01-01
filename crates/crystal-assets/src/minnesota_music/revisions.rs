//! Play new and revised scores without changing the pack or its save identity.

#[path = "games.rs"]
pub mod games;

#[path = "headwaters.rs"]
mod headwaters;
pub use headwaters::smooth_headwaters;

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

/// A battle score available even when the installed regional pack predates it.
pub struct BattleTheme {
    tune: MinnesotaTune,
    recording: Recording,
    midi: OnceLock<Result<String>>,
}

impl BattleTheme {
    const fn new(tune: MinnesotaTune, recording: Recording) -> Self {
        Self {
            tune,
            recording,
            midi: OnceLock::new(),
        }
    }

    /// Compile the score on first use and apply its playback markers.
    ///
    /// # Errors
    /// Returns an error if the score cannot be compiled or encoded.
    pub fn source(&self) -> Result<AudioProgramSource> {
        let midi = encoded_score(&self.tune, &self.midi)?;
        Ok(playback_source(
            self.tune.id,
            self.recording.source(midi.to_owned()),
        ))
    }
}

static WILD_THEMES: [BattleTheme; 4] = [
    BattleTheme::new(
        MinnesotaTune::CAVE_BATTLE,
        Recording::new("b62e9e8d", 59_068, 1_712_980),
    ),
    BattleTheme::new(
        MinnesotaTune::FISHING_BATTLE,
        Recording::new("fc777e51", 70_882, 1_772_048),
    ),
    BattleTheme::new(
        MinnesotaTune::CANOE_BATTLE,
        Recording::new("6d8aa359", 70_882, 1_772_048),
    ),
    BattleTheme::new(
        MinnesotaTune::TREE_BATTLE,
        Recording::new("3693f1b5", 59_068, 1_712_980),
    ),
];

/// Look up a wild theme when the pack supplies no recording of its own.
pub fn wild_theme(id: &str) -> Option<&'static BattleTheme> {
    WILD_THEMES.iter().find(|theme| theme.tune.id == id)
}

static CABIN_THEMES: [BattleTheme; 2] = [
    BattleTheme::new(
        MinnesotaTune::RYAN_BATTLE,
        Recording::new("4aba8671", 118_137, 2_835_277),
    ),
    BattleTheme::new(
        MinnesotaTune::ADENA_BATTLE,
        Recording::new("2ec1787d", 118_137, 2_835_277),
    ),
];

/// Look up a built-in battle theme for playback when the pack lacks that program.
pub fn battle_theme(id: &str) -> Option<&'static BattleTheme> {
    CABIN_THEMES.iter().find(|theme| theme.tune.id == id).or_else(|| wild_theme(id))
}

const HEADWATERS: Recording = Recording::new("f9daa064", 141_764, 1_417_639);

// Only compile a score when requested. The browser can poll the same request
// for several frames while its worker renders and verifies the new PCM.
static REVISIONS: [Revision; 21] = [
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
        current: HEADWATERS,
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::FRIEND,
        shipped: &[Recording::new("2ca0a9b5", 47_255, 803_329)],
        current: Recording::new("2849569d", 82_696, 1_571_216),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::FRIEND_BATTLE,
        // First Light and the later steady-tempo ending share one replacement.
        shipped: &[
            Recording::new("f9bc5e81", 59_068, 862_397),
            Recording::new("6023e1b9", 59_068, 886_024),
        ],
        current: Recording::new("ab6f3a79", 70_882, 2_339_104),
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
        tune: MinnesotaTune::NORTH_STAR,
        shipped: &[Recording::new("be61e261", 94_509, 1_606_657)],
        current: Recording::new("51d1c69d", 94_509, 1_984_694),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::FOUR_FRONTS,
        shipped: &[Recording::new("64cdc271", 88_602, 1_642_098)],
        current: Recording::new("e17b3a39", 88_602, 2_037_856),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::DARE_YOU_TWICE,
        shipped: &[Recording::new("30b88721", 94_509, 1_606_657)],
        current: Recording::new("1ebbf2ad", 94_509, 1_984_694),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::BLACK_ICE,
        shipped: &[Recording::new("b9bf6fa5", 53_161, 1_329_036)],
        current: Recording::new("0a07f959", 53_161, 1_754_328),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::SPARK_PLUG,
        shipped: &[
            Recording::new("bf81eb65", 118_137, 1_535_775),
            Recording::new("17f94c79", 118_137, 2_008_321),
        ],
        current: Recording::new("b36dba31", 118_137, 1_772_048),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::TALL_GRASS,
        shipped: &[
            Recording::new("e5554ac1", 59_068, 1_240_434),
            Recording::new("dbd01101", 59_068, 1_712_980),
        ],
        current: Recording::new("5ef11295", 59_068, 1_476_707),
        midi: OnceLock::new(),
    },
    Revision {
        tune: MinnesotaTune::OWL_HOUR,
        shipped: &[
            Recording::new("18e18499", 59_068, 1_240_434),
            Recording::new("610920c9", 59_068, 1_712_980),
        ],
        current: Recording::new("5db12659", 59_068, 1_476_707),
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
        shipped: &[
            Recording::new("6ee3ddf9", 70_882, 1_151_832),
            Recording::new("cd633625", 118_137, 2_480_868),
        ],
        current: Recording::new("54e69b31", 118_137, 2_480_868),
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

#[path = "playback_loop.rs"]
mod loops;
pub use loops::playback_loop;

fn playback_source(id: &str, mut source: AudioProgramSource) -> AudioProgramSource {
    if let AudioProgramSource::Midi {
        format,
        byte_len,
        payload_hash,
        loop_start_sample,
        loop_end_sample,
        ..
    } = &mut source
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
    source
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
    let playback = match REVISIONS
        .iter()
        .find(|r| r.tune.id == id && r.shipped.iter().any(|old| old.matches(source)))
    {
        Some(revision) => revision
            .current
            .source(encoded_score(&revision.tune, &revision.midi)?.to_owned()),
        None => source.clone(),
    };
    Ok(playback_source(id, playback))
}

/// Return additional and revised music for Sound Explorer.
/// Keep the original assets intact so their metadata still identifies the source edition.
///
/// # Errors
/// Returns an error if a selected score cannot be compiled or encoded.
#[cfg(feature = "pack-authoring")]
pub fn listening_recordings(
    assets: &[crate::ModpackAudioAsset],
) -> Result<Vec<crate::ModpackAudioAsset>> {
    let mut result = games::additional_recordings(assets)?;
    let wild = crate::minnesota_cues::has_wild_music(assets);
    let cabin = crate::minnesota_cues::has_cabin_music(assets);
    for theme in WILD_THEMES
        .iter()
        .filter(|_| wild)
        .chain(CABIN_THEMES.iter().filter(|_| cabin))
    {
        let id = theme.tune.id;
        if assets.iter().any(|asset| asset.id == id) {
            continue;
        }
        let recording = theme.recording;
        result.push(crate::minnesota_audio::midi_asset(
            id,
            &theme.tune.program()?,
            recording.hash.to_owned(),
            recording.frames,
            recording.loop_start,
        )?);
    }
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

    use super::{REVISIONS, music_source, smooth_headwaters};

    const EXTENDED_BATTLES: [&str; 4] = [
        MinnesotaTune::NORTH_STAR.id,
        MinnesotaTune::FOUR_FRONTS.id,
        MinnesotaTune::DARE_YOU_TWICE.id,
        MinnesotaTune::BLACK_ICE.id,
    ];

    const REARRANGED_BATTLES: [&str; 3] = [
        MinnesotaTune::SPARK_PLUG.id,
        MinnesotaTune::TALL_GRASS.id,
        MinnesotaTune::OWL_HOUR.id,
    ];

    #[test]
    fn built_in_battles_skip_the_intro_and_rejoin_the_first_riff() -> Result<()> {
        for theme in super::WILD_THEMES.iter().chain(&super::CABIN_THEMES) {
            let id = theme.tune.id;
            let source = super::battle_theme(id).expect("built-in battle").source()?;
            let song = pcm::decode_program_source(source)?;
            let recording = theme.recording;
            let intro = recording.loop_start.expect("battle themes have a pickup");
            let (start, end) = song.loop_range.expect("battles loop");
            assert_eq!(song.samples.len(), 2 * recording.frames, "{id}");
            assert_eq!(end - start, recording.frames - intro, "{id}");
            assert!(recording.frames - end <= 256, "{id}");
            for side in 0..2 {
                let last = song.samples[2 * (end - 1) + side];
                let first = song.samples[2 * start + side];
                assert!(last.abs_diff(first) <= 64, "loop step in {id} channel {side}");
            }
        }
        Ok(())
    }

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
                let mut song = pcm::decode_program_source(source)?;
                if let Some(start) = expected.loop_start {
                    let (begin, end) = song.loop_range.expect("missing music loop");
                    assert_eq!(end - begin, expected.frames - start);
                    assert!(expected.frames - end <= 256);
                    let id = revision.tune.id;
                    if id == MinnesotaTune::HEADWATERS.id {
                        let original = song.clone();
                        assert!(smooth_headwaters(id, &mut song));
                        assert_eq!(song.loop_range, original.loop_range);
                        assert_eq!(song.samples.len(), original.samples.len());
                        // The last 10 ms must continue into the refrain exactly
                        // as they do on the first pass, on both channels.
                        assert_eq!(
                            &song.samples[2 * (end - 220)..2 * end],
                            &song.samples[2 * (begin - 220)..2 * begin]
                        );
                        assert!(song.samples[2 * (end - 220)..].iter().any(|&s| s != 0));
                        assert_eq!(
                            &song.samples[2 * (begin + 2_216)..2 * (end - 2_216)],
                            &original.samples[2 * (begin + 2_216)..2 * (end - 2_216)]
                        );
                        assert!(!smooth_headwaters(id, &mut song));
                    }
                    let rearranged = REARRANGED_BATTLES.contains(&id);
                    let battle = rearranged || EXTENDED_BATTLES.contains(&id);
                    if battle {
                        assert_eq!(old.loop_start, Some(start), "intro length changed in {id}");
                    }
                    if battle
                        || id == MinnesotaTune::FRIEND.id
                        || id == MinnesotaTune::FRIEND_BATTLE.id
                    {
                        if rearranged {
                            // Eight bars longer than the original and eight shorter
                            // than the version with a second ending.
                            assert_eq!(expected.frames.abs_diff(old.frames), 236_273, "{id}");
                        } else {
                            assert!(expected.frames >= old.frames + 16 * 22_050, "short loop in {id}");
                        }
                        // The splice sits just ahead of the attack. Check both channels
                        // at the exclusive playback end, including the pickup adjustment.
                        for side in 0..2 {
                            let last = song.samples[2 * (end - 1) + side];
                            let first = song.samples[2 * begin + side];
                            let step = last.abs_diff(first);
                            assert!(step <= 64, "loop step {step} in {id} channel {side}");
                        }
                    }
                } else {
                    assert!(song.loop_range.is_none());
                }
                assert_eq!(song.samples.len(), expected.frames * 2);
            }
        }
        Ok(())
    }

    #[test]
    fn custom_music_and_other_titles_retain_their_own_programs() -> Result<()> {
        let title = MinnesotaTune::HEADWATERS.id;
        let other = "MUSIC_MN_NO_GROUND_GIVEN";
        for revision in &REVISIONS {
            let id = revision.tune.id;
            let mut custom_hash = revision.shipped[0];
            custom_hash.hash = "12345678";
            let mut custom_loop = revision.shipped[0];
            custom_loop.loop_start = Some(0);
            // Current programs can acquire corrected playback markers once.
            let current = revision.current.source("custom".into());
            let adjusted = music_source(id, Some(title), &current)?;
            assert_eq!(music_source(id, Some(title), &adjusted)?, adjusted);
            for recording in [custom_hash, custom_loop] {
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
