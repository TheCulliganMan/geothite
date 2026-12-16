//! Shared six-pose sampling for pack authoring and graphical client builds.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use super::MinnesotaSheet;

#[path = "minnesota_overworld_features.rs"]
mod features;

pub(super) const SIZE: usize = 16;
pub(super) const FRAMES: usize = 6;
pub(super) const PIXELS: usize = SIZE * SIZE;

/// Stored native order. Right-facing pictures use the exact mirror of left.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OverworldPose {
    DownIdle,
    UpIdle,
    LeftIdle,
    DownStep,
    UpStep,
    LeftStep,
}

pub(super) const POSES: [OverworldPose; FRAMES] = [
    OverworldPose::DownIdle,
    OverworldPose::UpIdle,
    OverworldPose::LeftIdle,
    OverworldPose::DownStep,
    OverworldPose::UpStep,
    OverworldPose::LeftStep,
];

/// Interior sampling policy. Neither policy invents a contour or fills holes.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OverworldSampling {
    #[default]
    AreaVote,
    SourceCenter,
    /// Preserve enclosed source-black details that fall between native centers.
    /// Transparent pixels and exterior outlines retain point sampling.
    FeaturePreserving,
}

/// One explicitly isolated source window; all six windows share dimensions.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OverworldFrameSource {
    pub pose: OverworldPose,
    pub source: String,
    pub crop: [usize; 4],
}

fn default_fit() -> [usize; 2] {
    [14, 14]
}
fn default_alpha() -> u8 {
    128
}
fn default_coverage() -> u8 {
    16
}
fn default_black() -> u8 {
    32
}
fn default_interior_coverage() -> u8 {
    60
}

/// Independent palettes and one common native fit for a species' six poses.
/// Palette slot zero is unused OBJ ink; visible slots 1..=3 must be distinct.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OverworldSpeciesSource {
    pub species_id: String,
    pub runtime_token: String,
    pub palette_rgb555: [u16; 4],
    pub shiny_palette_rgb555: [u16; 4],
    #[serde(default = "default_fit")]
    pub fit: [usize; 2],
    #[serde(default = "default_alpha")]
    pub alpha_threshold: u8,
    #[serde(default)]
    pub sampling: OverworldSampling,
    #[serde(default = "default_coverage")]
    pub minimum_foreground_samples: u8,
    #[serde(default = "default_black")]
    pub black_priority_samples: u8,
    /// Optional source-backed black detail priority, restricted to opaque interiors.
    #[serde(default)]
    pub interior_black_samples: Option<u8>,
    #[serde(default = "default_interior_coverage")]
    pub opaque_interior_minimum_samples: u8,
    pub frames: [OverworldFrameSource; FRAMES],
}

pub(super) fn validate_species(source: &OverworldSpeciesSource) -> Result<()> {
    ensure!(
        source.species_id.starts_with("MN_")
            && source.species_id.len() > 3
            && source.species_id[3..].bytes().all(|c| c.is_ascii_digit()),
        "invalid species ID"
    );
    ensure!(
        !source.runtime_token.is_empty()
            && source
                .runtime_token
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_'),
        "invalid runtime token"
    );
    for palette in [source.palette_rgb555, source.shiny_palette_rgb555] {
        ensure!(
            palette.iter().all(|&word| word < 0x8000)
                && palette[3] == 0
                && palette[1..].iter().collect::<BTreeSet<_>>().len() == 3,
            "palette requires 3 distinct visible RGB555 inks ending in black"
        );
    }
    ensure!(
        source.fit.iter().all(|value| (1..=14).contains(value)),
        "fit must preserve a 1px transparent border"
    );
    ensure!(
        source.alpha_threshold > 0
            && (1..=64).contains(&source.minimum_foreground_samples)
            && (1..=64).contains(&source.black_priority_samples)
            && source
                .interior_black_samples
                .is_none_or(|count| (1..=64).contains(&count))
            && (1..=64).contains(&source.opaque_interior_minimum_samples),
        "invalid alpha/sample thresholds"
    );
    for (frame, pose) in source.frames.iter().zip(POSES) {
        ensure!(frame.pose == pose, "native six-pose order mismatch");
        ensure!(
            frame.crop[2..] == source.frames[0].crop[2..],
            "all poses need same-size source windows for shared scale"
        );
    }
    Ok(())
}

fn source_bounds(
    sheet: &MinnesotaSheet,
    frame: &OverworldFrameSource,
    threshold: u8,
) -> Result<[usize; 4]> {
    let [left, top, width, height] = frame.crop;
    let mut points = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if sheet
                .alpha(left + x, top + y)
                .expect("validated source crop")
                >= threshold
            {
                points.push((x, y));
            }
        }
    }
    ensure!(
        !points.is_empty(),
        "{:?}: empty foreground after alpha threshold",
        frame.pose
    );
    let x = points.iter().map(|p| p.0).min().expect("nonempty");
    let y = points.iter().map(|p| p.1).min().expect("nonempty");
    let right = points.iter().map(|p| p.0).max().expect("nonempty");
    let bottom = points.iter().map(|p| p.1).max().expect("nonempty");
    ensure!(
        x > 0 && y > 0 && right + 1 < width && bottom + 1 < height,
        "{:?}: source bounds [{x}, {y}, {}, {}] touch crop {}x{}; isolate complete art",
        frame.pose,
        right - x + 1,
        bottom - y + 1,
        width,
        height
    );
    Ok([x, y, right - x + 1, bottom - y + 1])
}

fn union_bounds(bounds: &[[usize; 4]]) -> [usize; 4] {
    let x = bounds.iter().map(|b| b[0]).min().expect("six poses");
    let y = bounds.iter().map(|b| b[1]).min().expect("six poses");
    let right = bounds.iter().map(|b| b[0] + b[2]).max().expect("six poses");
    let bottom = bounds.iter().map(|b| b[1] + b[3]).max().expect("six poses");
    [x, y, right - x, bottom - y]
}

pub(super) struct Transform {
    pub(super) bounds: [usize; 4],
    pub(super) size: [usize; 2],
    pub(super) origin: [usize; 2],
}
impl Transform {
    pub(super) fn new(bounds: [usize; 4], fit: [usize; 2]) -> Self {
        let [_, _, width, height] = bounds;
        let size = if width * fit[1] >= height * fit[0] {
            [fit[0], (height * fit[0] / width).max(1)]
        } else {
            [(width * fit[1] / height).max(1), fit[1]]
        };
        Self {
            bounds,
            size,
            origin: [(16 - size[0]) / 2, 15 - size[1]],
        }
    }
}

pub(super) fn sample_frame(
    sheet: &MinnesotaSheet,
    frame: &OverworldFrameSource,
    source: &OverworldSpeciesSource,
    t: &Transform,
    palette: &[[u8; 3]; 4],
) -> Vec<u8> {
    let mut output = vec![0; PIXELS];
    for y in 0..t.size[1] {
        for x in 0..t.size[0] {
            let mut counts = [0_u8; 4];
            let samples = if matches!(
                source.sampling,
                OverworldSampling::SourceCenter | OverworldSampling::FeaturePreserving
            ) {
                1
            } else {
                8
            };
            for sy in 0..samples {
                for sx in 0..samples {
                    let px = frame.crop[0]
                        + t.bounds[0]
                        + ((x * 2 * samples + 2 * sx + 1) * t.bounds[2]
                            / (t.size[0] * 2 * samples));
                    let py = frame.crop[1]
                        + t.bounds[1]
                        + ((y * 2 * samples + 2 * sy + 1) * t.bounds[3]
                            / (t.size[1] * 2 * samples));
                    if sheet.alpha(px, py).expect("validated transform") < source.alpha_threshold {
                        counts[0] += 1;
                        continue;
                    }
                    let rgb = sheet.pixel(px, py).expect("validated transform");
                    let ink = (1..=3)
                        .min_by_key(|&ink| {
                            rgb.iter()
                                .zip(palette[ink])
                                .map(|(&a, b)| {
                                    let delta = i32::from(a) - i32::from(b);
                                    delta * delta
                                })
                                .sum::<i32>()
                        })
                        .expect("three visible inks");
                    counts[ink] += 1;
                }
            }
            let ink = if samples == 1 {
                (0..=3).max_by_key(|&i| counts[i]).expect("four inks") as u8
            } else if 64 - counts[0] < source.minimum_foreground_samples {
                0
            } else if counts[3] >= source.black_priority_samples
                || source.interior_black_samples.is_some_and(|minimum| {
                    64 - counts[0] >= source.opaque_interior_minimum_samples && counts[3] >= minimum
                })
            {
                3
            } else {
                (1..=3).max_by_key(|&i| counts[i]).expect("three inks") as u8
            };
            output[(y + t.origin[1]) * 16 + x + t.origin[0]] = ink;
        }
    }
    if matches!(source.sampling, OverworldSampling::FeaturePreserving) {
        let protected = features::enclosed_black_coverage(sheet, frame, source, t, &output);
        for (ink, preserve) in output.iter_mut().zip(protected) {
            if preserve && *ink != 0 {
                *ink = 3;
            }
        }
    }
    output
}

pub(super) fn validate_frame(pixels: &[u8]) -> Result<()> {
    ensure!(
        pixels.len() == PIXELS && pixels.iter().all(|&ink| ink <= 3),
        "invalid native indices"
    );
    ensure!(
        pixels.contains(&3) && pixels.iter().any(|&ink| ink == 1 || ink == 2),
        "native art lost outline/interior colors"
    );
    for y in 0..16 {
        for x in 0..16 {
            if x == 0 || x == 15 || y == 0 || y == 15 {
                ensure!(pixels[y * 16 + x] == 0, "opaque native border");
            }
        }
    }
    Ok(())
}

pub(super) fn rgb555(word: u16) -> [u8; 3] {
    [0_u32, 5, 10].map(|shift| {
        let value = ((word >> shift) & 31_u16) as u8;
        (value << 3) | (value >> 2)
    })
}

pub(super) struct SampledWalk {
    pub(super) bounds: Vec<[usize; 4]>,
    pub(super) union: [usize; 4],
    pub(super) pixels: Vec<u8>,
}

pub(super) fn sample_species(
    species: &OverworldSpeciesSource,
    sources: &BTreeMap<String, MinnesotaSheet>,
) -> Result<SampledWalk> {
    let mut bounds = Vec::new();
    for frame in &species.frames {
        let sheet = &sources[&frame.source];
        let [x, y, width, height] = frame.crop;
        ensure!(
            width > 2
                && height > 2
                && x.checked_add(width)
                    .is_some_and(|right| right <= sheet.width)
                && y.checked_add(height)
                    .is_some_and(|bottom| bottom <= sheet.height),
            "{:?}: crop outside source",
            frame.pose
        );
        bounds.push(
            source_bounds(sheet, frame, species.alpha_threshold)
                .with_context(|| format!("{} {:?}", species.runtime_token, frame.pose))?,
        );
    }
    let union = union_bounds(&bounds);
    let transform = Transform::new(union, species.fit);
    let palette = species.palette_rgb555.map(rgb555);
    let mut bank = Vec::with_capacity(PIXELS * FRAMES);
    for frame in &species.frames {
        let sheet = &sources[&frame.source];
        let pixels = sample_frame(sheet, frame, species, &transform, &palette);
        validate_frame(&pixels)
            .with_context(|| format!("{} {:?}", species.runtime_token, frame.pose))?;
        bank.extend(pixels);
    }
    for direction in 0..3 {
        ensure!(
            bank[direction * PIXELS..(direction + 1) * PIXELS]
                != bank[(direction + 3) * PIXELS..(direction + 4) * PIXELS],
            "{} direction{direction}: idle and step became identical; revise source/crops",
            species.runtime_token
        );
    }
    Ok(SampledWalk {
        bounds,
        union,
        pixels: bank,
    })
}
