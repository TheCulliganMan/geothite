//! One looping voice per audible layer, on the game's existing audio device.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod native;

use anyhow::Result;
use bevy::prelude::{
    App, NonSend, NonSendMut, PostUpdate, Query, Real, Res, Time, Transform, Vec2, With,
};
use bevy::tasks::Task;
use bevy::tasks::futures_lite::future;
use crystal_render_api::{
    VisualOutdoorWeather, VisualWorldClock, VisualWorldFrame, VisualWorldLighting,
};
use crystal_voxel_view::{SurroundingsCache, VoxelViewSettings, VoxelViewStatus, VoxelWorldCamera};

use super::Mix;
use crate::bevy_shell::{BevyRuntimeShell, Sound};
#[cfg(target_arch = "wasm32")]
use browser::{Backend, Buffer, Output, Voice};
#[cfg(not(target_arch = "wasm32"))]
use native::{Backend, Buffer, Output, Voice};

pub(super) fn install(app: &mut App) {
    // The field, camera and master volume have all been published in Update.
    app.insert_non_send(None::<Mixer>)
        .add_systems(PostUpdate, follow_field);
}

const TRACKS: usize = 7;

#[derive(Default)]
struct Mixer {
    surroundings: SurroundingsCache,
    mix: Mix,
    layers: [Layer; TRACKS],
}

fn follow_field(
    mut mixer: NonSendMut<Option<Mixer>>,
    backend: NonSend<Backend>,
    settings: Res<VoxelViewSettings>,
    status: Res<VoxelViewStatus>,
    frame: Res<VisualWorldFrame>,
    weather: Res<VisualOutdoorWeather>,
    clock: Res<VisualWorldClock>,
    lighting: Res<VisualWorldLighting>,
    cameras: Query<&Transform, With<VoxelWorldCamera>>,
    shell: Res<BevyRuntimeShell>,
    time: Res<Time<Real>>,
) {
    // Never let a fading voice or a late decode continue into classic mode.
    let Some(output) = settings.enabled.then(|| Output::new(&backend)).flatten() else {
        *mixer = None;
        return;
    };
    if !status.active || !frame.active {
        if let Some(mixer) = &mut *mixer {
            mixer.mix = Mix::default();
            for layer in &mut mixer.layers {
                layer.stop();
            }
        }
        return;
    }

    let mixer = mixer.get_or_insert_with(Mixer::default);
    if !status.scene_held {
        let right = if shell.shell.session().state().options.sound == Sound::Stereo {
            cameras.iter().next().map_or(Vec2::ZERO, |transform| {
                let right = transform.right();
                Vec2::new(right.x, right.z)
            })
        } else {
            Vec2::ZERO
        };
        mixer.mix = Mix::for_field(
            mixer.surroundings.sample(&frame),
            *weather,
            *clock,
            *lighting,
            right,
        );
    }
    let focus = if shell.transient_audio_playing {
        0.55
    } else {
        1.0
    };
    #[cfg(not(target_arch = "wasm32"))]
    let master = backend.output_volume();
    #[cfg(target_arch = "wasm32")]
    let master = 1.0; // Web Audio routes every voice through the shared master gain.
    let seconds = time.delta_secs().min(0.1);
    let mut mix = mixer.mix;
    // In Minnesota, creature calls come from the regional roster. Keep
    // the weather, foliage and shore layers under those voices.
    if frame.map_id.starts_with("Mn") {
        mix.birds = 0.0;
        mix.crickets = 0.0;
    }
    let tracks: [(&str, &'static [u8], f32, f32); TRACKS] = [
        (
            "wind",
            include_bytes!("../../../ambience/wind.ogg"),
            mix.wind,
            0.0,
        ),
        (
            "birds",
            include_bytes!("../../../ambience/birds_dawn.ogg"),
            mix.birds,
            0.0,
        ),
        (
            "crickets",
            include_bytes!("../../../ambience/crickets.ogg"),
            mix.crickets,
            0.0,
        ),
        (
            "rain",
            include_bytes!("../../../ambience/rain.ogg"),
            mix.rain,
            0.0,
        ),
        (
            "cave",
            include_bytes!("../../../ambience/cave.ogg"),
            mix.cave,
            0.0,
        ),
        (
            "waves",
            include_bytes!("../../../ambience/waves.ogg"),
            mix.waves,
            mix.waves_pan,
        ),
        (
            "water",
            include_bytes!("../../../ambience/water.ogg"),
            mix.flow,
            mix.flow_pan,
        ),
    ];
    for (layer, (name, bytes, gain, pan)) in mixer.layers.iter_mut().zip(tracks) {
        let target = Level {
            gain: gain * focus,
            pan,
        };
        if let Err(error) = layer.update(&output, bytes, target, seconds, master) {
            // A failed recording cannot interrupt gameplay or the score.
            bevy::log::warn!("Disabling {name} ambience: {error:#}");
            layer.sample = Sample::Failed;
            layer.stop();
        }
    }
}

struct Clip {
    buffer: Buffer,
    trim: f32,
}

// Match average power before applying scene levels. Bound the boost for
// quiet recordings and leave room for short peaks.
fn trim(samples: impl Iterator<Item = f32>) -> f32 {
    let mut count = 0;
    let mut power = 0.0;
    let mut peak = 0.0_f32;
    for sample in samples {
        count += 1;
        power += sample * sample;
        peak = peak.max(sample.abs());
    }
    let rms = (power / count.max(1) as f32).sqrt();
    (0.10 / rms.max(0.015)).min(1.0 / peak.max(0.1))
}

#[derive(Default)]
enum Sample {
    #[default]
    Cold,
    Loading(Task<Result<Clip>>),
    Ready(Clip),
    Failed,
}

#[derive(Clone, Copy, Default)]
struct Level {
    gain: f32,
    pan: f32,
}

#[derive(Default)]
struct Layer {
    sample: Sample,
    voice: Option<Voice>,
    level: Level,
}

impl Layer {
    fn stop(&mut self) {
        self.voice = None;
        self.level = Level::default();
    }

    fn update(
        &mut self,
        output: &Output,
        bytes: &'static [u8],
        target: Level,
        seconds: f32,
        master: f32,
    ) -> Result<()> {
        const SILENCE: f32 = 0.001;
        if target.gain < SILENCE && self.level.gain < SILENCE {
            self.stop();
            return Ok(());
        }
        if let Sample::Cold = self.sample {
            self.sample = Sample::Loading(output.prepare(bytes));
        }
        if let Sample::Loading(task) = &mut self.sample
            && let Some(result) = future::block_on(future::poll_once(task))
        {
            self.sample = Sample::Ready(result?);
        }
        let Sample::Ready(clip) = &self.sample else {
            return Ok(());
        };
        if self.voice.is_none() {
            self.voice = Some(output.start(&clip.buffer)?);
            self.level = Level {
                gain: 0.0,
                pan: target.pan,
            };
        }
        // Smooth steps and camera turns independently of presentation FPS.
        let speed = if target.gain < self.level.gain {
            7.0
        } else {
            3.0
        };
        self.level.gain += (target.gain - self.level.gain) * (1.0 - (-speed * seconds).exp());
        self.level.pan += (target.pan - self.level.pan) * (1.0 - (-10.0 * seconds).exp());
        if let Some(voice) = &self.voice {
            voice.adjust(self.level.gain * clip.trim * master, self.level.pan);
        }
        Ok(())
    }
}
