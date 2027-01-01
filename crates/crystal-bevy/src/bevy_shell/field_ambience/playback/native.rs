//! Decode each recording off the game and audio threads, then loop its
//! shared samples on an independent sink without opening another device.

use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use anyhow::Result;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use rodio::source::ChannelVolume;
use rodio::{Decoder, OutputStreamHandle, Sink, Source};

use super::Clip;
use crate::bevy_shell::{NativeAudioOutput, PcmLoopSource, native_samples};

pub(super) type Backend = crate::bevy_shell::NativeAudioBackend;

pub(super) struct Buffer {
    mono: Arc<[i16]>,
    rate: u32,
}

pub(super) struct Output<'a>(&'a OutputStreamHandle);

impl<'a> Output<'a> {
    pub(super) fn new(backend: &'a Backend) -> Option<Self> {
        match &backend.output {
            NativeAudioOutput::Device { handle, .. } if backend.output_volume() > 0.0 => {
                Some(Self(handle))
            }
            _ => None,
        }
    }

    pub(super) fn prepare(&self, encoded: &'static [u8]) -> Task<Result<Clip>> {
        AsyncComputeTaskPool::get().spawn(async move {
            let decoder = Decoder::new_vorbis(Cursor::new(encoded))?;
            let rate = decoder.sample_rate();
            let channels = decoder.channels();
            let mut samples: Vec<i16> = decoder.collect();
            if channels == 2 {
                for i in 0..samples.len() / 2 {
                    let left = i32::from(samples[2 * i]);
                    let right = i32::from(samples[2 * i + 1]);
                    samples[i] = ((left + right) / 2) as i16;
                }
                samples.truncate(samples.len() / 2);
            }
            anyhow::ensure!(
                matches!(channels, 1 | 2) && !samples.is_empty(),
                "invalid ambience"
            );
            let trim = super::trim(samples.iter().map(|&s| f32::from(s) / 32768.0));
            let buffer = Buffer {
                mono: samples.into(),
                rate,
            };
            Ok(Clip { buffer, trim })
        })
    }

    pub(super) fn start(&self, buffer: &Buffer) -> Result<Voice> {
        let samples = PcmLoopSource::new(
            native_samples::Samples::direct(Arc::clone(&buffer.mono)),
            1,
            buffer.rate,
            0,
            buffer.mono.len(),
        )?;
        let sink = Sink::try_new(self.0)?;
        sink.set_volume(0.0);
        let pan = Arc::new(AtomicU32::new(0));
        let audio_pan = Arc::clone(&pan);
        let stereo = ChannelVolume::new(samples.convert_samples::<f32>(), vec![0.0; 2]);
        sink.append(
            stereo.periodic_access(Duration::from_millis(10), move |source| {
                // Match the Web Audio equal-power panner. The scalar is independent
                // of other state and never needs a lock on the device thread.
                let pan = f32::from_bits(audio_pan.load(Ordering::Relaxed));
                let (right, left) = ((pan + 1.0) * std::f32::consts::FRAC_PI_4).sin_cos();
                source.set_volume(0, left);
                source.set_volume(1, right);
            }),
        );
        Ok(Voice { sink, pan })
    }
}

pub(super) struct Voice {
    sink: Sink,
    pan: Arc<AtomicU32>,
}

impl Voice {
    pub(super) fn adjust(&self, gain: f32, pan: f32) {
        self.pan.store(pan.to_bits(), Ordering::Relaxed);
        self.sink.set_volume(gain);
    }
}
