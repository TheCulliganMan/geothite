//! Supply the approved walking poses absent from older Minnesota packs.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use sha2::{Digest, Sha256};

// The pack compiler also consumes the per-frame bounds for its review images.
#[allow(dead_code)]
#[path = "../../crystal-assets/src/minnesota_overworld_sampling.rs"]
mod sampling;
#[path = "../../crystal-assets/src/minnesota_sheet_pixels.rs"]
mod sheet_pixels;
#[path = "../../crystal-assets/src/minnesota_bitplanes.rs"]
mod tiles;

use sampling::OverworldSpeciesSource;
use sheet_pixels::MinnesotaSheet;

#[derive(Deserialize)]
struct Registry {
    species: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    selected_manifest: FileRecord,
    runtime_files: Vec<FileRecord>,
}

#[derive(Deserialize)]
struct FileRecord {
    path: PathBuf,
    sha256: String,
}

#[derive(Deserialize)]
struct Manifest {
    species: Vec<OverworldSpeciesSource>,
}

fn read(path: &Path) -> Result<Vec<u8>> {
    println!("cargo:rerun-if-changed={}", path.display());
    fs::read(path).with_context(|| path.display().to_string())
}

fn walk(species: &OverworldSpeciesSource, folder: &Path) -> Result<Vec<u8>> {
    sampling::validate_species(species)?;
    let mut sources = BTreeMap::new();
    for frame in &species.frames {
        if sources.contains_key(&frame.source) {
            continue;
        }
        let png = read(&folder.join(&frame.source))?;
        let image = image::load_from_memory_with_format(&png, image::ImageFormat::Png)?
            .into_rgba8();
        let sheet = MinnesotaSheet::from_pixels(
            image.width() as usize,
            image.height() as usize,
            4,
            image.as_raw(),
        );
        sources.insert(frame.source.clone(), sheet);
    }
    let sampled = sampling::sample_species(species, &sources)?;
    Ok(tiles::bitplanes(
        &sampled.pixels,
        sampling::SIZE,
        sampling::SIZE * sampling::FRAMES,
    ))
}

pub(super) fn compile(root: &Path, out: &Path) -> Result<()> {
    for file in ["bitplanes", "overworld_features", "overworld_sampling", "sheet_pixels"] {
        println!("cargo:rerun-if-changed=../crystal-assets/src/minnesota_{file}.rs");
    }
    let pokemon = root.join("planning/minnesota/pokemon");
    let registry: Registry =
        serde_json::from_slice(&read(&pokemon.join("overworld/20261027-v1/accepted.json"))?)?;
    // The original menu drawings identify precisely the species that shipped
    // without field poses. All other images stay in the external pack.
    let icons = String::from_utf8(read(&pokemon.join("sprites/northstar-v01/party-icons.txt"))?)?;
    let mut missing = icons
        .replace("\r\n", "\n")
        .split("\n\n")
        .filter_map(|block| block.lines().next())
        .map(str::to_ascii_lowercase)
        .collect::<BTreeSet<_>>();
    let mut standard = String::from("fn standard_bank(token: &str) -> Option<u64> {\nmatch token {\n");
    let mut extra = String::from(
        "fn extra_bank(token: &str) -> Option<(&'static [u8], [u16; 4], [u16; 4])> {\nmatch token {\n",
    );
    for entry in registry.species {
        let token = entry.name.to_ascii_lowercase();
        let bank = entry
            .runtime_files
            .iter()
            .find(|file| file.path.ends_with("overworld.2bpp"))
            .with_context(|| format!("approved walking bank for {token}"))?;
        let prefix = bank.sha256.get(..16).context("missing SHA256 prefix")?;
        let fingerprint = u64::from_str_radix(prefix, 16)?;
        writeln!(standard, "{token:?} => Some({fingerprint}),")?;
        if !missing.remove(&token) {
            continue;
        }
        let path = root.join(entry.selected_manifest.path);
        let manifest: Manifest = serde_json::from_slice(&read(&path)?)?;
        let species = manifest
            .species
            .iter()
            .find(|s| s.runtime_token.eq_ignore_ascii_case(&token))
            .with_context(|| format!("walking manifest for {token}"))?;
        let folder = path.parent().context("walking sheet directory")?;
        let pixels = walk(species, folder).with_context(|| format!("sample {token}"))?;
        ensure!(
            format!("{:x}", Sha256::digest(&pixels)) == bank.sha256,
            "walking poses differ from the approved sheet for {token}"
        );
        writeln!(
            extra,
            "{token:?} => Some((&{pixels:?}, {:?}, {:?})),",
            species.palette_rgb555, species.shiny_palette_rgb555
        )?;
    }
    ensure!(missing.is_empty(), "missing walking poses for {missing:?}");
    for function in [&mut standard, &mut extra] {
        function.push_str("_ => None,\n}\n}\n");
    }
    standard.push_str(&extra);
    fs::write(out.join("party_walkers.rs"), standard)?;
    Ok(())
}
