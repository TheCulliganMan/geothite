//! Identify original Minnesota trainer portraits without shipping the old drawings.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use anyhow::{Result, ensure};
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[path = "build/cast_sources.rs"]
mod cast_sources;

#[derive(Deserialize)]
struct Portrait {
    id: String,
    palette_rgb555: [u16; 4],
    battle_rows: Vec<String>,
}

impl Portrait {
    fn fingerprint(&self) -> Result<[u8; 32]> {
        let palette = cast_sources::palette_rgba(self.palette_rgb555);
        let mut hash = Sha256::new();
        for color in palette {
            hash.update(&color[..3]);
        }
        ensure!(
            self.battle_rows.len() == 56,
            "invalid height for {}",
            self.id
        );
        for row in &self.battle_rows {
            ensure!(row.len() == 56, "invalid width for {}", self.id);
            for ink in row.bytes() {
                let index = match ink {
                    b'.' => 0,
                    b'1'..=b'3' => usize::from(ink - b'0'),
                    _ => anyhow::bail!("invalid ink in {}", self.id),
                };
                hash.update(palette[index]);
            }
        }
        Ok(hash.finalize().into())
    }
}

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/cast_sources.rs");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../..");
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let npcs = root.join("planning/minnesota/npcs");
    let mut portraits = BTreeMap::new();
    for path in cast_sources::originals(&root)? {
        let old: Portrait = cast_sources::read(&path)?;
        // Tamarack has her own revision history, including retired color sheets.
        if old.id == "mn_prof_tamarack" {
            continue;
        }
        let id = old
            .id
            .replace("mn_city_cyclist_", "mn_portrait_city_cyclist_");
        let indexed: Portrait =
            cast_sources::read(&npcs.join(format!("northstar-v01/cast/{id}.json")))?;
        ensure!(indexed.id == id, "unexpected portrait for {id}");
        let hashes = [old.fingerprint()?, indexed.fingerprint()?];
        ensure!(portraits.insert(id, hashes).is_none(), "duplicate portrait");
    }
    let mut source = String::from("&[\n");
    for (id, hashes) in portraits {
        let path = format!("/../../planning/minnesota/npcs/northstar-v02/portraits/{id}.json");
        source.push_str(&format!(
            "Revision {{ id: {id:?}, hashes: {hashes:?}, art: include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {path:?})) }},\n"
        ));
    }
    source.push_str("]\n");
    fs::write(out.join("trainer_portraits.rs"), source)?;
    Ok(())
}
