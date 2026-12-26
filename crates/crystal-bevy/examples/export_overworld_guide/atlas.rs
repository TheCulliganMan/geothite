//! A small contact sheet per light setting, sampled from the finished terrain.
use std::{fs, path::Path};

use anyhow::{Context, Result, ensure};
use image::{RgbaImage, imageops};
use serde_json::{Value, json};

pub(super) fn previews(out: &Path, manifest: &Value, world: &Value) -> Result<Value> {
    let mut slots = json!({});
    let mut items = Vec::new();
    let (mut x, mut y, mut bottom, mut width) = (0, 0, 0, 0);
    for map in manifest["maps"].as_array().context("atlas views")? {
        let id = map["id"].as_str().context("atlas view")?;
        if !world["maps"].as_array().context("rooms")?.iter().any(|room| {
            room["view"] == id && matches!(room["environment"].as_str(), Some("TOWN" | "ROUTE"))
        }) {
            continue;
        }
        let size = |key: &str| -> Result<u32> {
            let n = map[key].as_u64().context("atlas dimension")?;
            ensure!((1..=2048).contains(&n));
            Ok(n as u32 * 2)
        };
        let (w, h) = (size("width")?, size("height")?);
        if x + w > 1536 {
            x = 0;
            y = bottom;
        }
        slots[id] = json!([x, y, w, h]);
        items.push((map, x, y, w, h));
        x += w;
        width = width.max(x);
        bottom = bottom.max(y + h);
    }
    ensure!(!items.is_empty() && bottom <= 8192, "invalid atlas extent");
    let mut result = json!({"slots":slots,"width":width,"height":bottom});
    for time in ["day", "night", "snow-day", "snow-night"] {
        let mut sheet = RgbaImage::new(width, bottom);
        for &(map, x, y, w, h) in &items {
            let sample = if map[time].is_object() {
                &map[time]
            } else {
                &map[time.strip_prefix("snow-").context("weather variant")?]
            };
            let source = out.join(sample["file"].as_str().context("terrain file")?);
            ensure!(sample["sha256"] == crate::hash(&source)?, "stale atlas terrain");
            let terrain = image::open(source)?.into_rgba8();
            ensure!(terrain.dimensions() == (w * 8, h * 8));
            imageops::replace(&mut sheet, &imageops::thumbnail(&terrain, w, h), x.into(), y.into());
        }
        let path = out.join(format!("atlas-{time}.png"));
        sheet.save(&path)?;
        let hash=crate::hash(&path)?;
        let addressed=out.join(format!("atlas-{time}-{hash}.png"));
        if addressed.exists() {
            ensure!(crate::hash(&addressed)?==hash);
            fs::remove_file(path)?;
        } else {
            fs::rename(path,addressed)?;
        }
        result[time] = json!(hash);
    }
    Ok(result)
}
