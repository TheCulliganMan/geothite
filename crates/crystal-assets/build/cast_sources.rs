//! The portrait and walking-sheet builders follow the same cast manifest.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Deserialize)]
struct Selection {
    source: PathBuf,
}

#[derive(Deserialize)]
struct Cast {
    entries: Vec<Selection>,
}

pub(super) fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    println!("cargo:rerun-if-changed={}", path.display());
    serde_json::from_slice(&fs::read(path)?).with_context(|| path.display().to_string())
}

pub(super) fn originals(root: &Path) -> Result<impl Iterator<Item = PathBuf>> {
    let npcs = root.join("planning/minnesota/npcs");
    let cast: Cast = read(&npcs.join("portrait-cast-v01/cast-v1.json"))?;
    let cyclists = [
        "01-commuter/native-pixels-v2.json",
        "02-city-rider/native-pixels-v1.json",
    ];
    Ok(cast
        .entries
        .into_iter()
        .map(move |entry| root.join(entry.source))
        .chain(cyclists.map(|path| npcs.join("city-cyclists-v01").join(path))))
}

pub(super) fn palette_rgba(words: [u16; 4]) -> [[u8; 4]; 4] {
    words.map(|word| {
        let [r, g, b] = [0, 5, 10].map(|shift| {
            let c = ((word >> shift) & 31) as u8;
            (c << 3) | (c >> 2)
        });
        [r, g, b, 255]
    })
}
