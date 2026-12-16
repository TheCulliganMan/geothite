//! Compile authored six-pose cutouts into literal GBC OBJ pixels and tile banks.
//!
//! Ink zero is transparent everywhere, including enclosed holes. Foreground
//! source colors quantize only to inks 1..=3. All poses share a single sampling
//! transform per species; walking never independently rescales the body.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Component, Path};

use anyhow::{Context, Result, ensure};
use flate2::write::ZlibEncoder;
use flate2::{Compression, Crc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::CompiledGamePack;
use crate::minnesota_pokemon_pixel_art::bitplanes;
use crate::minnesota_sprite_sheet::MinnesotaSheet;

#[path = "minnesota_sprite_archive.rs"]
mod archive;

#[path = "minnesota_overworld_sampling.rs"]
mod sampling;

pub use sampling::{OverworldFrameSource, OverworldPose, OverworldSampling, OverworldSpeciesSource};
use sampling::{FRAMES, PIXELS, POSES, SIZE, rgb555};
#[cfg(test)]
use sampling::{Transform, sample_frame, validate_frame};

/// A complete original evolutionary family, with no roster/pack mutation.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OverworldManifest {
    pub schema_version: u16,
    pub family_id: String,
    pub species: Vec<OverworldSpeciesSource>,
}

/// Validated runtime files are separate from retained source/review artifacts.
#[derive(Debug)]
pub struct OverworldCompilation {
    pub runtime_files: BTreeMap<String, Vec<u8>>,
    pub review_files: BTreeMap<String, Vec<u8>>,
}

impl OverworldManifest {
    /// Parse a strict authoring manifest. Returns an error for invalid JSON.
    pub fn from_json(bytes: &[u8]) -> Result<Self> {
        serde_json::from_slice(bytes).context("parse overworld sprite manifest")
    }

    /// Compile source crops, preserving literal transparency and shared scale.
    ///
    /// Returns errors for unsafe paths, invalid palettes/geometry, missing poses,
    /// clipped or empty source art, blank native frames, or identical walk pairs.
    /// Source paths are relative to `source_root`; no files are modified.
    pub fn compile(&self, source_root: &Path) -> Result<OverworldCompilation> {
        ensure!(
            self.schema_version == 1,
            "unsupported overworld manifest version"
        );
        ensure!(
            self.family_id.starts_with("MN_F")
                && self.family_id.len() > 4
                && self.family_id[4..].bytes().all(|c| c.is_ascii_digit()),
            "invalid family ID"
        );
        ensure!(
            (1..=3).contains(&self.species.len()),
            "one complete family of 1..3 species required"
        );
        let mut identities = BTreeSet::new();
        let mut tokens = BTreeSet::new();
        let mut sources = BTreeMap::new();
        let mut source_hashes = BTreeMap::new();
        let mut runtime_files = BTreeMap::new();
        let mut review_files = BTreeMap::new();
        for species in &self.species {
            sampling::validate_species(species)?;
            ensure!(
                identities.insert(&species.species_id) && tokens.insert(&species.runtime_token),
                "duplicate species identity/token"
            );
            for frame in &species.frames {
                safe_relative(&frame.source)?;
                if !sources.contains_key(&frame.source) {
                    let bytes = fs::read(source_root.join(&frame.source))
                        .with_context(|| format!("read {}", frame.source))?;
                    let sheet = MinnesotaSheet::from_png(&bytes)?;
                    let hash = sha256(&bytes);
                    review_files.insert(format!("sources/{hash}.png"), bytes);
                    source_hashes.insert(frame.source.clone(), hash);
                    sources.insert(frame.source.clone(), sheet);
                }
            }
        }
        let mut records = Vec::new();
        let mut normal_board = vec![0_u8; 96 * 16 * self.species.len() * 4];
        let mut shiny_board = normal_board.clone();
        for (row, species) in self.species.iter().enumerate() {
            let sampled = sampling::sample_species(species, &sources)?;
            let union = sampled.union;
            let bank = sampled.pixels;
            review_files.insert(
                format!(
                    "review/{}.source-bounds.png",
                    species.runtime_token.to_ascii_lowercase()
                ),
                source_bounds_overlay(species, &sources, &sampled.bounds, union)?,
            );
            let mut frame_records = Vec::new();
            for ((frame, source_bounds), pixels) in species
                .frames
                .iter()
                .zip(&sampled.bounds)
                .zip(bank.chunks_exact(PIXELS))
            {
                frame_records.push(serde_json::json!({
                    "pose": frame.pose,
                    "source": frame.source,
                    "source_sha256": source_hashes[&frame.source],
                    "crop": frame.crop,
                    "source_alpha_bounds": source_bounds,
                    "native_bounds": pixel_bounds(pixels),
                    "rows": rows(pixels),
                    "pixel_sha256": sha256(pixels),
                }));
            }
            let token = species.runtime_token.to_ascii_lowercase();
            let prefix = format!("gfx/pokemon/{token}/overworld");
            let tiles = bitplanes(&bank, SIZE, SIZE * FRAMES);
            ensure!(
                decode_overworld_bitplanes(&tiles)? == bank,
                "native tile roundtrip mismatch"
            );
            let gray = rgba_pixels(&bank, &[[255; 3], [170; 3], [85; 3], [0; 3]]);
            let png = png_rgba(16, 96, &gray)?;
            validate_indexed_png(&png, &bank)?;
            runtime_files.insert(format!("{prefix}.png"), png);
            runtime_files.insert(format!("{prefix}.2bpp"), tiles);
            runtime_files.insert(
                format!("{prefix}.gbcpal"),
                palette_bytes(species.palette_rgb555),
            );
            runtime_files.insert(
                format!("{prefix}-shiny.gbcpal"),
                palette_bytes(species.shiny_palette_rgb555),
            );
            for (name, words, board) in [
                ("normal", species.palette_rgb555, &mut normal_board),
                ("shiny", species.shiny_palette_rgb555, &mut shiny_board),
            ] {
                let horizontal = horizontal_rgba(&bank, &words.map(rgb555));
                board[row * 96 * 16 * 4..(row + 1) * 96 * 16 * 4].copy_from_slice(&horizontal);
                review_files.insert(
                    format!("review/{token}.{name}.png"),
                    png_rgba(96, 16, &horizontal)?,
                );
                review_files.insert(
                    format!("review/{token}.{name}-8x.png"),
                    png_rgba(768, 128, &nearest_zoom(&horizontal, 96, 16, 8))?,
                );
            }
            records.push(serde_json::json!({
                "species_id": species.species_id,
                "runtime_token": species.runtime_token,
                "palette_rgb555": species.palette_rgb555,
                "shiny_palette_rgb555": species.shiny_palette_rgb555,
                "fit": species.fit,
                "baseline": 14,
                "shared_source_bounds": union,
                "sampling": species.sampling,
                "alpha_threshold": species.alpha_threshold,
                "minimum_foreground_samples": species.minimum_foreground_samples,
                "black_priority_samples": species.black_priority_samples,
                "interior_black_samples": species.interior_black_samples,
                "opaque_interior_minimum_samples": species.opaque_interior_minimum_samples,
                "frames": frame_records,
            }));
        }
        for (name, board) in [("normal", normal_board), ("shiny", shiny_board)] {
            let height = 16 * self.species.len();
            review_files.insert(
                format!("review/line.{name}.png"),
                png_rgba(96, height, &board)?,
            );
            review_files.insert(
                format!("review/line.{name}-8x.png"),
                png_rgba(768, height * 8, &nearest_zoom(&board, 96, height, 8))?,
            );
        }
        review_files.insert(
            "compiled-index.json".into(),
            serde_json::to_vec_pretty(&serde_json::json!({
                "schema_version": 1,
                "family_id": self.family_id,
                "frame_size": [16, 16],
                "frame_order": POSES,
                "obj_zero": "transparent_everywhere",
                "species": records,
            }))?,
        );
        review_files.insert(
            "source-manifest.json".into(),
            serde_json::to_vec_pretty(self)?,
        );
        Ok(OverworldCompilation {
            runtime_files,
            review_files,
        })
    }
}

impl OverworldCompilation {
    /// Install these compiled native banks into a separate verified game pack.
    ///
    /// Species data, audio and existing runtime files are preserved. Identical
    /// banks may be installed again; replacing different existing art is rejected.
    /// Review boards and source images are never installed as runtime assets.
    ///
    /// # Errors
    /// Returns an error for an invalid base, unsafe asset path, conflicting
    /// existing asset, or a result that fails pack verification.
    pub fn build_pack(&self, base: &CompiledGamePack) -> Result<CompiledGamePack> {
        crate::verify_compiled_game_pack_for_runtime(base)?;
        let mut pack = base.clone();
        for (name, bytes) in &self.runtime_files {
            crate::validate_compiled_runtime_file_key(name)?;
            if let Some(existing) = pack.runtime_files.get(name) {
                ensure!(existing == bytes, "overworld asset already differs: {name}");
            } else {
                pack.runtime_files.insert(name.clone(), bytes.clone());
            }
        }
        pack.identity = crate::derive_compiled_game_pack_identity_from_manifest(
            pack.format_version,
            &pack.data,
            &pack.audio_manifest,
            &pack.runtime_files,
            &pack.report,
        )?;
        crate::verify_compiled_game_pack_for_runtime(&pack)?;
        Ok(pack)
    }

    /// Write outputs while retaining every old/new byte version.
    ///
    /// The caller must choose an ignored output directory. Returns an error for
    /// an unsafe generated path or any filesystem failure.
    pub fn write_to(&self, output: &Path) -> Result<()> {
        for (name, bytes) in self.runtime_files.iter().chain(&self.review_files) {
            safe_relative(name)?;
            let path = output.join(name);
            fs::create_dir_all(path.parent().context("output parent")?)?;
            archive::write_render(&path, bytes)?;
        }
        Ok(())
    }
}

fn safe_relative(value: &str) -> Result<()> {
    ensure!(
        !value.is_empty()
            && Path::new(value)
                .components()
                .all(|part| matches!(part, Component::Normal(_))),
        "path must be relative with no parent traversal: {value}"
    );
    Ok(())
}

fn source_bounds_overlay(
    species: &OverworldSpeciesSource,
    sources: &BTreeMap<String, MinnesotaSheet>,
    bounds: &[[usize; 4]],
    union: [usize; 4],
) -> Result<Vec<u8>> {
    let [_, _, width, height] = species.frames[0].crop;
    let output_width = width * FRAMES;
    let mut pixels = vec![0; output_width * height * 4];
    for (index, frame) in species.frames.iter().enumerate() {
        let sheet = &sources[&frame.source];
        for y in 0..height {
            for x in 0..width {
                let offset = (y * output_width + index * width + x) * 4;
                let point = (frame.crop[0] + x, frame.crop[1] + y);
                let rgb = if sheet.alpha(point.0, point.1).expect("valid crop")
                    >= species.alpha_threshold
                {
                    sheet.pixel(point.0, point.1).expect("valid crop")
                } else {
                    [if (x / 8 + y / 8) % 2 == 0 { 220 } else { 240 }; 3]
                };
                pixels[offset..offset + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
        }
        // Green is the common transform; red is this pose's actual alpha bound.
        for (rectangle, color) in [(union, [0, 160, 0, 255]), (bounds[index], [220, 0, 0, 255])] {
            let [left, top, w, h] = rectangle;
            for y in top..top + h {
                for x in left..left + w {
                    if x == left || y == top || x + 1 == left + w || y + 1 == top + h {
                        let offset = (y * output_width + index * width + x) * 4;
                        pixels[offset..offset + 4].copy_from_slice(&color);
                    }
                }
            }
        }
    }
    png_rgba(output_width, height, &pixels)
}

fn pixel_bounds(pixels: &[u8]) -> Option<[usize; 4]> {
    let points = pixels
        .iter()
        .enumerate()
        .filter(|(_, ink)| **ink != 0)
        .map(|(index, _)| (index % 16, index / 16))
        .collect::<Vec<_>>();
    let x = points.iter().map(|p| p.0).min()?;
    let y = points.iter().map(|p| p.1).min()?;
    Some([
        x,
        y,
        points.iter().map(|p| p.0).max()? - x + 1,
        points.iter().map(|p| p.1).max()? - y + 1,
    ])
}
fn rows(pixels: &[u8]) -> Vec<String> {
    pixels
        .as_chunks::<16>()
        .0
        .iter()
        .map(|row| row.iter().map(|&ink| char::from(b'0' + ink)).collect())
        .collect()
}
fn palette_bytes(words: [u16; 4]) -> Vec<u8> {
    words.into_iter().flat_map(u16::to_le_bytes).collect()
}
fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Decode six frames of row-major 2×2 tiles. Returns an error unless 384 bytes.
pub fn decode_overworld_bitplanes(bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(bytes.len() == 384, "six 16x16 frames require 384 bytes");
    let mut pixels = vec![0; PIXELS * FRAMES];
    for frame in 0..6 {
        for ty in 0..2 {
            for tx in 0..2 {
                for y in 0..8 {
                    let offset = frame * 64 + (ty * 2 + tx) * 16 + y * 2;
                    for x in 0..8 {
                        pixels[frame * PIXELS + (ty * 8 + y) * 16 + tx * 8 + x] =
                            ((bytes[offset] >> (7 - x)) & 1)
                                | (((bytes[offset + 1] >> (7 - x)) & 1) << 1);
                    }
                }
            }
        }
    }
    Ok(pixels)
}

/// Decode a four-cell, transparent front walking strip for a web thumbnail.
///
/// Cells use idle, step, idle and mirrored step from the authored six-pose bank.
/// Returns an error for an invalid bank, palette, opaque border or static gait.
pub fn walking_thumbnail(bank: &[u8], palette: [u16; 4]) -> Result<Vec<u8>> {
    let indices = decode_overworld_bitplanes(bank)?;
    ensure!(
        palette.iter().all(|word| *word < 0x8000)
            && palette[3] == 0
            && palette[1..].iter().collect::<BTreeSet<_>>().len() == 3,
        "thumbnail requires three distinct RGB555 inks ending in black"
    );
    for frame in indices.as_chunks::<PIXELS>().0 {
        ensure!(
            (0..SIZE).all(|i| frame[i] == 0
                && frame[(SIZE - 1) * SIZE + i] == 0
                && frame[i * SIZE] == 0
                && frame[i * SIZE + SIZE - 1] == 0),
            "thumbnail bank has an opaque border"
        );
    }
    ensure!(
        indices[..PIXELS] != indices[3 * PIXELS..4 * PIXELS],
        "static front gait"
    );
    let mut strip = vec![0; SIZE * 4 * SIZE];
    for (cell, source) in [0, 3, 0, 3].into_iter().enumerate() {
        for y in 0..SIZE {
            for x in 0..SIZE {
                let source_x = if cell == 3 { SIZE - 1 - x } else { x };
                strip[y * SIZE * 4 + cell * SIZE + x] =
                    indices[source * PIXELS + y * SIZE + source_x];
            }
        }
    }
    png_rgba(SIZE * 4, SIZE, &rgba_pixels(&strip, &palette.map(rgb555)))
}

fn rgba_pixels(indices: &[u8], palette: &[[u8; 3]; 4]) -> Vec<u8> {
    indices
        .iter()
        .flat_map(|&ink| {
            let [r, g, b] = palette[usize::from(ink)];
            [r, g, b, if ink == 0 { 0 } else { 255 }]
        })
        .collect()
}
fn horizontal_rgba(bank: &[u8], palette: &[[u8; 3]; 4]) -> Vec<u8> {
    let mut result = vec![0; 96 * 16 * 4];
    for frame in 0..6 {
        for y in 0..16 {
            for x in 0..16 {
                let ink = bank[frame * PIXELS + y * 16 + x];
                let [r, g, b] = palette[usize::from(ink)];
                let offset = (y * 96 + frame * 16 + x) * 4;
                result[offset..offset + 4].copy_from_slice(&[
                    r,
                    g,
                    b,
                    if ink == 0 { 0 } else { 255 },
                ]);
            }
        }
    }
    result
}
fn nearest_zoom(pixels: &[u8], width: usize, height: usize, zoom: usize) -> Vec<u8> {
    let mut result = Vec::with_capacity(pixels.len() * zoom * zoom);
    for y in 0..height * zoom {
        for x in 0..width * zoom {
            let offset = ((y / zoom) * width + x / zoom) * 4;
            result.extend_from_slice(&pixels[offset..offset + 4]);
        }
    }
    result
}
pub(crate) fn validate_indexed_png(bytes: &[u8], indices: &[u8]) -> Result<()> {
    let sheet = MinnesotaSheet::from_png(bytes)?;
    ensure!(
        (sheet.width, sheet.height) == (16, 96),
        "runtime PNG geometry mismatch"
    );
    for (index, &ink) in indices.iter().enumerate() {
        let x = index % 16;
        let y = index / 16;
        ensure!(
            sheet.pixel(x, y) == Some([[255; 3], [170; 3], [85; 3], [0; 3]][usize::from(ink)])
                && sheet.alpha(x, y) == Some(if ink == 0 { 0 } else { 255 }),
            "indexed PNG disagrees with literal OBJ ink{ink} at{x},{y}"
        );
    }
    Ok(())
}
fn png_rgba(width: usize, height: usize, pixels: &[u8]) -> Result<Vec<u8>> {
    ensure!(pixels.len() == width * height * 4, "RGBA geometry mismatch");
    let mut raw = Vec::with_capacity(height * (width * 4 + 1));
    for row in pixels.chunks_exact(width * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&raw)?;
    let compressed = encoder.finish()?;
    let mut output = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend(u32::try_from(width)?.to_be_bytes());
    header.extend(u32::try_from(height)?.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    for (kind, data) in [
        (b"IHDR", header.as_slice()),
        (b"IDAT", compressed.as_slice()),
        (b"IEND", &[]),
    ] {
        output.extend(u32::try_from(data.len())?.to_be_bytes());
        output.extend(kind);
        output.extend(data);
        let mut crc = Crc::new();
        crc.update(kind);
        crc.update(data);
        output.extend(crc.sum().to_be_bytes());
    }
    Ok(output)
}

#[cfg(test)]
#[path = "minnesota_overworld_sprites_tests.rs"]
mod tests;
