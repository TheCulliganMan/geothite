//! Combine verified pack sound and matching native captures into a standalone player.
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use crystal_assets::{GameDataSet, LAKELIGHT_MOVES, ModpackAudioKind};
use crystal_audio::{AudioPcmFormat, pcm, wav};
use crystal_core::battle::damage::MoveCategory;
use crystal_core::models::Move;
use serde::Deserialize;
use serde_json::{Value, json};

#[path = "lakelight_showcase/study.rs"]
mod study;

#[derive(Deserialize)]
struct Catalog {
    moves: Vec<Signature>,
}

#[derive(Deserialize)]
struct Signature {
    id: String,
    display_name: String,
    category: MoveCategory,
    description: String,
    battle: Move,
    learners: [Learner; 1],
}

#[derive(Deserialize)]
struct Learner {
    runtime_name: String,
    level: u8,
}

#[derive(Deserialize)]
struct Capture {
    move_id: String,
    variant: String,
    pack_hash: String,
    review_only: bool,
    frames: usize,
    cues: [(usize, String); 2],
}

fn main() -> Result<()> {
    const USAGE: &str = "usage: lakelight_showcase PACK RENDER_ROOT OUTPUT.html [3D_ROOT]";
    let mut args = std::env::args_os().skip(1);
    let input = args.next().context(USAGE)?;
    let root = PathBuf::from(args.next().context(USAGE)?);
    let output = PathBuf::from(args.next().context(USAGE)?);
    let studies = args.next().map(PathBuf::from);
    ensure!(
        args.next().is_none() && output.extension().is_some_and(|s| s == "html"),
        USAGE
    );
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    ensure!(
        !parent.starts_with(repo) && !output.try_exists()?,
        "choose a fresh HTML file outside the repository"
    );

    let pack = crystal_assets::read_verified_compiled_game_pack(input)?;
    let hash = pack.identity()?.content_hash;
    let catalog: Catalog = serde_json::from_str(include_str!(
        "../../../planning/minnesota/pokemon/lakelight-moves.json"
    ))?;
    ensure!(
        catalog.moves.len() == LAKELIGHT_MOVES.len(),
        "incomplete signature list"
    );
    let mut clips = Vec::new();
    for (id, signature) in LAKELIGHT_MOVES.into_iter().zip(catalog.moves) {
        ensure!(signature.id == id, "unexpected signature order at {id}");
        let directory = root.join(id.to_ascii_lowercase());
        clips.push(
            clip(
                pack.data(),
                &hash,
                signature,
                &directory,
                studies.as_deref(),
            )
            .with_context(|| format!("assemble {id}"))?,
        );
    }
    let data = serde_json::to_string(&clips)?.replace('<', "\\u003c");
    let page = include_str!("lakelight_showcase/index.html").replace("<!--CLIPS-->", &data);
    let mut file = File::create_new(&output)?;
    if let Err(error) = file.write_all(page.as_bytes()) {
        drop(file);
        fs::remove_file(&output)?;
        return Err(error.into());
    }
    println!(
        "Wrote {} verified clips to {}",
        clips.len(),
        output.display()
    );
    Ok(())
}

fn clip(
    data: &GameDataSet,
    hash: &str,
    entry: Signature,
    directory: &Path,
    studies: Option<&Path>,
) -> Result<Value> {
    let capture: Capture =
        serde_json::from_slice(&fs::read(directory.join("player-normal-keyframes.json"))?)?;
    let id = &entry.id;
    let learner = &entry.learners[0];
    ensure!(
        capture.pack_hash == hash
            && capture.move_id == *id
            && capture.variant == "player-normal"
            && (45..=125).contains(&capture.frames)
            && capture.cues[0].0 < capture.cues[1].0
            && (10..capture.frames).contains(&capture.cues[1].0)
            && capture.cues[0].1 == format!("SFX_MN_{id}_CAST")
            && capture.cues[1].1 == format!("SFX_MN_{id}_HIT"),
        "capture does not match the supplied pack or expected cue order"
    );
    ensure!(
        data.moves.get(id) == Some(&entry.battle)
            && data.type_categories.moves.get(id) == Some(&entry.category)
            && data
                .learnsets
                .get(&learner.runtime_name)
                .is_some_and(|rows| rows
                    .iter()
                    .any(|row| row.0 == learner.level && row.1 == *id)),
        "pack does not teach this version of {id}"
    );

    let mut views = BTreeMap::new();
    views.insert("player-normal", native_timeline(directory, &capture)?);
    if !capture.review_only {
        for variant in ["player-shiny", "enemy-normal", "enemy-shiny"] {
            let other: Capture = serde_json::from_slice(&fs::read(
                directory.join(format!("{variant}-keyframes.json")),
            )?)?;
            ensure!(
                other.variant == variant
                    && other.move_id == *id
                    && other.pack_hash == hash
                    && !other.review_only
                    && other.frames == capture.frames
                    && other.cues == capture.cues,
                "mismatched {variant} timeline"
            );
            views.insert(variant, native_timeline(directory, &other)?);
        }
    }
    if let Some(root) = studies {
        views.insert(
            "modeled",
            study::timeline(root, &capture, &learner.runtime_name)?,
        );
    }
    let impact = capture.cues[1].0;
    let audio = soundtrack(data, &capture)?;
    Ok(json!({
        "name":entry.display_name, "species":learner.runtime_name, "level":learner.level,
        "kind":entry.battle.move_type, "category":entry.category, "description":entry.description,
        "power":entry.battle.power, "pp":entry.battle.pp,
        "accuracy":if entry.battle.effect == "ALWAYS_HIT" { "Always".to_owned() } else {format!("{}%",entry.battle.accuracy)},
        "impact":impact, "views":views, "wav":audio
    }))
}

fn native_timeline(directory: &Path, capture: &Capture) -> Result<Value> {
    // Store each distinct native PNG once. Repeated indices preserve every
    // held frame from the VM, including the quiet lead-in and cleanup.
    let mut images = Vec::new();
    let mut indices = BTreeMap::new();
    let mut frames = Vec::new();
    for frame in 0..capture.frames {
        let path = directory
            .join(&capture.variant)
            .join(format!("frame-{frame:03}.png"));
        let png = fs::read(&path).with_context(|| path.display().to_string())?;
        ensure!(
            png.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\xa0\0\0\0\x90"),
            "expected a 160×144 PNG"
        );
        let index = match indices.entry(png) {
            Entry::Occupied(slot) => *slot.get(),
            Entry::Vacant(slot) => {
                images.push(STANDARD.encode(slot.key()));
                *slot.insert(images.len() - 1)
            }
        };
        frames.push(index);
    }
    ensure!(
        images.len() >= 6 && frames.first() == frames.last(),
        "incomplete native timeline"
    );
    Ok(json!({"images": images, "frames": frames}))
}

// Round the absolute frame position, avoiding accumulated fractional drift.
fn stereo_offset(frame: usize) -> usize {
    let samples = frame as u64 * 70_224 * 22_050;
    ((samples + 2_097_152) / 4_194_304) as usize * 2
}

fn soundtrack(data: &GameDataSet, capture: &Capture) -> Result<String> {
    let mut track = vec![0; stereo_offset(capture.frames)];
    let mut end = 0;
    for (frame, id) in &capture.cues {
        let asset = data
            .audio
            .iter()
            .find(|a| a.id == *id && a.kind == ModpackAudioKind::SoundEffect)
            .with_context(|| format!("missing {id}"))?;
        let sound = pcm::decode_midi_pcm(
            &asset
                .midi_program
                .as_ref()
                .context("missing MIDI")?
                .midi_base64,
            AudioPcmFormat {
                sample_rate_hz: 22_050,
                channels: 2,
                bits_per_sample: 16,
            },
            asset
                .pcm_frame_count
                .context("missing frame count")?
                .checked_mul(4)
                .context("PCM overflow")?,
            asset.payload_hash.as_deref().context("missing PCM hash")?,
            asset.loop_start_sample,
            asset.loop_end_sample,
        )?;
        let start = stereo_offset(*frame);
        ensure!(
            sound.loop_range.is_none() && start >= end,
            "looping or overlapping {id}"
        );
        end = start + sound.samples.len();
        track
            .get_mut(start..end)
            .with_context(|| format!("{id} exceeds clip"))?
            .copy_from_slice(&sound.samples);
    }
    Ok(STANDARD.encode(wav::canonical_wav(&track)?))
}
