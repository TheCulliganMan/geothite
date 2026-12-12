//! Make local listening comparisons from two user-supplied Minnesota packs.
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use crystal_assets::{CompiledGamePack, ModpackAudioAsset};
use crystal_audio::pcm::{self, CrySynthesisParameters, ModifiedCryRequest};
use crystal_audio::{AudioPcmFormat, wav};

#[path = "compare_minnesota_audio/medley.rs"]
mod medley;

const RATE: usize = 22_050;
const FORMAT: AudioPcmFormat = AudioPcmFormat {
    sample_rate_hz: RATE as u32,
    channels: 2,
    bits_per_sample: 16,
};

fn main() -> Result<()> {
    let paths = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let [origin, revision, directory] = paths.as_slice() else {
        anyhow::bail!("usage: compare_minnesota_audio ORIGINAL_PACK NEW_PACK EXTERNAL_DIRECTORY");
    };
    fs::create_dir_all(directory)?;
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    ensure!(
        !directory.canonicalize()?.starts_with(checkout),
        "choose an external listening directory"
    );
    let original = crystal_assets::read_verified_compiled_game_pack(origin)?;
    let revised = crystal_assets::read_verified_compiled_game_pack(revision)?;
    let mut voices = Vec::new();
    for name in [
        "POUCHID",
        "BIRCHIT",
        "KINDLIT",
        "MESABLAST",
        "BOREALYNX",
        "MOSQUITAN",
    ] {
        gap(&mut voices, 800);
        voices.extend_from_slice(&cry(&original, name)?.samples);
        gap(&mut voices, 300);
        voices.extend_from_slice(&cry(&revised, name)?.samples);
    }
    wav::write_canonical_wav(&directory.join("original-cries.wav"), &voices)?;

    let mut music = Vec::new();
    for map in [
        "MnStateFairgrounds",
        "MnLakeItasca",
        "MnDuluth",
        "MnBoundaryWaters",
        "MnMinneapolis",
    ] {
        gap(&mut music, 900);
        excerpt(&mut music, &theme(&original, map)?)?;
        gap(&mut music, 400);
        excerpt(&mut music, &theme(&revised, map)?)?;
    }
    wav::write_canonical_wav(&directory.join("original-themes.wav"), &music)?;

    let mut new_places = Vec::new();
    let mut sampler = Vec::new();
    let mut mix = Vec::new();
    for scene in medley::SCENES {
        let map = scene.map;
        gap(&mut new_places, 900);
        excerpt(&mut new_places, &theme(&original, map)?)?;
        gap(&mut new_places, 400);
        let start = new_places.len();
        let revised_theme = theme(&revised, map)?;
        excerpt(&mut new_places, &revised_theme)?;
        scene.append(&mut mix, &revised_theme, &revised)?;
        gap(&mut sampler, 600);
        sampler.extend_from_slice(&new_places[start..]);
    }
    wav::write_canonical_wav(&directory.join("seven-places.wav"), &new_places)?;
    wav::write_canonical_wav(&directory.join("wildrice-preview.wav"), &sampler)?;
    wav::write_canonical_wav(&directory.join("one-day-in-minnesota.wav"), &mix)?;

    let references = directory.join("references");
    fs::create_dir_all(&references)?;
    for name in [
        "LUGIA",
        "HO_OH",
        "TYRANITAR",
        "SUICUNE",
        "PARASECT",
        "NOCTOWL",
        "RAICHU",
        "SLUGMA",
        "TOGEPI",
    ] {
        wav::write_canonical_wav(
            &references.join(format!("{name}.wav")),
            &cry(&original, name)?.samples,
        )?;
    }
    Ok(())
}

fn gap(reel: &mut Vec<i16>, milliseconds: usize) {
    if !reel.is_empty() {
        reel.extend(std::iter::repeat_n(0, 2 * (RATE * milliseconds / 1000)));
    }
}

fn asset<'a>(pack: &'a CompiledGamePack, id: &str) -> Result<&'a ModpackAudioAsset> {
    pack.data()
        .audio
        .iter()
        .find(|entry| entry.id == id)
        .with_context(|| format!("missing {id}"))
}

fn cry(pack: &CompiledGamePack, name: &str) -> Result<pcm::DecodedPcmAudio> {
    let registers = pack
        .data()
        .pokemon_cries
        .get(name)
        .with_context(|| format!("no cry for {name}"))?;
    let source = asset(pack, &registers.cry)?;
    pcm::decode_modified_cry(
        &source
            .midi_program
            .as_ref()
            .context("expected a MIDI cry")?
            .midi_base64,
        &ModifiedCryRequest {
            format: FORMAT,
            byte_len: source.pcm_frame_count.context("missing frame count")? * 4,
            payload_hash: source.payload_hash.clone().context("missing PCM hash")?,
            parameters: CrySynthesisParameters {
                pitch: registers.pitch as u16,
                length: registers.length as u16,
            },
        },
    )
}

fn theme(pack: &CompiledGamePack, map: &str) -> Result<pcm::DecodedPcmAudio> {
    let id = pack
        .data()
        .map_music(map)?
        .with_context(|| format!("missing music for {map}"))?;
    let source = asset(pack, id)?;
    pcm::decode_midi_pcm(
        &source
            .midi_program
            .as_ref()
            .context("expected MIDI music")?
            .midi_base64,
        FORMAT,
        source.pcm_frame_count.context("missing frame count")? * 4,
        source.payload_hash.as_deref().context("missing PCM hash")?,
        source.loop_start_sample,
        source.loop_end_sample,
    )
}

fn excerpt(reel: &mut Vec<i16>, decoded: &pcm::DecodedPcmAudio) -> Result<()> {
    // Compare the first six seconds of the repeating section. Use a short
    // fade at each cut in the reel only, leaving the full recordings intact.
    let (start, end) = decoded.loop_range.context("missing theme loop")?;
    let samples = &decoded.samples[2 * start..2 * end.min(start + 6 * RATE)];
    let fade = RATE / 50;
    let frames = samples.len() / 2;
    for (frame, pair) in samples.as_chunks::<2>().0.iter().enumerate() {
        let gain = frame.min(frames - 1 - frame).min(fade) as i32;
        reel.extend(pair.map(|value| (i32::from(value) * gain / fade as i32) as i16));
    }
    Ok(())
}
