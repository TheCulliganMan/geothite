//! Restore the explicitly reviewed vibrant Musketunge palette from the
//! authoring manifest. The shipped 2603 bank retained the rejected grey
//! colors despite the active web artwork. Do not change any pixel indices,
//! animation frames, shiny variants, collision or species records.

use crate::minnesota_pokemon_pixel_art::{colored, png_rgb};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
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

// Crystal front tiles are row-major and rear tiles column-major.
// Decode exactly the existing two-bit bank; no quantization or resampling.
fn decode_bank(bank: &[u8], side: usize, columns: bool) -> Result<Vec<u8>> {
    ensure!(
        side % 8 == 0 && bank.len() == side * side / 4,
        "portrait bank geometry"
    );
    let tiles = side / 8;
    let mut pixels = vec![0; side * side];
    for major in 0..tiles {
        for minor in 0..tiles {
            let (tx, ty) = if columns {
                (major, minor)
            } else {
                (minor, major)
            };
            let base = (major * tiles + minor) * 16;
            for y in 0..8 {
                for x in 0..8 {
                    pixels[(ty * 8 + y) * side + tx * 8 + x] = ((bank[base + 2 * y] >> (7 - x))
                        & 1)
                        | (((bank[base + 2 * y + 1] >> (7 - x)) & 1) << 1);
                }
            }
        }
    }
    Ok(pixels)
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
    let mut corrected = Vec::new();
    for (stem, side, columns, png_sha, bank_sha) in [
        (
            "front",
            56,
            false,
            "53734837f0c58f448a9d7607dc0d12057392cd0a85d8b94aa0cc5150ccf46638",
            "8a9de5f7aea5077726c84790ac9affb00e211f4640f06632c369ec092d9496a9",
        ),
        (
            "back",
            48,
            true,
            "75df5a746c27ae07ae7418ef8e8d9d08a76233d6ad86c0b693f9eb1f8827071b",
            "72e936232f608e4c2402d1c4215b2efcf6f86b191443946d3b13a36537627987",
        ),
    ] {
        let png = format!("{ROOT}/{stem}.png");
        let tile = format!("{ROOT}/{stem}.2bpp");
        let source = files.get(&png).context("native Musketunge portrait")?;
        let bank = files.get(&tile).context("portrait bank")?;
        let pixels = decode_bank(bank, side, columns)?;
        // A canonical regenerated PNG must exactly match the RGB encoding
        // of the indexed bank, or be the SHA-pinned actual 2603 historical
        // pair independently verified index-for-index (both portrait views).
        // No authoring-only PNG decoder or source sheet needed on web/mobile.
        let canonical = png_rgb(side, side, &colored(&pixels, palette))?;
        let historic = palette == OLD
            && format!("{:x}", Sha256::digest(source)) == png_sha
            && format!("{:x}", Sha256::digest(bank)) == bank_sha;
        ensure!(
            source == &canonical || historic,
            "Musketunge portrait PNG and native indexed bank differ"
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
    fn encode_fixture(pixels: &[u8], side: usize, columns: bool) -> Vec<u8> {
        let tiles = side / 8;
        let mut bank = vec![0; side * side / 4];
        for major in 0..tiles {
            for minor in 0..tiles {
                let (tx, ty) = if columns {
                    (major, minor)
                } else {
                    (minor, major)
                };
                let base = (major * tiles + minor) * 16;
                for y in 0..8 {
                    for x in 0..8 {
                        let ink = pixels[(ty * 8 + y) * side + tx * 8 + x];
                        bank[base + 2 * y] |= (ink & 1) << (7 - x);
                        bank[base + 2 * y + 1] |= (ink >> 1) << (7 - x);
                    }
                }
            }
        }
        bank
    }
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
                encode_fixture(&pixels, side, columns),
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
