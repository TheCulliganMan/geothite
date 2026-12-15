//! Paint the new rooms using the pack's native two-bit glyphs.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::BANK;
use crate::northstar_echoes_art::{self, Sheet};
use crate::{CompiledGamePack, minnesota_pokemon_pixel_art};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Artwork {
    inks: BTreeMap<String, [[u8; 3]; 3]>,
    glyphs: BTreeMap<String, [String; 8]>,
    sheets: BTreeMap<String, BTreeMap<String, Block>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    from: String,
    rows: [String; 4],
}

impl Artwork {
    pub(super) fn read(root: &Path) -> Result<Self> {
        let path = root.join("revisions/beacon-v01/headquarters.json");
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    pub(super) fn install(&self, pack: &mut CompiledGamePack, id: &str, bank: &str) -> Result<()> {
        let room = pack
            .data
            .maps
            .get(id)
            .with_context(|| format!("missing {id}"))?;
        ensure!(
            room.attributes.tileset_name == bank,
            "unexpected sheet in {id}"
        );
        let mut sheet = Sheet::for_additions(pack, room)?;
        if bank == BANK {
            sheet.retain_drawings(pack, bank)?;
        }
        let mut allocated = BTreeMap::new();
        for (address, block) in self
            .sheets
            .get(bank)
            .context("missing headquarters sheet")?
        {
            let next = u16::from_str_radix(address, 16)?;
            let from = u16::from_str_radix(&block.from, 16)?;
            let mut drawing = sheet.drawing(from)?;
            for (y, row) in block.rows.iter().enumerate() {
                let cells = row.split_ascii_whitespace();
                ensure!(cells.clone().count() == 4, "{bank}/{address} row {y}");
                for (x, cell) in cells.enumerate() {
                    if cell == ".." {
                        continue;
                    }
                    let index = if let Some(&index) = allocated.get(cell) {
                        index
                    } else {
                        let index = self
                            .glyph(&mut sheet, cell)
                            .with_context(|| format!("{bank}/{address} {cell}"))?;
                        allocated.insert(cell, index);
                        index
                    };
                    drawing[4 * y + x] = index;
                }
            }
            sheet.set_variant(next, from, drawing)?;
        }
        northstar_echoes_art::write_sheet(pack, bank, sheet)
    }

    fn glyph(&self, sheet: &mut Sheet, cell: &str) -> Result<u8> {
        let (ink, tile) = cell.split_once('.').context("expected ink and glyph")?;
        let shades = *self.inks.get(ink).context("unknown ink")?;
        let mut pixels = [0; 64];
        for (y, line) in self
            .glyphs
            .get(tile)
            .context("unknown glyph")?
            .iter()
            .enumerate()
        {
            ensure!(
                line.len() == 8 && line.bytes().all(|b| matches!(b, b'0'..=b'3')),
                "expected eight two-bit pixels"
            );
            for (x, v) in line.bytes().enumerate() {
                pixels[y * 8 + x] = v - b'0';
            }
        }
        let bytes = minnesota_pokemon_pixel_art::bitplanes(&pixels, 8, 8);
        sheet.colored_glyph(bytes.as_slice().try_into()?, shades)
    }
}
