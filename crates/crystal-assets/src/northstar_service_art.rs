//! Clinic and shop interiors. Unique displays and inlays inherit the source
//! block's collision quadrants, warp targets, events and actors.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::{CompiledGamePack, MapModule, TilesetDefinition};
use crate::{native_tile_png, northstar_cave_overhaul};

const ART: &str = include_str!("../../../planning/minnesota/landmarks/service-interiors/art.json");
const PALETTE: &str =
    include_str!("../../../planning/minnesota/landmarks/service-interiors/service.pal");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Art {
    recipes: BTreeMap<String, BTreeMap<String, String>>,
    rooms: BTreeMap<String, Room>,
    motifs: BTreeMap<String, Motif>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Room {
    source: String,
    variations: BTreeMap<String, String>,
    #[serde(default)]
    details: Vec<Detail>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Detail {
    at: [usize; 2],
    from: String,
    tiles: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Motif {
    inks: String,
    rows: [String; 16],
}

impl Motif {
    fn check(&self) -> Result<()> {
        ensure!(
            self.inks.len() == 4 && self.inks.bytes().all(|ink| matches!(ink, b'0'..=b'7')),
            "each motif requires four palette indices"
        );
        ensure!(
            self.rows.iter().all(|row| row.len() == 16
                && row.bytes().all(|shade| matches!(shade, b'0'..=b'3'))),
            "expected 16x16 two-bit pixels"
        );
        Ok(())
    }

    fn glyph(&self, quadrant: usize) -> ([u8; 16], u8) {
        let mut pixels = [0; 16];
        for y in 0..8 {
            let row = self.rows[quadrant / 2 * 8 + y].as_bytes();
            for x in 0..8 {
                let value = row[quadrant % 2 * 8 + x] - b'0';
                pixels[2 * y] |= (value & 1) << (7 - x);
                pixels[2 * y + 1] |= (value >> 1) << (7 - x);
            }
        }
        (pixels, self.inks.as_bytes()[quadrant] - b'0')
    }
}

impl Room {
    // Only fork a block when a location needs its own composition. The old
    // recipes stay addressable for retained saves and the camera border.
    fn place_details(
        &self,
        map: &MapModule,
        recipes: &mut BTreeMap<String, String>,
        definition: &mut TilesetDefinition,
    ) -> Result<Vec<u16>> {
        let mut blocks = map.blocks.clone();
        let width = usize::from(map.attributes.width);
        let mut seen = BTreeSet::new();
        ensure!(
            map.script_block_changes.is_empty(),
            "script-selected service block"
        );
        for detail in &self.details {
            let [x, y] = detail.at;
            ensure!(
                x < width && y < usize::from(map.attributes.height) && seen.insert(detail.at),
                "repeated or out-of-bounds service detail at {x},{y}"
            );
            let block = blocks.get_mut(y * width + x).context("service geometry")?;
            ensure!(
                format!("{block:02x}") == detail.from,
                "service block moved at {x},{y}"
            );
            let id = u8::try_from(definition.collision.len()).context("service block limit")?;
            let key = format!("{id:02x}");
            let collision = definition
                .collision
                .get(&detail.from)
                .context("source collision")?
                .clone();
            ensure!(
                definition
                    .collision
                    .insert(key.clone(), collision)
                    .is_none(),
                "occupied service block"
            );
            recipes.insert(key, detail.tiles.clone());
            *block = u16::from(id);
        }
        Ok(blocks)
    }
}

impl Art {
    fn load() -> Result<Self> {
        let art: Self = serde_json::from_str(ART)?;
        for (name, motif) in &art.motifs {
            motif.check().with_context(|| format!("motif {name}"))?;
        }
        Ok(art)
    }

    fn compile(
        &self,
        design: &Room,
        name: &str,
        pack: &mut CompiledGamePack,
        bank: &str,
    ) -> Result<()> {
        let mut recipes = self
            .recipes
            .get(&design.source)
            .context("service recipes")?
            .clone();
        let mut definition = pack
            .data
            .tilesets
            .get(&design.source)
            .context("service collision")?
            .clone();
        let map = pack.data.maps.get(name).context("service map")?;
        let revised = design.place_details(map, &mut recipes, &mut definition)?;
        let mut blocks: BTreeSet<_> = map.blocks.iter().chain(&revised).copied().collect();
        blocks.insert(u16::from(map.attributes.border_block));
        let mut layout = vec![0; definition.collision.len() * 16];
        let mut graphics = vec![0; 4096];
        definition.palette_map = vec![0; 256];
        let mut glyphs = BTreeMap::new();

        for block in blocks {
            let key = format!("{block:02x}");
            let start = usize::from(block) * 16;
            let cells = layout
                .get_mut(start..start + 16)
                .context("service block range")?;
            let recipe = recipes
                .get(&key)
                .with_context(|| format!("missing block {key}"))?;
            let labels = recipe.split_ascii_whitespace();
            ensure!(
                labels.clone().count() == 4,
                "expected four quadrants in block {key}"
            );
            for (q, label) in labels.enumerate() {
                let name = design.variations.get(label).map_or(label, String::as_str);
                let motif = self
                    .motifs
                    .get(name)
                    .with_context(|| format!("missing motif {name}"))?;
                for part in 0..4 {
                    let (pixels, ink) = motif.glyph(part);
                    let id = if let Some(&id) = glyphs.get(&(pixels, ink)) {
                        id
                    } else {
                        let index = glyphs.len();
                        let id = u8::try_from(index).context("service bank exceeds 256 glyphs")?;
                        glyphs.insert((pixels, ink), id);
                        graphics[index * 16..index * 16 + 16].copy_from_slice(&pixels);
                        definition.palette_map[index] = ink | if index >= 128 { 8 } else { 0 };
                        id
                    };
                    let offset = q / 2 * 8 + q % 2 * 2 + part / 2 * 4 + part % 2;
                    cells[offset] = id;
                }
            }
        }
        for (path, bytes) in [
            (
                format!("data/tilesets/{bank}.json"),
                serde_json::to_vec(&definition.collision)?,
            ),
            (
                format!("data/tilesets/{bank}_palette_map.json"),
                serde_json::to_vec(&definition.palette_map)?,
            ),
            (format!("data/tilesets/{bank}_metatiles.bin"), layout),
            (
                format!("gfx/tilesets/{bank}.png"),
                native_tile_png::from_2bpp(&graphics)?,
            ),
            (format!("gfx/tilesets/{bank}.2bpp"), graphics),
            (
                format!("gfx/tilesets/{bank}.pal"),
                PALETTE.replace("\r\n", "\n").into_bytes(),
            ),
        ] {
            ensure!(
                !pack.runtime_files.contains_key(&path),
                "occupied art path {path}"
            );
            pack.runtime_files.insert(path, bytes);
        }
        pack.data.tilesets.insert(bank.to_owned(), definition);
        let map = pack.data.maps.get_mut(name).context("service map")?;
        let bytes = revised
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let label = map
            .attributes
            .blocks_label
            .as_ref()
            .context("service blocks")?;
        *pack
            .data
            .map_blocks
            .get_mut(label)
            .context("encoded service blocks")? = crate::encode_base64_bytes(&bytes);
        map.blocks = revised;
        bank.clone_into(&mut map.attributes.tileset_name);
        Ok(())
    }
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let art = Art::load()?;
    for (name, design) in &art.rooms {
        let local = name.strip_prefix("Mn").context("non-Minnesota interior")?;
        let service = match design.source.as_str() {
            "pokecenter" => "clinic",
            "mart" => "shop",
            _ => anyhow::bail!("unknown service in {name}"),
        };
        let bank = format!("mn_{service}_{}", local.to_ascii_lowercase());
        let map = pack
            .data
            .maps
            .get(name)
            .with_context(|| format!("missing {name}"))?;
        ensure!(
            map.attributes.tileset_name == design.source && !pack.data.tilesets.contains_key(&bank),
            "unexpected service bank in {name}"
        );
        art.compile(design, name, pack, &bank)
            .with_context(|| format!("service art in {name}"))?;
        pack.data
            .map_attributes
            .get_mut(name)
            .context("service attributes")?
            .tileset_name = bank;
        northstar_cave_overhaul::validate_native_art(pack, &pack.data.maps[name])?;
        if service == "clinic" {
            ensure!(
                pack.data.minnesota_clinic(name).is_some(),
                "lost clinic service in {name}"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use super::{Art, install};

    #[test]
    fn service_art_covers_each_clinic_and_shop() -> anyhow::Result<()> {
        let art = Art::load()?;
        for (family, expected) in [("pokecenter", 19), ("mart", 42)] {
            let rooms: Vec<_> = art
                .rooms
                .values()
                .filter(|room| room.source == family)
                .collect();
            assert_eq!(rooms.len(), expected, "expected {family} interiors");
            for recipe in art.recipes[family].values() {
                assert_eq!(recipe.split_ascii_whitespace().count(), 4);
            }
            for room in rooms {
                for motif in room.variations.values() {
                    assert!(art.motifs.contains_key(motif), "unknown motif {motif}");
                }
                assert!(!room.details.is_empty());
                let mut used = BTreeSet::new();
                for detail in &room.details {
                    assert!(used.insert(detail.at), "repeated room detail");
                    assert!(art.recipes[family].contains_key(&detail.from));
                    assert_eq!(detail.tiles.split_ascii_whitespace().count(), 4);
                    for label in detail.tiles.split_ascii_whitespace() {
                        let motif = room.variations.get(label).map_or(label, String::as_str);
                        assert!(art.motifs.contains_key(motif), "unknown motif {motif}");
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires the external CRYSTAL_SERVICE_PARENT before the interior revision"]
    fn service_banks_keep_original_map_behavior() -> anyhow::Result<()> {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_SERVICE_PARENT").expect("parent pack"));
        let mut pack = crate::read_verified_compiled_game_pack(path)?;
        let before = pack.data.maps.clone();
        install(&mut pack)?;
        let mut banks = BTreeSet::new();
        for (name, mut original) in before {
            let room = &pack.data.maps[&name];
            let source = &original.attributes.tileset_name;
            if name.starts_with("Mn") && matches!(source.as_str(), "pokecenter" | "mart") {
                let bank = &room.attributes.tileset_name;
                assert!(banks.insert(bank), "reused service bank in {name}");
                let old = &pack.data.tilesets[source].collision;
                let new = &pack.data.tilesets[bank].collision;
                assert!(
                    old.iter()
                        .all(|(key, quadrants)| new.get(key) == Some(quadrants))
                );
                assert_eq!(original.blocks.len(), room.blocks.len());
                for (from, to) in original.blocks.iter().zip(&room.blocks) {
                    assert_eq!(
                        old[&format!("{from:02x}")],
                        new[&format!("{to:02x}")],
                        "{name}"
                    );
                }
                assert_eq!(pack.data.map_attributes[&name], room.attributes);
                original.attributes.tileset_name.clone_from(bank);
                original.blocks.clone_from(&room.blocks);
            }
            assert_eq!(&original, room, "service art changed {name}");
        }
        assert_eq!(banks.len(), 61);
        Ok(())
    }
}
