//! Publish an external Minnesota pack and a listening copy of the complete score.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use crystal_assets::{CompiledGamePack, MinnesotaTune};
use crystal_audio::{AudioPcmFormat, pcm, wav};

#[path = "prairie_score/catalog.rs"]
mod catalog;
#[path = "prairie_score/placement.rs"]
mod placement;

fn main() -> Result<()> {
    let paths = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let [base, output, directory] = paths.as_slice() else {
        anyhow::bail!("usage: prairie_score BASE_PACK NEW_PACK EXTERNAL_LISTEN_DIRECTORY");
    };
    ensure!(!output.try_exists()?, "choose a fresh pack output");
    std::fs::create_dir_all(directory)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    ensure!(
        !directory.canonicalize()?.starts_with(root),
        "choose an external directory"
    );
    ensure!(
        directory.read_dir()?.next().is_none(),
        "choose an empty listening directory"
    );

    let base = crystal_assets::read_verified_compiled_game_pack(base)?;
    let locations = base
        .data()
        .maps
        .keys()
        .filter(|map| map.starts_with("Mn"))
        .map(|map| Ok((map.clone(), placement::cue(map)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    ensure!(!locations.is_empty(), "expected a Minnesota pack");
    let tunes = catalog::tracks()
        .map(|t| t.cue)
        .chain(catalog::other_themes())
        .collect::<Vec<_>>();
    for track in catalog::tracks() {
        ensure!(
            !track.title.is_empty() && !track.note.is_empty() && !track.place.is_empty(),
            "missing credits for {}",
            track.cue.id
        );
    }
    println!(
        "Scoring {} maps with {} themes",
        locations.len(),
        tunes.len()
    );
    let pack = crystal_assets::build_minnesota_soundtrack(&base, &tunes, &locations)?;
    drop(base);
    pack.write_preserving_storage(output)?;
    let published = crystal_assets::read_verified_compiled_game_pack(output)?;
    ensure!(pack == published, "music pack differs on readback");
    drop(pack);
    export(&published, &tunes, directory)
}

fn export(pack: &CompiledGamePack, tunes: &[MinnesotaTune], directory: &Path) -> Result<()> {
    let mut battles = Vec::new();
    let mut journey = Vec::new();
    let mut towns = Vec::new();
    let mut roads = Vec::new();
    let mut album = Vec::new();
    for tune in tunes {
        let id = tune.id;
        let asset = pack
            .data()
            .audio
            .iter()
            .find(|a| a.id == id)
            .context("missing cue")?;
        let decoded = pcm::decode_midi_pcm(
            &asset
                .midi_program
                .as_ref()
                .context("missing MIDI")?
                .midi_base64,
            AudioPcmFormat {
                sample_rate_hz: 22050,
                channels: 2,
                bits_per_sample: 16,
            },
            asset.pcm_frame_count.context("missing frame count")? * 4,
            asset.payload_hash.as_deref().context("missing PCM hash")?,
            asset.loop_start_sample,
            asset.loop_end_sample,
        )
        .with_context(|| format!("verify {id}"))?;
        let (start, end) = decoded.loop_range.context("missing loop")?;
        let samples = &decoded.samples;
        ensure!(end * 2 == samples.len() && start < end, "bad loop for {id}");
        let peak = samples
            .iter()
            .map(|s| s.unsigned_abs())
            .max()
            .unwrap_or_default();
        let step = (0..2)
            .map(|side| samples[start * 2 + side].abs_diff(samples[(end - 1) * 2 + side]))
            .max()
            .unwrap_or_default();
        println!("{id} {start}..{end} peak {peak} wrap {step}");
        ensure!(
            peak > 0 && peak < 32767 && step < 3000,
            "check levels and loop in {id}"
        );
        wav::write_canonical_wav(&directory.join(format!("{id}.wav")), samples)?;
        if !album.is_empty() {
            album.extend(std::iter::repeat_n(0, 22050));
        }
        album.extend_from_slice(samples);
        if let Some(track) = catalog::tracks().find(|t| t.cue.id == id) {
            let sampler = match track.section {
                "MN · Battles" => &mut battles,
                "MN · Victory" => continue,
                _ => &mut journey,
            };
            // Keep each opening intact and let the first eight bars of its riff play out.
            let bars = tune
                .score
                .split_once("@loop")
                .context("missing loop marker")?
                .1
                .lines()
                .filter(|line| line.contains('|') && !line.trim_start().starts_with("//"))
                .count();
            let excerpt = sampler.len();
            let cutoff = start + 8 * (end - start) / bars;
            for (index, pair) in samples.as_chunks::<2>().0.iter().take(cutoff).enumerate() {
                let gain = (cutoff - index).min(6615) as i32;
                sampler.extend(pair.iter().map(|s| (i32::from(*s) * gain / 6615) as i16));
            }
            sampler.extend(std::iter::repeat_n(0, 11024));
            if track.section == "MN · Towns" {
                towns.extend_from_slice(&sampler[excerpt..]);
            } else if track.section == "MN · Routes" {
                roads.extend_from_slice(&sampler[excerpt..]);
            }
        }
    }
    wav::write_canonical_wav(&directory.join("Battle Reel.wav"), &battles)?;
    wav::write_canonical_wav(&directory.join("Journey Reel.wav"), &journey)?;
    wav::write_canonical_wav(&directory.join("Town Reel.wav"), &towns)?;
    wav::write_canonical_wav(&directory.join("Route Reel.wav"), &roads)?;
    wav::write_canonical_wav(&directory.join("Prairie.wav"), &album)
}
