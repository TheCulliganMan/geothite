//! An original Northstar event cue: sparse chip pulses gather into higher,
//! closer-spaced answers. No sound files or pack rebuild are required.
pub(crate) const ID: &str = "MUSIC_MN_NORTH_LIGHT";
pub(crate) const SAMPLE_RATE: u32 = 24_000;
const PULSE: [(u8, u8); 14] = [
    (62, 14),
    (69, 14),
    (65, 12),
    (72, 12),
    (69, 11),
    (74, 11),
    (72, 10),
    (77, 10),
    (74, 8),
    (81, 8),
    (77, 7),
    (84, 7),
    (81, 6),
    (86, 6),
];

pub(crate) fn pcm() -> Vec<u8> {
    const PER_FRAME: usize = SAMPLE_RATE as usize / 60;
    let mut bytes = Vec::with_capacity(136 * PER_FRAME * 4);
    let mut timeline = 0_usize;
    for (pitch, frames) in PULSE {
        let freq = |n: u8| 440.0_f32 * 2.0_f32.powf((f32::from(n) - 69.0) / 12.0);
        let lead_step = freq(pitch) / SAMPLE_RATE as f32;
        let bass_step = freq(38 + (timeline / 49) as u8 * 2) / SAMPLE_RATE as f32;
        let response_step = freq(pitch - 7) / SAMPLE_RATE as f32;
        let len = usize::from(frames) * PER_FRAME;
        for i in 0..len {
            let time = i as f32;
            let ring = (time / 150.0).min(1.0) * ((len - i) as f32 / 540.0).min(1.0);
            let pulse = |step: f32, duty: f32| {
                if (time * step).fract() < duty {
                    1.0
                } else {
                    -1.0
                }
            };
            let bass =
                1.0 - 4.0 * (((timeline * PER_FRAME + i) as f32 * bass_step).fract() - 0.5).abs();
            let answer = if i >= PER_FRAME * 2 {
                pulse(response_step, 0.5) * 0.37
            } else {
                0.0
            };
            let lead = pulse(lead_step, 0.25);
            let mix = |left: f32, right: f32| {
                ((left * lead + right * answer + 0.28 * bass) * ring * 3150.0) as i16
            };
            bytes.extend(mix(0.95, 0.65).to_le_bytes());
            bytes.extend(mix(0.67, 1.0).to_le_bytes());
        }
        timeline += usize::from(frames);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_cue_fits_build_up_and_does_not_clip() {
        let bytes = pcm();
        assert_eq!(bytes.len(), 136 * SAMPLE_RATE as usize / 60 * 4);
        let samples: Vec<_> = bytes
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]))
            .collect();
        assert_eq!(samples[0], 0);
        assert!(samples.last().unwrap().abs() < 12);
        assert!(samples.iter().any(|s| s.abs() > 2500));
        assert!(samples.iter().all(|s| s.abs() < 5000));
        assert!(PULSE.last().unwrap().0 > PULSE.first().unwrap().0);
    }
}
