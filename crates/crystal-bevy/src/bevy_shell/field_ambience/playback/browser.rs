//! Web Audio loops share the game's unlocked context and master mute.

use anyhow::{Error, Result};
use bevy::tasks::{AsyncComputeTaskPool, Task};
use js_sys::Uint8Array;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AudioBufferSourceNode, AudioContext, AudioContextState, AudioScheduledSourceNode,
    ChannelCountMode, GainNode, StereoPannerNode,
};

use super::Clip;
use crate::bevy_shell::BROWSER_MUTED;

pub(super) type Backend = crate::bevy_shell::BrowserAudioBackend;
pub(super) type Buffer = web_sys::AudioBuffer;

pub(super) struct Output<'a> {
    context: &'a AudioContext,
    master: &'a GainNode,
}

fn audio_error(error: JsValue) -> Error {
    anyhow::anyhow!("Web Audio ambience: {error:?}")
}

impl<'a> Output<'a> {
    pub(super) fn new(backend: &'a Backend) -> Option<Self> {
        let context = backend.context.as_ref()?;
        if BROWSER_MUTED.with(|muted| muted.get()) || context.state() != AudioContextState::Running
        {
            return None;
        }
        Some(Self {
            context,
            master: backend.master_gain.as_ref()?,
        })
    }

    pub(super) fn prepare(&self, encoded: &'static [u8]) -> Task<Result<Clip>> {
        use wasm_bindgen::JsCast;

        let context = self.context.clone();
        AsyncComputeTaskPool::get().spawn_local(async move {
            // decodeAudioData takes ownership of its input. Give it a separate
            // ArrayBuffer so it cannot detach the game's WebAssembly memory.
            let bytes = Uint8Array::from(encoded);
            let promise = context
                .decode_audio_data(&bytes.buffer())
                .map_err(audio_error)?;
            let buffer = JsFuture::from(promise)
                .await
                .map_err(audio_error)?
                .dyn_into::<Buffer>()
                .map_err(audio_error)?;
            let samples = buffer.get_channel_data(0).map_err(audio_error)?;
            let trim = super::trim(samples.into_iter().step_by(8));
            Ok(Clip { buffer, trim })
        })
    }

    pub(super) fn start(&self, buffer: &Buffer) -> Result<Voice> {
        let voice = Voice {
            source: self.context.create_buffer_source().map_err(audio_error)?,
            gain: self.context.create_gain().map_err(audio_error)?,
            panner: self.context.create_stereo_panner().map_err(audio_error)?,
        };
        voice.source.set_buffer(Some(buffer));
        voice.source.set_loop(true);
        voice.gain.gain().set_value(0.0);
        voice.gain.set_channel_count(1);
        voice
            .gain
            .set_channel_count_mode(ChannelCountMode::Explicit);
        voice
            .source
            .connect_with_audio_node(&voice.gain)
            .map_err(audio_error)?;
        voice
            .gain
            .connect_with_audio_node(&voice.panner)
            .map_err(audio_error)?;
        voice
            .panner
            .connect_with_audio_node(self.master)
            .map_err(audio_error)?;
        voice.source.start().map_err(audio_error)?;
        Ok(voice)
    }
}

pub(super) struct Voice {
    source: AudioBufferSourceNode,
    gain: GainNode,
    panner: StereoPannerNode,
}

impl Voice {
    pub(super) fn adjust(&self, gain: f32, pan: f32) {
        self.gain.gain().set_value(gain);
        self.panner.pan().set_value(pan.clamp(-1.0, 1.0));
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        let _ = AudioScheduledSourceNode::stop(self.source.as_ref());
        let _ = self.source.disconnect();
        let _ = self.gain.disconnect();
        let _ = self.panner.disconnect();
    }
}
