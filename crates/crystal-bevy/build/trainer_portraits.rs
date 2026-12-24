//! Identify the original walking sheets and prepare Tamarack's test references.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use image::RgbaImage;
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[path = "../../crystal-assets/build/cast_sources.rs"]
mod cast_sources;

#[derive(Deserialize)]
struct Drawing {
    id: String,
    #[serde(default)]
    battle_rows: Vec<String>,
    #[serde(default)]
    overworld_frames: Vec<Pose>,
    #[serde(default)]
    palette_rgb555: [u16; 4],
    #[serde(default)]
    palette: Vec<String>,
}

#[derive(Deserialize)]
struct Pose {
    pose: String,
    rows: Vec<String>,
}

#[derive(Clone, Copy)]
enum Bank {
    Portrait,
    Field,
}

impl Drawing {
    fn pixels(&self, colors: &[[u8; 4]], bank: Bank) -> Result<RgbaImage> {
        let (width, height, rows) = match bank {
            Bank::Portrait => (56, 56, self.battle_rows.iter().collect::<Vec<_>>()),
            Bank::Field => (16, 96, self.field_rows()?),
        };
        ensure!(rows.len() == height, "invalid height for {}", self.id);
        let mut pixels = Vec::with_capacity(width * height * 4);
        for row in rows {
            ensure!(row.len() == width, "invalid width for {}", self.id);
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
        RgbaImage::from_raw(width as u32, height as u32, pixels)
            .context("invalid sprite dimensions")
    }

    fn field_rows(&self) -> Result<Vec<&String>> {
        let poses = [
            "down_idle",
            "up_idle",
            "left_idle",
            "down_step",
            "up_step",
            "left_step",
        ];
        ensure!(
            self.overworld_frames.len() == poses.len(),
            "incomplete walking sheet"
        );
        let mut rows = Vec::with_capacity(96);
        for (frame, pose) in self.overworld_frames.iter().zip(poses) {
            ensure!(
                frame.pose == pose && frame.rows.len() == 16,
                "expected {pose} pose"
            );
            rows.extend(&frame.rows);
        }
        Ok(rows)
    }

    fn field_fingerprint(&self) -> Result<[u8; 32]> {
        let palette = cast_sources::palette_rgba(self.palette_rgb555);
        let mut hash = Sha256::new();
        for color in palette {
            hash.update(&color[..3]);
        }
        // The original walking bank is grayscale with transparent white
        // surroundings. Its palette is applied separately by the renderer.
        let inks = [
            [255, 255, 255, 0],
            [170, 170, 170, 255],
            [85, 85, 85, 255],
            [0, 0, 0, 255],
        ];
        hash.update(self.pixels(&inks, Bank::Field)?.as_raw());
        Ok(hash.finalize().into())
    }

    fn color_sprite(&self, bank: Bank) -> Result<RgbaImage> {
        let mut colors = vec![[0; 4]];
        for color in self.palette.iter().skip(1) {
            let hex = color.strip_prefix('#').context("expected #RRGGBB")?;
            let [_, r, g, b] = u32::from_str_radix(hex, 16)?.to_be_bytes();
            colors.push([r, g, b, 255]);
        }
        self.pixels(&colors, bank)
    }
}

pub(super) fn compile(root: &Path, out: &Path) -> Result<()> {
    println!("cargo:rerun-if-changed=../crystal-assets/build/cast_sources.rs");
    let npcs = root.join("planning/minnesota/npcs");
    let mut sheets = BTreeMap::new();
    for path in cast_sources::originals(root)? {
        let mut old: Drawing = cast_sources::read(&path)?;
        // Current ships Casey's original walking poses separately from
        // the champion portrait that supplies their palette.
        if old.id == "mn_portrait_champion" {
            old.overworld_frames =
                cast_sources::read(&path.with_file_name("field-pixels-v1.json"))?;
        }
        let id = old
            .id
            .replace("mn_city_cyclist_", "mn_portrait_city_cyclist_");
        // Only fingerprints of the original walking sheets are needed to
        // distinguish a stock character from a pack author's replacement.
        let indexed: Drawing =
            cast_sources::read(&npcs.join(format!("northstar-v01/cast/{id}.json")))?;
        let field: Drawing =
            cast_sources::read(&npcs.join(format!("northstar-v02/field/{id}.json")))?;
        ensure!(
            field.id == id && indexed.id == id,
            "unexpected field sprite for {id}"
        );
        let color = field.color_sprite(Bank::Field)?;
        if old.id == "mn_prof_tamarack" {
            // The shared Tamarack matcher refreshes her two hand-drawn
            // sheets directly. Both PNGs are references for compositor tests.
            let art: Drawing =
                cast_sources::read(&npcs.join(format!("northstar-v02/portraits/{id}.json")))?;
            ensure!(art.id == id, "unexpected portrait for {id}");
            art.color_sprite(Bank::Portrait)?
                .save(out.join(format!("trainer-{id}.png")))?;
            color.save(out.join(format!("field-{id}.png")))?;
            continue;
        }
        let mut hashes = vec![
            indexed.field_fingerprint()?,
            Sha256::digest(color.as_raw()).into(),
        ];
        if !old.overworld_frames.is_empty() {
            hashes.push(old.field_fingerprint()?);
        }
        let stem = old.id.replace("mn_portrait_champion", "mn_casey");
        sheets.insert(stem, hashes);
    }
    let friend: Drawing =
        cast_sources::read(&npcs.join(
            "regional-trainers-v01/field-repairs/11-trail-photographer/native-pixels-v2.json",
        ))?;
    let mut inks = cast_sources::palette_rgba(friend.palette_rgb555);
    inks[0] = [0; 4];
    let pixels = friend.pixels(&inks, Bank::Field)?;
    sheets.insert(friend.id, vec![Sha256::digest(pixels.as_raw()).into()]);
    // The cabin guest's original six poses are installed at load time.
    let mut cabin: serde_json::Value = cast_sources::read(
        &root.join("planning/minnesota/revisions/ryans-cabin-timber-v01/residents.json"),
    )?;
    let guest = &mut cabin["adena"];
    guest["id"] = "mn_cabin_adena".into();
    guest["overworld_frames"] = guest["frames"].take();
    let adena: Drawing = serde_json::from_value(guest.take())?;
    sheets.insert(adena.id.clone(), vec![adena.field_fingerprint()?]);
    let mut source = String::from("&[\n");
    for (id, hashes) in sheets {
        source.push_str(&format!("({id:?}, &{hashes:?}),\n"));
    }
    source.push_str("]\n");
    fs::write(out.join("walking_sheets.rs"), source)?;
    Ok(())
}
