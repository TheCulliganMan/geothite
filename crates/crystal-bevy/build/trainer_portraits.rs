//! Match the original four-ink Minnesota drawings to their full-color revisions.
//! Only the revised art and a fingerprint of each predecessor reach the client.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use image::RgbaImage;
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
struct Selection {
    source: PathBuf,
}

#[derive(Deserialize)]
struct Cast {
    entries: Vec<Selection>,
}

#[derive(Deserialize)]
struct Drawing {
    id: String,
    battle_rows: Vec<String>,
    #[serde(default)]
    palette_rgb555: [u16; 4],
    #[serde(default)]
    palette: Vec<String>,
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    println!("cargo:rerun-if-changed={}", path.display());
    serde_json::from_slice(&fs::read(path)?).with_context(|| path.display().to_string())
}

impl Drawing {
    fn pixels(&self, colors: &[[u8; 4]]) -> Result<RgbaImage> {
        ensure!(
            self.battle_rows.len() == 56,
            "invalid height for {}",
            self.id
        );
        let mut pixels = Vec::with_capacity(56 * 56 * 4);
        for row in &self.battle_rows {
            ensure!(row.len() == 56, "invalid width for {}", self.id);
            for ink in row.bytes() {
                let index = match ink {
                    b'.' => 0,
                    b'1'..=b'9' => ink - b'0',
                    b'a'..=b'z' => ink - b'a' + 10,
                    _ => anyhow::bail!("invalid ink in {}", self.id),
                };
                pixels.extend_from_slice(colors.get(usize::from(index)).context("unknown ink")?);
            }
        }
        RgbaImage::from_raw(56, 56, pixels).context("invalid portrait dimensions")
    }

    fn fingerprint(&self) -> Result<[u8; 32]> {
        let palette = self.palette_rgb555.map(|word| {
            let [r, g, b] = [0, 5, 10].map(|shift| {
                let c = ((word >> shift) & 31) as u8;
                (c << 3) | (c >> 2)
            });
            [r, g, b, 255]
        });
        let mut hash = Sha256::new();
        for color in palette {
            hash.update(&color[..3]);
        }
        hash.update(self.pixels(&palette)?.as_raw());
        Ok(hash.finalize().into())
    }

    fn color_portrait(&self) -> Result<RgbaImage> {
        let mut colors = vec![[0; 4]];
        for color in self.palette.iter().skip(1) {
            let hex = color.strip_prefix('#').context("expected #RRGGBB")?;
            let [_, r, g, b] = u32::from_str_radix(hex, 16)?.to_be_bytes();
            colors.push([r, g, b, 255]);
        }
        self.pixels(&colors)
    }
}

pub(super) fn compile(root: &Path, out: &Path) -> Result<()> {
    let npcs = root.join("planning/minnesota/npcs");
    let cast: Cast = read(&npcs.join("portrait-cast-v01/cast-v1.json"))?;
    let cyclists = [
        "01-commuter/native-pixels-v2.json",
        "02-city-rider/native-pixels-v1.json",
    ];
    let paths = cast
        .entries
        .into_iter()
        .map(|entry| root.join(entry.source))
        .chain(cyclists.map(|path| npcs.join("city-cyclists-v01").join(path)));
    let mut index = BTreeMap::new();
    for path in paths {
        let old: Drawing = read(&path)?;
        // The professor is an opening portrait, never a battle opponent.
        if old.id == "mn_prof_tamarack" {
            continue;
        }
        let id = old
            .id
            .replace("mn_city_cyclist_", "mn_portrait_city_cyclist_");
        let art: Drawing = read(&npcs.join(format!("northstar-v02/portraits/{id}.json")))?;
        ensure!(art.id == id, "unexpected portrait for {id}");
        let file = format!("trainer-{id}.png");
        art.color_portrait()?.save(out.join(&file))?;
        let fingerprint = old.fingerprint()?;
        ensure!(
            index.insert(old.id, (fingerprint, file)).is_none(),
            "duplicate portrait"
        );
    }
    let mut source = String::from("&[\n");
    for (id, (hash, file)) in index {
        source.push_str(&format!(
            "({id:?}, {hash:?}, include_bytes!({file:?}) as &[u8]),\n"
        ));
    }
    source.push_str("]\n");
    fs::write(out.join("trainer_portraits.rs"), source)?;
    Ok(())
}
