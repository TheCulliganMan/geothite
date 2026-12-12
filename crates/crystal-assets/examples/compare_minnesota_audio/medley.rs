//! A listening arrangement only. The game continues to play the cues separately.
use anyhow::{Context, Result, ensure};
use crystal_assets::CompiledGamePack;
use crystal_audio::pcm::DecodedPcmAudio;

use super::RATE;

pub(super) struct Scene {
    pub map: &'static str,
    // Bar zero is the one-bar pickup. Bar one starts the repeating section.
    first_bar: usize,
    bars: usize,
    // Fractions of a bar from the beginning of this excerpt.
    calls: &'static [(f64, &'static str)],
}

pub(super) const SCENES: [Scene; 7] = [
    Scene {
        map: "MnWinona",
        first_bar: 0,
        bars: 5,
        calls: &[(0.12, "POUCHID"), (1.82, "BIRCHIT"), (3.67, "KINDLIT")],
    },
    Scene {
        map: "MnR01C00R00",
        first_bar: 1,
        bars: 4,
        calls: &[(1.75, "SILOHAWK")],
    },
    Scene {
        map: "MnRochester",
        first_bar: 9,
        bars: 4,
        calls: &[(0.75, "VELVAWN"), (2.5, "SHEDSTAG")],
    },
    Scene {
        map: "MnStPaul",
        first_bar: 1,
        bars: 4,
        calls: &[(1.5, "PAILBARON")],
    },
    Scene {
        map: "MnIronHaulage",
        first_bar: 0,
        bars: 5,
        calls: &[(2.5, "MESABLAST")],
    },
    Scene {
        map: "MnGrandMarais",
        first_bar: 17,
        bars: 4,
        calls: &[(0.6, "LATCHUSK"), (2.4, "PADDARRAY")],
    },
    Scene {
        map: "MnLeagueChampion",
        first_bar: 33,
        bars: 8,
        calls: &[(1.25, "BOREALYNX"), (5.75, "VERDIGRIM")],
    },
];

impl Scene {
    pub fn append(
        &self,
        mix: &mut Vec<i16>,
        music: &DecodedPcmAudio,
        pack: &CompiledGamePack,
    ) -> Result<()> {
        let (pickup, end) = music.loop_range.context("missing loop")?;
        ensure!(pickup > 0, "missing intro for {}", self.map);
        // Recover fractional bar length from the complete performance. Rounding
        // the pickup alone would move the cut by several samples near the end.
        let bar = end as f64 / (end as f64 / pickup as f64).round();
        let frame = |n: usize| (n as f64 * bar).round() as usize;
        let backing = music
            .samples
            .get(2 * frame(self.first_bar)..2 * frame(self.first_bar + self.bars))
            .context("music excerpt outside recording")?;
        let frames = backing.len() / 2;
        let mut track = backing
            .iter()
            .map(|&s| f32::from(s) * 0.73)
            .collect::<Vec<_>>();
        let mut previous_end = 0;
        for &(beat, species) in self.calls {
            let voice = super::cry(pack, species)?;
            let start = (bar * beat).round() as usize;
            let stop = start + voice.samples.len() / 2;
            let attack = RATE / 16;
            let release = RATE / 5;
            ensure!(
                start >= previous_end + attack && stop + release <= frames,
                "insufficient room for {species} in {}",
                self.map
            );
            // Let the band recede just before the call. Attenuate both channels
            // together and leave room for the loudest possible decoded sample.
            for i in start - attack..stop + release {
                let depth = if i < start {
                    1.0 - (start - i) as f32 / attack as f32
                } else {
                    1.0 - i.saturating_sub(stop) as f32 / release as f32
                };
                for channel in 0..2 {
                    let sample = &mut track[2 * i + channel];
                    *sample *= 1.0 - 0.64 * depth;
                    if (start..stop).contains(&i) {
                        *sample += f32::from(voice.samples[2 * (i - start) + channel]) * 0.73;
                    }
                }
            }
            previous_end = stop + release;
        }
        // Short breaths keep the changing meters separate.
        super::gap(mix, 140);
        for (i, pair) in track.as_chunks::<2>().0.iter().enumerate() {
            let fade = (i as f32 / (RATE / 60) as f32)
                .min((frames - 1 - i) as f32 / (RATE / 7) as f32)
                .min(1.0);
            mix.extend(pair.map(|s| (s * fade).round() as i16));
        }
        Ok(())
    }
}
