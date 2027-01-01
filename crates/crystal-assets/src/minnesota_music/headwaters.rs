//! Playback treatment for the rests on either side of the title repeat.
use std::sync::Arc;

use crystal_audio::pcm::DecodedPcmAudio;
use crystal_core::multiplayer::fnv1a32_hex_bytes;

use super::{FORMAT, HEADWATERS, MinnesotaTune};

/// Give the verified title recording a continuous release into the refrain.
/// Returns false and leaves other recordings and custom loop points untouched.
/// Call once after decoding, before caching or exporting the playback copy.
pub fn smooth_headwaters(id: &str, pcm: &mut DecodedPcmAudio) -> bool {
    let Some((start, end)) = pcm.loop_range else {
        return false;
    };
    if id != MinnesotaTune::HEADWATERS.id
        || pcm.format != FORMAT
        || Some(start) != HEADWATERS.loop_start
        || end != HEADWATERS.frames
        || pcm.samples.len() != end * 2
        || pcm.bytes.len() != end * 4
        || fnv1a32_hex_bytes(&pcm.bytes) != HEADWATERS.hash
    {
        return false;
    }

    // The four-bar call and the final bar both leave one subdivision
    // empty before the repeat. The refrain rests for one more. Carry the
    // last held chord through both rests, using the same lead-in on the
    // first pass and every return. Keep the first attack exactly in time.
    let step = start / (4 * 16);
    let (frames, _) = Arc::make_mut(&mut pcm.samples).as_chunks_mut::<2>();
    let bytes = Arc::make_mut(&mut pcm.bytes);
    // A two-millisecond attack also protects a direct start after a skip.
    for (i, frame) in frames[..44].iter_mut().enumerate() {
        for sample in frame.iter_mut() {
            *sample = (i32::from(*sample) * i as i32 / 44) as i16;
        }
        write_frame(bytes, i, *frame);
    }
    let edge = step / 10;
    for i in 0..2 * step {
        let chord = frames[end - 3 * step + i];
        let decay = 1.0 - i as f32 / (2 * step) as f32;
        let gain = 0.46 * decay * decay;
        let mix = i.min(2 * step - 1 - i).min(edge) as f32 / edge as f32;
        let mut blend = |index: usize| {
            for (channel, note) in chord.into_iter().enumerate() {
                let sample = &mut frames[index][channel];
                let wet = f32::from(note) * gain;
                *sample = (f32::from(*sample) * (1.0 - mix) + wet * mix).round() as i16;
            }
            write_frame(bytes, index, frames[index]);
        };
        blend(start - step + i);
        if i < step {
            blend(end - step + i);
        }
    }
    true
}

fn write_frame(bytes: &mut [u8], index: usize, [left, right]: [i16; 2]) {
    let offset = index * 4;
    bytes[offset..offset + 2].copy_from_slice(&left.to_le_bytes());
    bytes[offset + 2..offset + 4].copy_from_slice(&right.to_le_bytes());
}
