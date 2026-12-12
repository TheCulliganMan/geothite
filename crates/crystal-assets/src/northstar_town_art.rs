//! Glazed shop doors, striped awnings, slate roofs and painted trade signs.
//! The addresses in sites.json are walking tiles, anchored on the real entry.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::{CompiledGamePack, MapModule, authored_town_geometry, native_tile_png};

const PANELS: &str = include_str!("../../../planning/minnesota/revisions/streets-v01/panels.json");
const FACADES: &str =
    include_str!("../../../planning/minnesota/revisions/streets-v01/facades.json");
const SITES: &str = include_str!("../../../planning/minnesota/revisions/streets-v01/sites.json");
const PIGMENTS: &str =
    include_str!("../../../planning/minnesota/revisions/streets-v01/pigments.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Panel {
    palette: Pigments,
    rows: [String; 16],
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Pigments {
    Solid(u8),
    Quadrants([u8; 4]),
}

type Shades = [[u8; 3]; 3];
type Glyph = (u8, [u8; 16], Option<Shades>);

impl Panel {
    fn glyph(&self, column: usize, row: usize, ink: Option<Shades>) -> Result<Glyph> {
        let palette = match self.palette {
            Pigments::Solid(ink) => ink,
            Pigments::Quadrants(inks) => inks[row * 2 + column],
        };
        ensure!(palette < 8, "invalid town pigment");
        let mut bytes = [0; 16];
        for y in 0..8 {
            let line = self.rows[row * 8 + y].as_bytes();
            ensure!(line.len() == 16, "invalid town panel width");
            for x in 0..8 {
                let pixel = line[column * 8 + x];
                ensure!(matches!(pixel, b'0'..=b'3'), "invalid town shade");
                let value = pixel - b'0';
                bytes[y * 2] |= (value & 1) << (7 - x);
                bytes[y * 2 + 1] |= (value >> 1) << (7 - x);
            }
        }
        Ok((palette, bytes, ink))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Facade {
    left: u16,
    rows: Vec<String>,
}

#[derive(Deserialize)]
struct Site(u16, u16, String);

fn placements<'a>(
    pack: &CompiledGamePack,
    map: &MapModule,
    sites: &[Site],
    facades: &'a BTreeMap<String, Facade>,
) -> Result<BTreeMap<[u16; 2], &'a str>> {
    let mut cells = BTreeMap::new();
    for Site(x, y, name) in sites {
        let design = facades.get(name).context("unknown town facade")?;
        let left = x.checked_sub(design.left).context("facade extends west")?;
        let bottom = design.rows.len().checked_sub(1).context("empty facade")?;
        for (row, line) in design.rows.iter().enumerate() {
            let ty = y
                .checked_sub(u16::try_from(bottom - row)?)
                .context("facade extends north")?;
            for (col, mark) in line.split_ascii_whitespace().enumerate() {
                if mark == "." {
                    continue;
                }
                let tx = left
                    .checked_add(u16::try_from(col)?)
                    .context("facade extends east")?;
                let at = [tx, ty];
                let kind = authored_town_geometry::kind(pack, map, at)?;
                let valid = match mark {
                    "entry" => {
                        kind == "DOOR" && map.events.warps.iter().any(|w| w.x == tx && w.y == ty)
                    }
                    "park-board" | "pine-board" | "fish-board" => {
                        kind == "WALL"
                            && map.events.bg_events.iter().any(|e| e.x == tx && e.y == ty)
                    }
                    _ => kind == "WALL",
                };
                ensure!(
                    valid && cells.insert(at, mark).is_none(),
                    "misplaced {mark} at {at:?}"
                );
            }
        }
    }
    Ok(cells)
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let panels: BTreeMap<String, Panel> = serde_json::from_str(PANELS)?;
    let pigments: BTreeMap<String, Shades> = serde_json::from_str(PIGMENTS)?;
    for (panel, shades) in &pigments {
        ensure!(
            panels.contains_key(panel) && shades.iter().flatten().all(|&v| v < 32),
            "invalid street pigment for {panel}"
        );
    }
    let facades = serde_json::from_str(FACADES)?;
    let sites: BTreeMap<String, Vec<Site>> = serde_json::from_str(SITES)?;
    let mut banks = BTreeMap::new();
    for (name, entries) in sites {
        ensure!(name.starts_with("Mn"), "street art outside Minnesota");
        let town = pack.data.maps.get(&name).context("missing town")?;
        // The Marais light spans five full blocks, including the old roof
        // above the four-block shop template. Its complete drawing is in
        // rescue-v01. Don't allocate a second tower underneath it.
        let mut entries = entries;
        if name == "MnGrandMarais" {
            entries.retain(|Site(_, _, facade)| facade != "beaconKeeper");
        }
        let cells = placements(pack, town, &entries, &facades).with_context(|| name.clone())?;
        let glyphs = banks
            .entry(town.attributes.tileset_name.clone())
            .or_default();
        paint(pack, &name, &panels, &pigments, cells, glyphs)
            .with_context(|| format!("paint {name}"))?;
    }
    Ok(())
}

fn paint(
    pack: &mut CompiledGamePack,
    name: &str,
    panels: &BTreeMap<String, Panel>,
    pigments: &BTreeMap<String, Shades>,
    cells: BTreeMap<[u16; 2], &str>,
    glyphs: &mut BTreeMap<Glyph, u8>,
) -> Result<()> {
    let town = pack.data.maps.get_mut(name).context("town")?;
    let bank = &town.attributes.tileset_name;
    let def = pack.data.tilesets.get_mut(bank).context("town tileset")?;
    let art = format!("gfx/tilesets/{bank}");
    let data = format!("data/tilesets/{bank}");
    let files = &mut pack.runtime_files;
    let tile_path = format!("{data}_metatiles.bin");
    let mut blocks = files.remove(&tile_path).context("town metatiles")?;
    let mut used = blocks.iter().copied().collect::<BTreeSet<_>>();
    let ink_path = format!("{data}_foregrounds.json");
    let mut inks: BTreeMap<u8, Shades> = files
        .get(&ink_path)
        .map(|bytes| serde_json::from_slice(bytes))
        .transpose()?
        .unwrap_or_default();
    used.extend(inks.keys().copied());

    // Both banks use bit 7 for the second half. The original shore and harbor
    // sheets have 96 physical slots per half. Pad both halves equally so that
    // their old logical addresses still select identical pixels.
    let pixels = files.get_mut(&format!("{art}.2bpp")).context("town art")?;
    let half = pixels.len() / 32;
    ensure!(matches!(half, 96 | 128), "unexpected town bank size");
    if half == 96 {
        ensure!(
            used.iter().all(|id| (id & 127) < 96),
            "unexpected bank alias"
        );
        pixels.resize(4096, 0);
        pixels.copy_within(96 * 16..192 * 16, 128 * 16);
        pixels[96 * 16..128 * 16].fill(0);
    }
    // A renderer can animate these two addresses even when the source layout
    // doesn't currently contain a flower or water tile.
    used.extend([0x03, 0x14]);
    let mut free = (0..=u8::MAX).filter(|id| !used.contains(id));
    let mut edits = BTreeMap::<usize, [u8; 16]>::new();
    for ([x, y], mark) in cells {
        let slot = usize::from(y / 2) * usize::from(town.attributes.width) + usize::from(x / 2);
        let offset = usize::from(town.blocks[slot]) * 16;
        let original = blocks.get(offset..offset + 16).context("town block")?;
        let block = edits.entry(slot).or_insert(original.try_into()?);
        let panel = panels.get(mark).context("unknown town panel")?;
        for v in 0..2 {
            for u in 0..2 {
                let key = panel.glyph(u, v, pigments.get(mark).copied())?;
                let id = if let Some(&id) = glyphs.get(&key) {
                    id
                } else {
                    let id = free
                        .next()
                        .with_context(|| format!("town glyph budget at {mark} on {bank}"))?;
                    let index = usize::from(id);
                    pixels[index * 16..index * 16 + 16].copy_from_slice(&key.1);
                    if index >= def.palette_map.len() {
                        def.palette_map.resize(index + 1, 0);
                    }
                    def.palette_map[index] = key.0 | if id >= 128 { 8 } else { 0 };
                    if let Some(shades) = key.2 {
                        // The street palette uses five-bit native channels.
                        // Foreground overrides store the expanded sRGB bytes.
                        inks.insert(id, shades.map(|rgb| rgb.map(|v| (v << 3) | (v >> 2))));
                    }
                    glyphs.insert(key, id);
                    id
                };
                block[usize::from(y % 2) * 8 + usize::from(x % 2) * 2 + v * 4 + u] = id;
            }
        }
    }

    // A fresh block inherits all four collision quadrants of its exact source.
    let mut installed = BTreeMap::new();
    for (slot, tiles) in edits {
        let old = town.blocks[slot];
        let key = (old, tiles);
        let id = if let Some(&id) = installed.get(&key) {
            id
        } else {
            let id = u8::try_from(blocks.len() / 16).context("town block budget")?;
            let collision = def
                .collision
                .get(&format!("{old:02x}"))
                .context("town collision")?
                .clone();
            ensure!(
                def.collision
                    .insert(format!("{id:02x}"), collision)
                    .is_none(),
                "occupied town block"
            );
            blocks.extend(tiles);
            installed.insert(key, id);
            id
        };
        town.blocks[slot] = u16::from(id);
    }
    let png = native_tile_png::from_2bpp(pixels)?;
    if !inks.is_empty() {
        files.insert(ink_path, serde_json::to_vec(&inks)?);
    }
    files.insert(format!("{art}.png"), png);
    files.insert(tile_path, blocks);
    files.insert(format!("{data}.json"), serde_json::to_vec(&def.collision)?);
    files.insert(
        format!("{data}_palette_map.json"),
        serde_json::to_vec(&def.palette_map)?,
    );
    let bytes = town
        .blocks
        .iter()
        .copied()
        .map(u8::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    let label = town
        .attributes
        .blocks_label
        .as_ref()
        .context("town blocks label")?;
    *pack
        .data
        .map_blocks
        .get_mut(label)
        .context("encoded town blocks")? = crate::encode_base64_bytes(&bytes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use anyhow::{Context, Result};

    use super::{FACADES, Facade, PANELS, PIGMENTS, Panel, SITES, Shades, Site};

    #[test]
    fn street_panels_align_with_entrances_and_park_markers() -> Result<()> {
        let panels: BTreeMap<String, Panel> = serde_json::from_str(PANELS)?;
        let inks: BTreeMap<String, Shades> = serde_json::from_str(PIGMENTS)?;
        let facades: BTreeMap<String, Facade> = serde_json::from_str(FACADES)?;
        let sites: BTreeMap<String, Vec<Site>> = serde_json::from_str(SITES)?;
        assert_eq!(sites.len(), 20);
        assert_eq!(sites.values().map(Vec::len).sum::<usize>(), 176);
        let mut seen = BTreeSet::new();
        for Site(_, _, name) in sites.values().flatten() {
            let facade = facades.get(name).context("unbound storefront")?;
            let anchor = facade
                .rows
                .last()
                .context("empty storefront")?
                .split_ascii_whitespace()
                .nth(usize::from(facade.left))
                .context("missing entry")?;
            assert!(
                matches!(anchor, "entry" | "park-board" | "pine-board" | "fish-board"),
                "wrong anchor for {name}"
            );
            for mark in facade
                .rows
                .iter()
                .flat_map(|line| line.split_ascii_whitespace())
            {
                if mark != "." && seen.insert(mark) {
                    let panel = panels.get(mark).context("unbound panel")?;
                    for y in 0..2 {
                        for x in 0..2 {
                            panel.glyph(x, y, inks.get(mark).copied())?;
                        }
                    }
                }
            }
        }
        assert_eq!(seen.len(), panels.len(), "unused street art");
        assert!(inks.keys().all(|panel| seen.contains(panel.as_str())));
        Ok(())
    }
}
