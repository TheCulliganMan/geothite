//! Pack the four glyphs of each distinct 16px furnishing together. Repeated
//! tiles share a slot, but their 32px blocks keep their native shape addresses.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt::Write;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::Plan;
use crate::{CompiledGamePack, native_tile_png};

const HOMES: &str = include_str!("../../../../planning/minnesota/revisions/rooms-v01/homes.json");
const SHOPS: &str =
    include_str!("../../../../planning/minnesota/landmarks/service-interiors/art.json");
const SERVICE: &str =
    include_str!("../../../../planning/minnesota/landmarks/service-interiors/service.pal");
const FITTINGS: &str =
    include_str!("../../../../planning/minnesota/revisions/everyday-v01/fittings.json");

#[derive(Deserialize)]
struct Homes {
    palettes: BTreeMap<String, [[u8; 12]; 8]>,
    tiles: BTreeMap<String, Tile>,
}

#[derive(Deserialize)]
struct Shops {
    motifs: BTreeMap<String, Tile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tile {
    inks: String,
    rows: [String; 16],
}

pub(super) struct Drawings {
    homes: Homes,
    shops: Shops,
    fittings: BTreeMap<String, Tile>,
}

impl Drawings {
    pub(super) fn load() -> Result<Self> {
        Ok(Self {
            homes: serde_json::from_str(HOMES)?,
            shops: serde_json::from_str(SHOPS)?,
            fittings: serde_json::from_str(FITTINGS)?,
        })
    }

    fn palette(&self, plan: &Plan) -> Result<String> {
        if plan.source == "mart" {
            ensure!(plan.palette == "service", "wrong counter palette");
            return Ok(SERVICE.replace("\r\n", "\n"));
        }
        let colors = self
            .homes
            .palettes
            .get(&plan.palette)
            .context("missing room palette")?;
        let mut palette = String::new();
        for row in colors {
            ensure!(
                row.iter().all(|&channel| channel < 32),
                "invalid RGB555 color"
            );
            let values: Vec<_> = row.iter().map(u8::to_string).collect();
            writeln!(palette, "RGB {}", values.join(", "))?;
        }
        Ok(palette)
    }

    fn paint(&self, plan: &Plan, count: usize) -> Result<Sheet> {
        let service = plan.source == "mart";
        let tiles = if service {
            &self.shops.motifs
        } else {
            &self.homes.tiles
        };
        let mut sheet = Sheet {
            pixels: vec![0; 4096],
            inks: vec![0; 256],
            layout: vec![0; count * 16],
        };
        let mut addresses = BTreeMap::new();
        for (key, cells) in &plan.paint {
            let block = usize::from(u8::from_str_radix(key, 16)?);
            ensure!(block < count, "invalid {} block {key}", plan.source);
            for (q, name) in cells.iter().enumerate() {
                let next = addresses.len() * 4;
                let id = match addresses.entry(name) {
                    Entry::Occupied(slot) => *slot.get(),
                    Entry::Vacant(slot) => {
                        let tile = self
                            .fittings
                            .get(name)
                            .or_else(|| tiles.get(name))
                            .with_context(|| format!("unknown furnishing {name}"))?;
                        let first = u8::try_from(next).context("room exceeds 256 glyphs")?;
                        sheet
                            .draw(tile, first, service && self.fittings.contains_key(name))
                            .with_context(|| format!("drawing {name}"))?;
                        *slot.insert(first)
                    }
                };
                for part in 0_u8..4 {
                    let offset = q / 2 * 8 + q % 2 * 2 + usize::from(part / 2 * 4 + part % 2);
                    sheet.layout[block * 16 + offset] = id + part;
                }
            }
        }
        Ok(sheet)
    }

    pub(super) fn install(
        &self,
        pack: &mut CompiledGamePack,
        plan: &Plan,
        bank: &str,
    ) -> Result<()> {
        let mut definition = pack
            .data
            .tilesets
            .get(&plan.source)
            .context("source bank")?
            .clone();
        ensure!(
            plan.paint
                .keys()
                .all(|k| definition.collision.contains_key(k)),
            "missing collision"
        );
        let sheet = self.paint(plan, definition.collision.len())?;
        definition.palette_map = sheet.inks;
        for (path, bytes) in [
            (
                format!("data/tilesets/{bank}.json"),
                serde_json::to_vec(&definition.collision)?,
            ),
            (
                format!("data/tilesets/{bank}_palette_map.json"),
                serde_json::to_vec(&definition.palette_map)?,
            ),
            (format!("data/tilesets/{bank}_metatiles.bin"), sheet.layout),
            (
                format!("gfx/tilesets/{bank}.pal"),
                self.palette(plan)?.into_bytes(),
            ),
            (
                format!("gfx/tilesets/{bank}.png"),
                native_tile_png::from_2bpp(&sheet.pixels)?,
            ),
            (format!("gfx/tilesets/{bank}.2bpp"), sheet.pixels),
        ] {
            ensure!(
                pack.runtime_files.insert(path, bytes).is_none(),
                "occupied room art"
            );
        }
        ensure!(
            pack.data
                .tilesets
                .insert(bank.to_owned(), definition)
                .is_none(),
            "occupied bank"
        );
        Ok(())
    }
}

struct Sheet {
    pixels: Vec<u8>,
    inks: Vec<u8>,
    layout: Vec<u8>,
}

impl Sheet {
    fn draw(&mut self, tile: &Tile, first: u8, adapt_inks: bool) -> Result<()> {
        ensure!(
            tile.inks.len() == 4 && tile.inks.bytes().all(|v| matches!(v, b'0'..=b'7')),
            "expected four ink indices"
        );
        for (i, ink) in tile.inks.bytes().enumerate() {
            let id = usize::from(first) + i;
            let mut color = ink - b'0';
            // Shared fittings use the house palette order. The service sheet
            // swaps green/red and moves brass, charcoal and iris one slot.
            if adapt_inks {
                color = [0, 1, 3, 2, 4, 6, 7, 5][usize::from(color)];
            }
            self.inks[id] = color | if id >= 128 { 8 } else { 0 };
        }
        for (y, row) in tile.rows.iter().enumerate() {
            ensure!(row.len() == 16, "expected 16 pixels");
            for (x, pixel) in row.bytes().enumerate() {
                ensure!(matches!(pixel, b'0'..=b'3'), "invalid shade");
                let id = usize::from(first) + y / 8 * 2 + x / 8;
                let low = id * 16 + y % 8 * 2;
                let shade = pixel - b'0';
                self.pixels[low] |= (shade & 1) << (7 - x % 8);
                self.pixels[low + 1] |= (shade >> 1) << (7 - x % 8);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::Drawings;
    use crate::northstar_everyday::{blocks, plans};

    #[test]
    fn everyday_native_drawings_cover_the_floor_and_border() -> Result<()> {
        let art = Drawings::load()?;
        let plans = plans()?;
        assert_eq!(plans.len(), 54);
        for (name, plan) in plans {
            let width = u16::try_from(plan.before[0].split_ascii_whitespace().count())?;
            let height = u16::try_from(plan.before.len())?;
            let before = blocks(&plan.before, width, height)?;
            let after = blocks(&plan.after, width, height)?;
            assert_ne!(before, after, "{name}");
            for id in after.into_iter().chain([0]) {
                assert!(
                    plan.paint.contains_key(&format!("{id:02x}")),
                    "{name} {id:02x}"
                );
            }
            assert_eq!(art.palette(&plan)?.lines().count(), 8, "{name}");
            let sheet = art.paint(&plan, 256)?;
            for &id in &sheet.layout {
                assert_eq!(sheet.inks[usize::from(id)] >> 3, id >> 7, "{name}");
            }
        }
        Ok(())
    }
}
