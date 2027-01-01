//! Ice-Out and the sample-timed transition into Headwaters.
use anyhow::{Context, Result, ensure};
use crystal_assets::MinnesotaTune;
use crystal_audio::pcm::{DecodedPcmAudio, decode_pcm};
use crystal_audio::synth::{self, SynthContext};

const FILM: MinnesotaTune = MinnesotaTune::ICE_OUT;
const REVEAL_END: u32 = super::keepsakes_movie::FRAMES + super::northstar_opening::REVEAL_FRAMES;
const CHORD_END: u32 = REVEAL_END - 2 * FILM.frames_per_tick as u32;

fn sample_at(tick: u32, rate: u32) -> usize {
    (f64::from(tick) * super::GB_FRAME_DURATION_SECONDS * f64::from(rate)).round() as usize
}

pub(super) fn render() -> Result<Vec<i16>> {
    let program = FILM.program()?;
    let mut rendered = synth::render(&program, SynthContext::cartridge()?)?;
    ensure!(
        rendered.channel_frames.len() == 4
            && rendered
                .channel_frames
                .values()
                .all(|&n| n == CHORD_END as usize)
            && rendered.loop_samples.is_empty(),
        "Minnesota film parts must land together on the title"
    );
    // Other title recordings retain the original one-shot and its quiet ending.
    let frames = sample_at(REVEAL_END, rendered.sample_rate as u32);
    rendered.samples.resize(frames * 2, 0);
    Ok(rendered.samples)
}

/// Use one device clock for the entire film, the title call and its refrain.
/// Only the refrain repeats. The entrance sound stays on the effects channel.
pub(super) fn join(film: &DecodedPcmAudio, title: &DecodedPcmAudio) -> Result<DecodedPcmAudio> {
    let (start, end) = title.loop_range.context("Headwaters needs a refrain")?;
    let rate = title.format.sample_rate_hz;
    let handoff = sample_at(REVEAL_END, rate);
    let release = sample_at(CHORD_END, rate);
    ensure!(
        rate == 22_050 && film.format.sample_rate_hz == 2 * rate
            && film.format.channels == 2 && film.samples.len().div_ceil(4) == handoff,
        "unexpected opening score timing"
    );

    // Match the cartridge mixer's downsample: take every other stereo frame.
    // The final chord has already sounded for ten subdivisions. Let a quiet
    // reflection of it decay across the last two instead of cutting to silence.
    let mut bytes = Vec::with_capacity(4 * handoff + title.bytes.len());
    let frames = film.samples.as_chunks::<2>().0;
    let delay = handoff - release;
    let overlap = (rate / 50) as usize;
    for i in 0..handoff {
        let mut frame = frames[i * 2];
        if i >= release - overlap {
            let mix = (i + overlap - release).min(overlap) as f32 / overlap as f32;
            let decay = (handoff - i) as f32 / delay as f32;
            let echo = frames[(i - delay) * 2];
            for (sample, note) in frame.iter_mut().zip(echo) {
                let tail = f32::from(note) * 0.55 * decay * decay;
                *sample = (f32::from(*sample) * (1.0 - mix) + tail * mix).round() as i16;
            }
        }
        for sample in frame {
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
    }
    bytes.extend_from_slice(&title.bytes);
    decode_pcm(bytes, title.format.clone(), Some(handoff + start), Some(handoff + end))
}

/// Leave the first Headwaters phrase clear under the entrance sound.
/// The pack chime is 22,050 Hz stereo and starts and ends away from zero.
/// Give it a 3 ms attack and 25 ms release. At 18% gain its peak fits
/// above the loudest note in the pickup even if the sinks start apart.
pub(super) fn mix_title_chime(samples: &mut [i16]) {
    let (frames, _) = samples.as_chunks_mut::<2>();
    let last = frames.len().saturating_sub(1);
    for (i, frame) in frames.iter_mut().enumerate() {
        let envelope = (i as f32 / 66.0).min((last - i) as f32 / 551.0).min(1.0);
        for s in frame {
            *s = (f32::from(*s) * 0.18 * envelope).round() as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FILM, render};
    use crystal_audio::synth;

    #[test]
    fn chime_edges_are_silent_and_stereo_balance_is_preserved() {
        let mut samples = [20_000, -10_000].repeat(1_000);
        super::mix_title_chime(&mut samples);
        assert_eq!(samples[..2], [0, 0]);
        assert_eq!(samples[200..202], [3_600, -1_800]);
        assert_eq!(samples[1998..], [0, 0]);
    }

    #[test]
    fn unjoined_film_keeps_its_original_length_and_quiet_ending() {
        let program = FILM.program().expect("valid Ice-Out score");
        let timing = synth::source_channel_timing(&program).expect("valid channel timing");
        assert!(timing.looping_channels.is_empty());
        assert_eq!(timing.channel_frames.len(), 4);
        assert!(timing.channel_frames.values().all(|&n| n == 2230));
        let samples = render().expect("render Ice-Out");
        assert_eq!(samples.len(), 1_653_911 * 2);
        let (music, gap) = samples.split_at(1_646_528 * 2);
        assert!(
            music[music.len() - 4410..]
                .iter()
                .any(|s| s.unsigned_abs() > 500)
        );
        assert!(gap.iter().all(|&s| s == 0));
        assert!(samples.iter().all(|s| s.unsigned_abs() < 32_767));
        assert!(samples.iter().any(|s| s.unsigned_abs() > 16_000));
    }
}
