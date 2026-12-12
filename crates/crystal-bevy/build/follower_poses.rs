//! Convert the selected Minnesota cutouts directly to follower-sized ink maps.
//! Only the six cropped index planes reach the client. Live pack palettes
//! supply both normal and shiny colors; NPCs and menu icons keep their banks.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use image::{GrayImage, RgbaImage};
use serde::Deserialize;

const SIZE: usize = 48;
const POSES: [&str; 6] = [
    "down_idle",
    "up_idle",
    "left_idle",
    "down_step",
    "up_step",
    "left_step",
];

#[derive(Deserialize)]
struct Registry {
    species: Vec<Selection>,
    superseded_species: Vec<Selection>,
}

#[derive(Deserialize)]
struct Selection {
    name: String,
    selected_manifest: ManifestPath,
    runtime_files: Vec<RuntimeFile>,
}

#[derive(Deserialize)]
struct RuntimeFile {
    path: PathBuf,
    sha256: String,
}

impl Selection {
    fn bank_hash(&self) -> Result<&str> {
        self.runtime_files
            .iter()
            .find(|file| file.path.ends_with("overworld.2bpp"))
            .map(|file| file.sha256.as_str())
            .with_context(|| format!("missing native bank for {}", self.name))
    }
}

#[derive(Deserialize)]
struct ManifestPath {
    path: PathBuf,
}

#[derive(Deserialize)]
struct Manifest {
    species: Vec<Species>,
}

#[derive(Deserialize)]
struct Species {
    runtime_token: String,
    palette_rgb555: [u16; 4],
    fit: Option<[usize; 2]>,
    alpha_threshold: Option<u8>,
    frames: [Frame; 6],
}

#[derive(Deserialize)]
struct Frame {
    source: String,
    pose: String,
    crop: [usize; 4],
}

fn input(path: &Path) -> Result<Vec<u8>> {
    println!("cargo:rerun-if-changed={}", path.display());
    fs::read(path).with_context(|| format!("read {}", path.display()))
}

pub(super) fn compile(root: &Path, out: &Path) -> Result<()> {
    let art = root.join("planning/minnesota/pokemon/overworld/20261027-v1");
    let registry: Registry = serde_json::from_slice(&input(&art.join("accepted.json"))?)?;
    let mut replacements: BTreeMap<String, Species> =
        serde_json::from_slice(&input(&art.join("follower-crops.json"))?)?;
    let mut index = BTreeMap::new();
    for entry in &registry.species {
        let token = entry.name.to_ascii_uppercase();
        ensure!(
            token.bytes().all(|b| b.is_ascii_alphanumeric()),
            "invalid follower name"
        );
        let path = root.join(&entry.selected_manifest.path);
        let species = if let Some(source) = replacements.remove(&token) {
            source
        } else {
            let manifest: Manifest = serde_json::from_slice(&input(&path)?)?;
            manifest
                .species
                .into_iter()
                .find(|s| s.runtime_token == token)
                .with_context(|| format!("missing {token} in {}", path.display()))?
        };
        ensure!(
            species.runtime_token == token,
            "unexpected species for {token}"
        );
        let dir = path.parent().context("missing cutout directory")?;
        let poses = rasterize(&species, dir).with_context(|| format!("drawing {token}"))?;
        // Previously accepted walking banks are still installed in some
        // releases. Only the active roster supplies names and source poses.
        let mut banks = vec![entry.bank_hash()?];
        for previous in &registry.superseded_species {
            if previous.name == entry.name {
                banks.push(previous.bank_hash()?);
            }
        }
        let file = format!("follower-{token}.png");
        poses.save(out.join(&file))?;
        ensure!(
            index.insert(token, (banks, file)).is_none(),
            "duplicate follower"
        );
    }
    ensure!(replacements.is_empty(), "unused follower crop");
    let mut source = String::from("&[\n");
    for (name, (banks, file)) in index {
        source.push_str(&format!(
            "    ({name:?}, &{banks:?}, include_bytes!({file:?}) as &[u8]),\n"
        ));
    }
    source.push_str("]\n");
    fs::write(out.join("follower_poses.rs"), source)?;
    Ok(())
}

fn rasterize(species: &Species, dir: &Path) -> Result<GrayImage> {
    let mut sheets = BTreeMap::new();
    let alpha = species.alpha_threshold.unwrap_or(128);
    let mut bounds = [usize::MAX, usize::MAX, 0, 0];
    for (frame, expected) in species.frames.iter().zip(POSES) {
        ensure!(frame.pose == expected, "unexpected pose {}", frame.pose);
        let sheet = match sheets.entry(&frame.source) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let bytes = input(&dir.join(&frame.source))?;
                entry.insert(
                    image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)?
                        .into_rgba8(),
                )
            }
        };
        let [x, y, w, h] = frame.crop;
        let width = sheet.width() as usize;
        ensure!(
            x + w <= width && y + h <= sheet.height() as usize,
            "crop outside sheet"
        );
        for row in 0..h {
            let start = ((row + y) * width + x) * 4;
            let pixels = &sheet.as_raw()[start..start + 4 * w];
            let row_pixels = pixels.as_chunks::<4>().0;
            let visible = |pixel: &[u8; 4]| pixel[3] >= alpha;
            if let Some(left) = row_pixels.iter().position(visible) {
                let right = row_pixels.iter().rposition(visible).expect("visible row") + 1;
                bounds[0] = bounds[0].min(left);
                bounds[1] = bounds[1].min(row);
                bounds[2] = bounds[2].max(right);
                bounds[3] = bounds[3].max(row + 1);
            }
        }
    }
    let [left, top, right, bottom] = bounds;
    ensure!(right > left && bottom > top, "no visible source");
    let (w, h) = (right - left, bottom - top);
    // Scale once for all six views. A raised paw or tilted head should never
    // make the whole animal grow. Reserve three pixels below its resting line.
    let [fit_x, fit_y] = species.fit.unwrap_or([14, 14]);
    let scale = (3. * fit_x as f32 / w as f32).min(3. * fit_y as f32 / h as f32);
    let (width, height) = (
        (w as f32 * scale).round() as usize,
        (h as f32 * scale).round() as usize,
    );
    ensure!(
        width > 0 && height > 0 && width <= 44 && height <= 44,
        "invalid fit"
    );
    let colors = species
        .palette_rgb555
        .map(|word| [0, 5, 10].map(|shift| i32::from((word >> shift) & 31u16) * 255 / 31));
    let mut result = GrayImage::new(SIZE as u32, (6 * SIZE) as u32);
    let pixels = result.as_mut();
    for (i, frame) in species.frames.iter().enumerate() {
        let sheet = &sheets[&frame.source];
        let [x0, y0, sw, sh] = frame.crop;
        ensure!(right <= sw && bottom <= sh, "unequal crop windows");
        let pose = &mut pixels[i * SIZE * SIZE..(i + 1) * SIZE * SIZE];
        for y in 0..height {
            for x in 0..width {
                let samples = |cell: usize, extent: usize, size: usize| {
                    [1, 3, 5, 7].map(|offset| ((cell * 8 + offset) * extent) / (8 * size))
                };
                let xs = samples(x, w, width).map(|j| x0 + left + j);
                let ys = samples(y, h, height).map(|j| y0 + top + j);
                pose[y * SIZE + (SIZE - width) / 2 + x] = sample(sheet, xs, ys, alpha, &colors);
            }
        }
        let last = pose
            .as_chunks::<SIZE>()
            .0
            .iter()
            .rposition(|row| row.iter().any(|&i| i != 0))
            .context("empty pose")?;
        pose.rotate_right((44 - last) * SIZE);
    }
    let frames = pixels.as_chunks::<{ SIZE * SIZE }>().0;
    ensure!(
        (0..3).all(|i| frames[i] != frames[i + 3]),
        "indistinguishable idle and step"
    );
    Ok(result)
}

fn sample(
    sheet: &RgbaImage,
    xs: [usize; 4],
    ys: [usize; 4],
    alpha: u8,
    colors: &[[i32; 3]; 4],
) -> u8 {
    let mut votes = [0; 4];
    for y in ys {
        for x in xs {
            let pixel = sheet.get_pixel(x as u32, y as u32);
            if pixel[3] < alpha {
                votes[0] += 1;
                continue;
            }
            let ink = (1..=3)
                .min_by_key(|&ink| {
                    let [r, g, b] = colors[ink];
                    (i32::from(pixel[0]) - r).pow(2)
                        + (i32::from(pixel[1]) - g).pow(2)
                        + (i32::from(pixel[2]) - b).pow(2)
                })
                .expect("three visible inks");
            votes[ink] += 1;
        }
    }
    // Preserve dark eyes and thin contours even when split across two cells.
    if votes[0] > 9 {
        0
    } else if votes[3] >= 6 {
        3
    } else if votes[1] >= votes[2] {
        1
    } else {
        2
    }
}
