//! Native playback reads the verified sample buffer directly. A mono option
//! changes the value read at each channel, never the frame or loop indices.

use std::sync::Arc;

use super::{BevyAudioCommand, Sound, mono_sample, pcm_samples_for_audio_command};

pub(super) struct Samples {
    pcm: Arc<[i16]>,
    dual_mono: bool,
}

impl Samples {
    pub(super) fn direct(pcm: Arc<[i16]>) -> Self {
        Self { pcm, dual_mono: false }
    }

    pub(super) fn for_command(
        pcm: Arc<[i16]>,
        sound: Sound,
        command: &BevyAudioCommand,
    ) -> Self {
        // The pack decoder validates interleaved stereo. Stereo effects
        // still use the existing per-command channel mask.
        match sound {
            Sound::Mono => Self { pcm, dual_mono: true },
            Sound::Stereo => Self::direct(pcm_samples_for_audio_command(&pcm, sound, command)),
        }
    }

    pub(super) fn len(&self) -> usize {
        self.pcm.len()
    }

    pub(super) fn get(&self, position: usize) -> Option<i16> {
        if !self.dual_mono {
            return self.pcm.get(position).copied();
        }
        let left = position & !1;
        Some(mono_sample(*self.pcm.get(left)?, *self.pcm.get(left + 1)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bevy_shell::pcm_samples_for_sound_option;

    #[test]
    fn dual_mono_matches_the_buffered_mix_even_across_a_loop() {
        let pcm: Arc<[i16]> = Arc::from([i16::MIN, i16::MAX, -12, 5, 20, 11, i16::MIN, i16::MIN]);
        let expected = pcm_samples_for_sound_option(&pcm, Sound::Mono);
        let mixed = Samples { pcm: Arc::clone(&pcm), dual_mono: true };
        let direct = Samples::direct(Arc::clone(&pcm));
        assert_eq!(mixed.len(), pcm.len());
        for position in (0..pcm.len()).chain(2..6) {
            assert_eq!(mixed.get(position), Some(expected[position]));
            assert_eq!(direct.get(position), Some(pcm[position]));
        }
        assert_eq!(mixed.get(pcm.len()), None);
    }
}
