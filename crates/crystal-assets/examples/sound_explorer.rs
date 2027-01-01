//! Build one offline listening room from the local Minnesota pack.
//! Run with `cargo run --locked -p crystal-assets --example sound_explorer -- PACK EXTERNAL.html`.
//! Put `--linked` before the pack to load recordings on demand from a sibling folder.
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crystal_assets::{ModpackAudioAsset, ModpackAudioKind};
use crystal_audio::{AudioPcmFormat, pcm, wav};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::{Value, json};

#[path = "prairie_score/catalog.rs"]
mod catalog;
#[path = "sound_explorer/effects.rs"]
mod effects;
#[path = "sound_explorer/landscape.rs"]
mod landscape;
#[path = "sound_explorer/music.rs"]
mod music;
#[path = "sound_explorer/png.rs"]
mod png;
#[path = "sound_explorer/score.rs"]
mod score;
#[path = "sound_explorer/species.rs"]
mod species;

fn main() -> Result<()> {
    const USAGE: &str = "usage: sound_explorer [--linked] MINNESOTA_PACK EXTERNAL.html";
    let mut args = std::env::args_os().skip(1).peekable();
    let linked = args.next_if(|arg| arg == "--linked").is_some();
    let input = PathBuf::from(args.next().context(USAGE)?);
    let output = PathBuf::from(args.next().context(USAGE)?);
    ensure!(args.next().is_none(), USAGE);
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let directory = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    ensure!(
        !directory.starts_with(&repository),
        "choose an output outside Geothite"
    );
    let pack = crystal_assets::read_verified_compiled_game_pack(input)?;
    let mut catalog = species::entries(&pack)?;
    let revised = crystal_assets::music_revisions::listening_recordings(&pack.data().audio)?;
    let songs = music::entries(pack.data(), &revised)?;
    let effects = effects::entries(pack.data());
    println!(
        "Rendering {} cries, {} music tracks and {} sound effects",
        catalog.len(),
        songs.len(),
        effects.len()
    );
    catalog.extend(songs);
    catalog.extend(effects);
    let folder = linked.then(|| directory.join("Recordings"));
    if let Some(path) = &folder {
        ensure!(
            !path.try_exists()?,
            "choose a directory without a Recordings folder"
        );
    }
    let file = File::create_new(&output)
        .with_context(|| format!("choose a new file for {}", output.display()))?;
    if let Err(error) = export(
        BufWriter::new(file),
        &mut catalog,
        &pack.data().audio,
        &revised,
        folder.as_deref(),
    ) {
        fs::remove_file(&output).context("remove incomplete sound explorer")?;
        return Err(error);
    }
    println!(
        "Wrote {} after checking {} recordings",
        output.display(),
        catalog.len()
    );
    Ok(())
}

fn export(
    mut file: impl Write,
    catalog: &mut [Value],
    assets: &[ModpackAudioAsset],
    revised: &[ModpackAudioAsset],
    folder: Option<&Path>,
) -> Result<()> {
    let page = include_str!("sound_explorer/index.html")
        .replace("/*STYLE*/", include_str!("sound_explorer/style.css"))
        .replace("{{PANORAMA}}", &landscape::image()?);
    let (head, tail) = page
        .split_once("<!--LIBRARY-->")
        .context("missing library slot")?;
    file.write_all(head.as_bytes())?;
    let mut ids = BTreeSet::new();
    let mut recordings = Vec::with_capacity(catalog.len());
    let mut charts = Vec::new();
    for item in &mut *catalog {
        let id = item["id"].as_str().context("missing audio ID")?;
        ensure!(
            id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') && ids.insert(id.to_owned()),
            "invalid or duplicate ID {id}"
        );
        let asset = revised
            .iter()
            .chain(assets)
            .find(|a| a.id == id)
            .with_context(|| format!("missing {id} in supplied pack"))?;
        ensure!(
            item["kind"] == asset.kind.runtime_name(),
            "incorrect kind for {id}"
        );
        let audio =
            render_recording(asset, item).with_context(|| format!("render {}", asset.id))?;
        recordings.push((&asset.id, audio));
        if asset.kind == ModpackAudioKind::Music {
            if let Some(tune) = score::matching(asset)? {
                item["chart"] = score::chart(&tune)?;
                charts.push(asset);
            } else {
                // The listening notes describe the same arrangement as the chart.
                item["note"] = json!("");
            }
        }
    }
    let metadata = serde_json::to_string(catalog)?.replace('<', "\\u003c");
    writeln!(
        file,
        r#"<script type="application/json" id="catalog">{metadata}</script>"#
    )?;
    // Put the controls and index first so browsing can start immediately.
    writeln!(
        file,
        "<script>{}</script>",
        include_str!("sound_explorer/player.js")
    )?;
    if let Some(path) = folder {
        fs::create_dir(path)?;
    }
    for (id, compressed) in recordings {
        recording(&mut file, folder, id, &compressed)?;
    }
    println!("Writing four isolated parts for {} scores", charts.len());
    for asset in charts {
        for (index, part) in score::isolated_parts(asset)?.into_iter().enumerate() {
            let channel = index + 1;
            recording(&mut file, folder, &format!("{}-{channel}", asset.id), &part)?;
        }
    }
    file.write_all(tail.as_bytes())?;
    file.flush()?;
    Ok(())
}

fn recording(
    file: &mut impl Write,
    folder: Option<&Path>,
    id: &str,
    compressed: &[u8],
) -> Result<()> {
    let data = STANDARD.encode(compressed);
    // Classic local scripts work from file URLs without granting the browser
    // filesystem permissions. The payload is only base64, scoped to its tag.
    if let Some(folder) = folder {
        let mut asset = BufWriter::new(File::create_new(folder.join(format!("{id}.js")))?);
        writeln!(asset, "document.currentScript.wav='{data}';")?;
        asset.flush()?;
        writeln!(
            file,
            r#"<script type="application/octet-stream" id="wav-{id}" data-file="Recordings/{id}.js"></script>"#
        )?;
    } else {
        writeln!(
            file,
            r#"<script type="application/octet-stream" id="wav-{id}">{data}</script>"#
        )?;
    }
    Ok(())
}

fn render_recording(asset: &ModpackAudioAsset, item: &mut Value) -> Result<Vec<u8>> {
    let frames = asset.pcm_frame_count.context("missing frame count")?;
    let checksum = asset.payload_hash.as_deref().context("missing PCM hash")?;
    let mut pcm = pcm::decode_midi_pcm(
        &asset
            .midi_program
            .as_ref()
            .context("missing pack MIDI program")?
            .midi_base64,
        AudioPcmFormat {
            sample_rate_hz: 22_050,
            channels: 2,
            bits_per_sample: 16,
        },
        frames.checked_mul(4).context("PCM byte count overflow")?,
        checksum,
        asset.loop_start_sample,
        asset.loop_end_sample,
    )?;
    item["frames"] = json!(frames);
    item["checksum"] = if crystal_assets::music_revisions::smooth_headwaters(&asset.id, &mut pcm) {
        json!(crystal_core::multiplayer::fnv1a32_hex_bytes(&pcm.bytes))
    } else {
        json!(checksum)
    };
    let (start, end) = crystal_assets::music_revisions::playback_loop(
        &asset.id,
        checksum,
        frames,
        asset.loop_start_sample,
        asset.loop_end_sample,
    );
    item["loopStart"] = json!(start);
    item["loopEnd"] = json!(end);
    item["peaks"] = json!(waveform(&pcm.samples));

    compress(&pcm.samples)
}

fn compress(samples: &[i16]) -> Result<Vec<u8>> {
    // Separate gzip members let the browser decode only the selected recording.
    let mut gzip = GzEncoder::new(Vec::new(), Compression::fast());
    gzip.write_all(&wav::canonical_wav(samples)?)?;
    Ok(gzip.finish()?)
}

// RMS per stereo window. Normalization affects the display only.
fn waveform(samples: &[i16]) -> Vec<u8> {
    let bins = 120.min(samples.len() / 2);
    let levels: Vec<_> = (0..bins)
        .map(|i| {
            let boundary = |n| n * (samples.len() / 2) / bins * 2;
            let window = &samples[boundary(i)..boundary(i + 1)];
            let energy = window.iter().map(|&v| f64::from(v).powi(2)).sum::<f64>();
            (energy / window.len() as f64).sqrt()
        })
        .collect();
    let max = levels.iter().copied().fold(1.0, f64::max);
    levels
        .into_iter()
        .map(|v| (v * 100.0 / max).round() as u8)
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn levels_preserve_channels_and_the_final_frame() {
        let mut frames = vec![0; 242];
        frames[1] = i16::MIN;
        frames[241] = i16::MAX;
        let levels = super::waveform(&frames);
        assert_eq!(levels.len(), 120);
        assert_eq!(levels[0], 100);
        assert_eq!(levels[119], 71);
        assert!(levels[1..119].iter().all(|v| *v == 0));
    }
}
