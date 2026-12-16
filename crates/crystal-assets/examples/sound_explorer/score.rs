//! Paint the four written parts in eight-bar pages. The pack is authoritative.
//! A reorchestrated or unknown version still plays, without a misleading chart.
use std::fmt::Write;

use anyhow::{Context, Result, ensure};
use crystal_assets::music_revisions::games;
use crystal_assets::{MinnesotaTune, ModpackAudioAsset};
use crystal_audio::synth::{self, SynthContext};
use serde_json::{Value, json};

use crate::{catalog, music};

pub(super) fn matching(asset: &ModpackAudioAsset) -> Result<Option<MinnesotaTune>> {
    let Some(tune) = music::tracks()
        .map(|t| t.cue)
        .chain(games::ALL.iter().map(|game| game.tune))
        .chain(catalog::other_themes())
        .find(|t| t.id == asset.id)
    else {
        return Ok(None);
    };
    let midi = asset.midi_program.as_ref().context("missing score")?;
    Ok((synth::encode_midi(&tune.program()?)? == midi.midi_base64).then_some(tune))
}

// Render one song at a time to bound memory while keeping each channel independent.
pub(super) fn isolated_parts(asset: &ModpackAudioAsset) -> Result<Vec<Vec<u8>>> {
    std::thread::scope(|scope| {
        let jobs = (1..=4)
            .map(|channel| scope.spawn(move || solo(asset, channel)))
            .collect::<Vec<_>>();
        jobs.into_iter()
            .map(|job| {
                job.join()
                    .map_err(|_| anyhow::anyhow!("part renderer stopped for {}", asset.id))?
            })
            .collect()
    })
}

fn solo_program(mut program: synth::Program, channel: u8) -> Result<synth::Program> {
    // Master volume lives on pulse one. The synthesizer would otherwise
    // default the other parts to 7/7 when we play them on their own.
    let master = program
        .music_data
        .channels
        .values()
        .find(|part| part.number == Some(1))
        .and_then(|part| part.commands.iter().find(|c| c.command == "volume"))
        .context("missing Minnesota score volume")?
        .clone();
    program
        .music_data
        .channels
        .retain(|_, part| part.number == Some(channel));
    program.music_data.channel_count = 1;
    if channel != 1 {
        let part = program
            .music_data
            .channels
            .values_mut()
            .next()
            .context("missing part")?;
        part.commands.insert(0, master);
    }
    Ok(program)
}

fn solo(asset: &ModpackAudioAsset, channel: u8) -> Result<Vec<u8>> {
    let midi = asset.midi_program.as_ref().context("missing score")?;
    let program = solo_program(synth::decode_midi(&midi.midi_base64)?, channel)?;
    let recording = synth::render(&program, SynthContext::cartridge()?)?;
    let start = recording.loop_samples.get(&channel).map(|n| n.div_ceil(2));
    let aligned = match (start, asset.loop_start_sample) {
        (Some(a), Some(b)) => a.abs_diff(b) <= 1,
        (None, None) => true,
        _ => false,
    };
    let mut samples = recording.downsample();
    let frames = asset.pcm_frame_count.context("missing frames")?;
    // Isolated channels can round the final half sample in opposite directions.
    ensure!(
        samples.len().abs_diff(2 * frames) <= 2 && aligned,
        "solo drift in {} part {channel}",
        asset.id
    );
    samples.resize(2 * frames, 0);
    super::compress(&samples)
}

fn staff_height(voice: usize, pitch: &str) -> Result<usize> {
    let (key, octave) = pitch.split_at(pitch.len() - 1);
    let offset = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ]
    .iter()
    .position(|&s| s == key)
    .context("missing pitch")?;
    Ok(voice * 68 + 64 - ((octave.parse::<usize>()? - 2) * 12 + offset))
}

pub(super) fn chart(tune: &MinnesotaTune) -> Result<Value> {
    let mut pages = Vec::new();
    let mut parts = [const { String::new() }; 4];
    let mut ticks = vec![0];
    let mut pickup = 0;
    let mut time = 0;
    let mut left = 0;
    // Four horizontal units per LCD frame keep scrubbing and solo playback
    // aligned with the notes even when a section changes tempo.
    let mut step = usize::from(tune.frames_per_tick) * 4;
    for row in tune.score.lines().map(str::trim) {
        if let Some(value) = row.strip_prefix("@speed ") {
            step = usize::from(value.parse::<u8>()?) * 4;
            continue;
        }
        if row == "@loop" {
            pickup = ticks.len() - 1;
        }
        if row.is_empty() || row.starts_with("//") || row.starts_with('@') {
            continue;
        }
        let mut staves = row.split('|').map(str::trim);
        for (voice, path) in parts.iter_mut().enumerate().take(3) {
            let mut x = time - left;
            for word in staves.next().context("missing staff")?.split_whitespace() {
                let token = word.strip_suffix(['!', '~', '=', '^', '.']).unwrap_or(word);
                let (note, len) = token.split_once(':').unwrap_or((token, "1"));
                let width = len.parse::<usize>()? * step;
                if let Some((from, to)) = note.split_once('>') {
                    // The pulse bends for up to two ticks and holds the target.
                    let bend = (width - 2).min(2 * step);
                    let y = staff_height(voice, from)?;
                    let target = staff_height(voice, to)?;
                    write!(path, "M{x} {y}L{} {target}h{}", x + bend, width - 2 - bend)?;
                } else if note != "-" {
                    let y = staff_height(voice, note)?;
                    write!(path, "M{x} {y}h{}", width - 2)?;
                }
                x += width;
            }
        }
        for drum in staves.next().context("missing rhythm")?.chars() {
            let y = match drum {
                'K' | 'p' | 'k' | 'd' | 'u' => 248,
                's' | 'S' | 'b' | 'n' | 'g' => 232,
                'R' | 'r' => 240,
                _ => 218,
            };
            if drum != '.' {
                write!(parts[3], "M{} {y}h{}", time - left, step * 7 / 10)?;
            }
            time += step;
        }
        ticks.push(time);
        if (ticks.len() - 1) % 8 == 0 {
            pages.push(std::mem::take(&mut parts));
            left = time;
        }
    }
    if time != left {
        pages.push(parts);
    }
    Ok(json!({"pages":pages,"ticks":ticks,"intro":pickup}))
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};
    use crystal_assets::music_revisions::games;
    use crystal_assets::MinnesotaTune;
    use crystal_audio::synth;

    use super::{chart, solo_program};
    use crate::{catalog, music};

    #[test]
    fn pickup_slide_reaches_the_target_and_holds_it() -> Result<()> {
        let tune = MinnesotaTune {
            score: "B4>C#5:5~ -:5 | -:10 | -:10 | ..........\n@loop\nD5:10 | -:10 | -:10 | ..........",
            ..MinnesotaTune::HEADWATERS
        };
        let view = chart(&tune)?;
        assert_eq!(view["pages"][0][0], "M0 29L48 27h70M240 26h238");
        assert_eq!(view["intro"], 1);
        Ok(())
    }

    // Remove the local DC offset of asymmetric pulse and wave shapes. A
    // nonempty noise staff can still synthesize complete silence.
    fn level(samples: &[i16]) -> f64 {
        let mut energy = 0.0;
        for window in samples.chunks(2 * 1102) {
            let mean = window.iter().map(|&s| f64::from(s)).sum::<f64>() / window.len() as f64;
            energy += window
                .iter()
                .map(|&s| (f64::from(s) - mean).powi(2))
                .sum::<f64>();
        }
        (energy / samples.len() as f64).sqrt()
    }

    fn part_levels(tune: &MinnesotaTune) -> Result<[f64; 4]> {
        let mut levels = [0.0; 4];
        for (channel, rms) in (1..=4).zip(&mut levels) {
            let program = solo_program(tune.program()?, channel)?;
            let part = synth::render(&program, synth::SynthContext::cartridge()?)?;
            *rms = level(&part.downsample());
        }
        Ok(levels)
    }

    #[test]
    #[ignore = "renders every non-battle score four times"]
    fn regional_arrangements_keep_all_four_parts_in_the_mix() -> Result<()> {
        let other_tracks = music::tracks()
            .filter(|t| t.section != "MN · Battles")
            .map(|t| t.cue);
        for tune in other_tracks.chain(catalog::other_themes()) {
            let levels = part_levels(&tune)?;
            let [lead, answer, bass, drums] = levels;
            let pulses = lead.hypot(answer);
            // Leave room for sparse brushes in town, and a much louder
            // backbeat on the train. Either pulse can carry the melody.
            assert!(
                (0.30..=3.0).contains(&(answer / lead)),
                "{} {levels:?}",
                tune.id
            );
            assert!(
                (0.45..=1.75).contains(&(bass / pulses)),
                "{} {levels:?}",
                tune.id
            );
            assert!(
                (0.05..=0.85).contains(&(drums / pulses)),
                "{} {levels:?}",
                tune.id
            );
        }
        Ok(())
    }

    #[test]
    fn battles_keep_the_rhythm_section_audible_under_both_pulses() -> Result<()> {
        for track in music::tracks().filter(|t| t.section == "MN · Battles") {
            let levels = part_levels(&track.cue)?;
            // Broad limits allow for dynamics and percussion's shorter decay.
            let [lead, answer, bass, drums] = levels;
            let pulses = lead.hypot(answer);
            assert!(
                (0.65..=1.65).contains(&(bass / pulses)),
                "{} {levels:?}",
                track.title
            );
            assert!(
                (0.10..=0.60).contains(&(drums / pulses)),
                "{} {levels:?}",
                track.title
            );
        }
        Ok(())
    }

    #[test]
    fn every_score_page_follows_the_four_channel_clock() -> Result<()> {
        for tune in music::tracks()
            .map(|track| track.cue)
            .chain(games::ALL.iter().map(|game| game.tune))
            .chain(catalog::other_themes())
        {
            let program = tune.program()?;
            let timing = synth::source_channel_timing(&program)?;
            let view = chart(&tune)?;
            let ticks = view["ticks"].as_array().context("bar lines")?;
            let pages = view["pages"].as_array().context("score pages")?;
            let end = ticks
                .last()
                .and_then(|value| value.as_u64())
                .context("end")?;
            let frames = end as usize / 4;
            assert_eq!(pages.len(), (ticks.len() - 1).div_ceil(8), "{}", tune.id);
            if let Some((_, duration)) = crystal_assets::northstar_score::FINITE
                .iter()
                .find(|(cue, _)| cue.id == tune.id)
            {
                assert!(timing.looping_channels.is_empty());
                assert_eq!(frames, *duration);
            } else {
                assert_eq!(timing.looping_channels, [1, 2, 3, 4]);
            }
            assert!(
                timing.channel_frames.values().all(|&n| n == frames),
                "{}",
                tune.id
            );
        }
        Ok(())
    }
}
