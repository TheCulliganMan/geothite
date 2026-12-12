//! Private metalwork, gauges and deck markings for the Boundary pump room.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::northstar_echoes_art::Sheet;
use crate::{CompiledGamePack, MapModule, northstar_cave_overhaul, northstar_echoes_art};

const ATLAS: &str = include_str!("../../../planning/minnesota/lairs/intake-workshop.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workshop {
    colors: BTreeMap<String, [[u8; 3]; 3]>,
    tiles: BTreeMap<String, [String; 16]>,
    drawings: BTreeMap<String, String>,
    plan: [String; 12],
}

fn encode(rows: &[String; 16], part: usize) -> Result<[u8; 16]> {
    let mut bytes = [0; 16];
    for y in 0..8 {
        let row = rows[part / 2 * 8 + y].as_bytes();
        ensure!(row.len() == 16, "intake tile width");
        for x in 0..8 {
            let pixel = row[part % 2 * 8 + x];
            ensure!(matches!(pixel, b'0'..=b'3'), "intake shade");
            bytes[y * 2] |= (pixel & 1) << (7 - x);
            bytes[y * 2 + 1] |= ((pixel >> 1) & 1) << (7 - x);
        }
    }
    Ok(bytes)
}

impl Workshop {
    fn draw(&self, sheet: &mut Sheet) -> Result<()> {
        let mut glyphs = BTreeMap::new();
        for (key, recipe) in &self.drawings {
            let id = u16::from_str_radix(key, 16)?;
            let mut block = [0; 16];
            let cells = recipe.split_ascii_whitespace().collect::<Vec<_>>();
            ensure!(cells.len() == 4, "four quarters required for {key}");
            for (q, cell) in cells.into_iter().enumerate() {
                let (name, color) = cell.split_once(':').context("intake ink")?;
                let rows = self
                    .tiles
                    .get(name)
                    .with_context(|| format!("missing tile {name}"))?;
                let shades = *self.colors.get(color).context("intake palette")?;
                for part in 0..4 {
                    let pixels = encode(rows, part).with_context(|| format!("tile {name}"))?;
                    let index = q / 2 * 8 + q % 2 * 2 + part / 2 * 4 + part % 2;
                    block[index] = match glyphs.entry((pixels, shades)) {
                        std::collections::btree_map::Entry::Occupied(entry) => *entry.get(),
                        std::collections::btree_map::Entry::Vacant(entry) => {
                            *entry.insert(sheet.colored_glyph(pixels, shades)?)
                        }
                    };
                }
            }
            let original = match id {
                0x02 | 0x04 | 0x07 | 0x12 | 0x13 | 0x17 | 0x19 | 0x44 | 0x45 => id,
                0x4d..=0x4f => 0x16,
                0x47..=0xff => 0x07,
                _ => anyhow::bail!("reserved intake drawing {key}"),
            };
            sheet.set_variant(id, original, block)?;
        }
        Ok(())
    }
}

pub(super) fn install(pack: &mut CompiledGamePack, room: &mut MapModule) -> Result<()> {
    ensure!(
        room.attributes.tileset_name == "mn_verdigrim_intake"
            && (room.attributes.width, room.attributes.height) == (16, 12),
        "unexpected intake plan"
    );
    let art: Workshop = serde_json::from_str(ATLAS)?;
    let mut sheet = Sheet::private_room(pack, room)?;
    art.draw(&mut sheet)?;
    let tileset = &room.attributes.tileset_name;
    northstar_echoes_art::write_sheet(pack, tileset, sheet)?;
    let permissions = &pack.data.tilesets[tileset].collision;
    for (y, row) in art.plan.iter().enumerate() {
        let mut ids = row.split_ascii_whitespace();
        for x in 0..16 {
            let cell = &mut room.blocks[y * 16 + x];
            let key = ids.next().context("short intake row")?;
            let next = u16::from_str_radix(key, 16)?;
            let source = match next {
                0x4d..=0x4f => 0x16,
                0x47.. => 0x07,
                _ => next,
            };
            ensure!(
                source == *cell
                    && permissions.get(key) == Some(&permissions[&format!("{source:02x}")]),
                "changed intake permission or fixture at ({x},{y})"
            );
            *cell = next;
        }
        ensure!(ids.next().is_none(), "long intake row");
    }
    northstar_cave_overhaul::validate_native_art(pack, room)
}
