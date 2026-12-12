//! Attach a native, fixed-clock 3D study to the same attack timeline.
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder};
use serde_json::{Value, json};

use super::Capture;

pub(super) fn timeline(root: &Path, attack: &Capture, learner: &str) -> Result<Value> {
    let dir = root.join(format!("study-{}", attack.move_id));
    let timing = fs::read_to_string(dir.join("battle-timing.csv"))?;
    let clock = fs::read_to_string(dir.join("capture-clock-mode.txt"))?;
    ensure!(clock.starts_with("game:"), "expected a game-clock study");
    let cue = format!("Move:Player:{}:", attack.move_id);
    let mut rows = timing.lines();
    let columns = rows.next().context("missing study timing")?;
    ensure!(
        columns.starts_with("frame,seconds,map,player_species,enemy_species,cues,modeled,source_art,source_frame,bgp,source_objects,"),
        "unrecognized battle timing columns"
    );
    let mut first_hit = None;
    // The study's leading columns contain engine IDs, not quoted display text.
    for row in rows.take(attack.frames) {
        let fields: Vec<_> = row.split(',').take(24).collect();
        ensure!(
            fields.len() == 24
                && fields[3] == learner
                && fields[6].split('|').any(|name| name == learner)
                && (fields[5].is_empty() || fields[5].starts_with(&cue))
                && fields[22] == "30"
                && fields[23] == "modeled_3d",
            "expected a 30 Hz 3D study of {learner} using {}",
            attack.move_id
        );
        if first_hit.is_none() && fields[10].contains("BATTLE_ANIM_OBJ_HIT") {
            ensure!(fields[5].starts_with(&cue), "hit outside move");
            first_hit = Some(fields[8].parse::<usize>()?);
        }
    }
    ensure!(
        first_hit == Some(attack.cues[1].0),
        "contact and sound disagree"
    );

    // A 30 Hz capture holds each image for two source ticks. Compress the
    // modeled scenes for offline playback, retaining the original resolution.
    let mut images = Vec::new();
    let frames: Vec<_> = (0..attack.frames).map(|tick| tick / 2).collect();
    for index in 0..attack.frames.div_ceil(2) {
        let path = dir.join(format!("frame-{index:05}.png"));
        let image = image::open(&path)
            .with_context(|| path.display().to_string())?
            .into_rgb8();
        ensure!(image.dimensions() == (640, 480), "expected 640×480 study");
        let mut bytes = Vec::new();
        JpegEncoder::new_with_quality(&mut bytes, 93).write_image(
            image.as_raw(),
            640,
            480,
            ExtendedColorType::Rgb8,
        )?;
        images.push(STANDARD.encode(bytes));
    }
    Ok(json!({"images":images, "frames":frames}))
}
