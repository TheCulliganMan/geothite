//! Restore the explicitly reviewed vibrant Musketunge palette from the
//! authoring manifest. The shipped 2603 bank retained the rejected grey
//! colors despite the active web artwork. Do not change any pixel indices,
//! animation frames, shiny variants, collision or species records.

use crate::minnesota_pokemon_graphics::encode_bitplanes;
use crate::minnesota_pokemon_pixel_art::{colored, png_rgb};
use crate::minnesota_sprite_sheet::MinnesotaSheet;
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

const OLD: [u16; 4] = [32767, 26356, 8521, 0];
const APPROVED: [u16; 4] = [32767, 32457, 20713, 0];
const ROOT: &str = "gfx/pokemon/musketunge";
const APPROVED_MANIFEST: &str = include_str!(
    "../../../planning/minnesota/pokemon/sprites/mn-f123/vibrant-20261104-v2/manifest.json"
);

fn words(p: [u16; 4]) -> Vec<u8> {
    p.into_iter().flat_map(u16::to_le_bytes).collect()
}

pub fn restore_musketunge_palette(files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    // Exact manifest authority: approved front and back are the same indexed
    // palette revision. Accept only the known stale or corrected native bank.
    let manifest: serde_json::Value = serde_json::from_str(APPROVED_MANIFEST)?;
    let approved_views = manifest["sprites"].as_array().context("sprite entries")?;
    ensure!(
        approved_views
            .iter()
            .filter(|entry| entry["species_id"] == "MN_265"
                && entry["normal_palette_rgb555"] == serde_json::json!(APPROVED))
            .count()
            == 2,
        "Musketunge approved palette receipt"
    );
    let normal = format!("{ROOT}/normal.gbcpal");
    let Some(installed) = files.get(&normal) else {
        return Ok(());
    };
    let palette = if *installed == words(OLD) {
        OLD
    } else if *installed == words(APPROVED) {
        APPROVED
    } else {
        return Ok(());
    }; // A subsequent intentionally authored palette wins.
    let old_inks = colored(&[0, 1, 2, 3], palette);
    let mut corrected = Vec::new();
    for (stem, side, columns) in [("front", 56, false), ("back", 48, true)] {
        let png = format!("{ROOT}/{stem}.png");
        let tile = format!("{ROOT}/{stem}.2bpp");
        let sprite =
            MinnesotaSheet::from_png(files.get(&png).context("native Musketunge portrait")?)?;
        ensure!(
            sprite.width == side && sprite.height == side,
            "Musketunge sprite geometry"
        );
        let mut pixels = Vec::with_capacity(side * side);
        for y in 0..side {
            for x in 0..side {
                let rgb = sprite.pixel(x, y).context("portrait pixel")?;
                let ink = old_inks
                    .iter()
                    .position(|c| *c == rgb)
                    .context("native Musketunge ink")?;
                pixels.push(ink as u8);
            }
        }
        ensure!(
            encode_bitplanes(&pixels, side, columns)
                == *files.get(&tile).context("portrait bank")?,
            "Musketunge palette repair must not alter any native pixels"
        );
        corrected.push((png, png_rgb(side, side, &colored(&pixels, APPROVED))?));
    }
    for (key, bytes) in corrected {
        files.insert(key, bytes);
    }
    files.insert(normal, words(APPROVED));
    // Overworld PNGs are grayscale indexed masks, while this four-word
    // palette holds their actual displayed colors. Preserve the shiny bank.
    let field = format!("{ROOT}/overworld.gbcpal");
    if let Some(installed) = files.get_mut(&field) {
        if *installed == words(OLD) {
            *installed = words(APPROVED);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn musketunge_approved_palette_repairs_native_banks_idempotently_without_repainting_shiny() {
        let mut files = BTreeMap::new();
        files.insert(format!("{ROOT}/normal.gbcpal"), words(OLD));
        files.insert(format!("{ROOT}/overworld.gbcpal"), words(OLD));
        files.insert(format!("{ROOT}/overworld-shiny.gbcpal"), vec![7; 8]);
        files.insert(
            format!("{ROOT}/shiny.pal"),
            b"RGB 25, 20, 23\nRGB 8, 9, 10\n".to_vec(),
        );
        for (stem, side, columns) in [("front", 56, false), ("back", 48, true)] {
            let pixels = (0..side * side).map(|p| (p % 4) as u8).collect::<Vec<_>>();
            files.insert(
                format!("{ROOT}/{stem}.png"),
                png_rgb(side, side, &colored(&pixels, OLD)).unwrap(),
            );
            files.insert(
                format!("{ROOT}/{stem}.2bpp"),
                encode_bitplanes(&pixels, side, columns),
            );
        }
        let before = files.clone();
        restore_musketunge_palette(&mut files).unwrap();
        assert_eq!(files[&format!("{ROOT}/normal.gbcpal")], words(APPROVED));
        assert_eq!(files[&format!("{ROOT}/overworld.gbcpal")], words(APPROVED));
        for suffix in [
            "front.2bpp",
            "back.2bpp",
            "shiny.pal",
            "overworld-shiny.gbcpal",
        ] {
            let path = format!("{ROOT}/{suffix}");
            assert_eq!(files[&path], before[&path]);
        }
        let corrected = files.clone();
        restore_musketunge_palette(&mut files).unwrap();
        assert_eq!(files, corrected);
    }
}
