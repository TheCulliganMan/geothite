//! Undertow. The opening uses the same four staves and cartridge mixer as
//! the Minnesota trainer and wild cues, with a finite ending for the title.
use anyhow::{Result, ensure};
use crystal_assets::MinnesotaTune;
use crystal_audio::synth::{self, OutputEnvelope, SynthContext};

const FILM: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_UNDERTOW",
    score: include_str!("keepsakes_score/undertow.score"),
    frames_per_tick: 5,
    lead_duty: 2,
    answer_duty: 1,
    wave: 3,
};

pub(super) fn render() -> Result<Vec<i16>> {
    let mut program = FILM.one_shot()?;
    program.output_envelope = Some(OutputEnvelope {
        attack_ms: 2,
        release_ms: 250,
        gain_percent: 86,
    });
    let mut rendered = synth::render(&program, SynthContext::cartridge()?)?;
    let ticks = super::keepsakes_movie::FRAMES + super::northstar_opening::REVEAL_FRAMES;
    // Let the mixer finish its release before the two silent subdivisions.
    // This keeps the filter tail out of the gap before Headwaters.
    let scored_ticks = ticks - 2 * u32::from(FILM.frames_per_tick);
    ensure!(
        rendered.channel_frames.len() == 4
            && rendered
                .channel_frames
                .values()
                .all(|&n| n == scored_ticks as usize)
            && rendered.loop_samples.is_empty(),
        "Minnesota film parts must land together on the title"
    );
    // Round once at the handoff so the gap cannot shift the first title note.
    let frames = (f64::from(ticks) * super::GB_FRAME_DURATION_SECONDS * rendered.sample_rate as f64)
        .round() as usize;
    rendered.samples.resize(frames * 2, 0);
    Ok(rendered.samples)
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
    fn four_parts_land_on_the_title_and_leave_room_for_the_chime() {
        let program = FILM.one_shot().expect("valid Undertow score");
        let timing = synth::source_channel_timing(&program).expect("valid channel timing");
        assert!(timing.looping_channels.is_empty());
        assert_eq!(timing.channel_frames.len(), 4);
        assert!(timing.channel_frames.values().all(|&n| n == 2230));
        let samples = render().expect("render Undertow");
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
