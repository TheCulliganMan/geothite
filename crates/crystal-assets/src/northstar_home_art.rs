//! Room-specific native artwork for the four shared Minnesota interior families.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use crate::timber_interiors::{Collection, Room, drawings};
use crate::{
    CompiledGamePack, TilesetDefinition, authored_town_publication, native_tile_png,
    northstar_cave_overhaul,
};

#[derive(Default)]
struct Sheet {
    glyphs: BTreeMap<(u8, [u8; 16]), u8>,
    graphics: Vec<u8>,
    palettes: Vec<u8>,
    metatiles: Vec<u8>,
}

impl Sheet {
    fn paint(&mut self, art: &Collection, block: usize, cells: &[String; 4]) -> Result<()> {
        for (quadrant, name) in cells.iter().enumerate() {
            let tile = art
                .tiles
                .get(name)
                .with_context(|| format!("missing tile {name}"))?;
            for y in 0..2 {
                for x in 0..2 {
                    let key = tile.glyph(x, y)?;
                    let glyph = if let Some(&id) = self.glyphs.get(&key) {
                        id
                    } else {
                        let id = u8::try_from(self.glyphs.len())
                            .context("room exceeds 256 native glyphs")?;
                        self.graphics.extend(key.1);
                        self.palettes.push(key.0 | if id >= 128 { 8 } else { 0 });
                        self.glyphs.insert(key, id);
                        id
                    };
                    let offset = (quadrant / 2 * 2 + y) * 4 + quadrant % 2 * 2 + x;
                    self.metatiles[block * 16 + offset] = glyph;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let art = drawings()?;
    for (name, room) in &art.rooms {
        install_room(pack, art, name, room).with_context(|| format!("interior art in {name}"))?;
    }
    Ok(())
}

fn install_room(
    pack: &mut CompiledGamePack,
    art: &Collection,
    name: &str,
    room: &Room,
) -> Result<()> {
    let original = pack.data.maps.get(name).context("missing room")?;
    ensure!(
        name.starts_with("Mn")
            && original.attributes.environment.as_deref() == Some("INDOOR")
            && matches!(
                room.source.as_str(),
                "house" | "players_house" | "traditional_house" | "game_corner"
            )
            && original.attributes.tileset_name == room.source
            && original.script_block_changes.is_empty(),
        "unexpected interior source"
    );
    let mut map = original.clone();
    let source = &pack.data.tilesets[&room.source];
    let mut collision = source.collision.clone();
    let mut sheet = Sheet {
        metatiles: vec![0; collision.len() * 16],
        ..Sheet::default()
    };
    for &block in &map.blocks {
        ensure!(
            room.blocks.contains_key(&format!("{block:02x}")),
            "missing interior block {block:02x}"
        );
    }
    let border = format!("{:02x}", map.attributes.border_block);
    ensure!(room.blocks.contains_key(&border), "missing room border");
    for (key, cells) in &room.blocks {
        let block = usize::from(u8::from_str_radix(key, 16)?);
        ensure!(
            block < collision.len() && collision.contains_key(key),
            "invalid room block {key}"
        );
        sheet.paint(art, block, cells)?;
    }
    // An identical native block may carry different services in adjacent aisles.
    // Fork only its drawing, retaining the four original collision quadrants.
    for (x, y, key, cells) in &room.details {
        let width = usize::from(map.attributes.width);
        ensure!(
            *x < width && *y < usize::from(map.attributes.height),
            "detail outside room"
        );
        let block = &mut map.blocks[*y * width + *x];
        ensure!(format!("{block:02x}") == *key, "detail moved at {x},{y}");
        let new = u8::try_from(collision.len())?;
        collision.insert(format!("{new:02x}"), source.collision[key].clone());
        sheet.metatiles.extend([0; 16]);
        sheet.paint(art, usize::from(new), cells)?;
        *block = u16::from(new);
    }
    let colors = art
        .palettes
        .get(&room.palette)
        .context("missing interior palette")?;
    let mut palette = String::new();
    for row in colors {
        ensure!(row.iter().all(|&value| value < 32), "invalid RGB555 color");
        let components: Vec<_> = row.iter().map(u8::to_string).collect();
        palette.push_str(&format!("RGB {}\n", components.join(", ")));
    }
    let id = room.sheet_id(name);
    ensure!(
        !pack.data.tilesets.contains_key(&id),
        "occupied interior tileset"
    );
    sheet.graphics.resize(4096, 0);
    sheet.palettes.resize(256, 0);
    for (path, bytes) in [
        (
            format!("data/tilesets/{id}.json"),
            serde_json::to_vec(&collision)?,
        ),
        (
            format!("data/tilesets/{id}_palette_map.json"),
            serde_json::to_vec(&sheet.palettes)?,
        ),
        (format!("data/tilesets/{id}_metatiles.bin"), sheet.metatiles),
        (format!("gfx/tilesets/{id}.pal"), palette.into_bytes()),
        (
            format!("gfx/tilesets/{id}.png"),
            native_tile_png::from_2bpp(&sheet.graphics)?,
        ),
        (format!("gfx/tilesets/{id}.2bpp"), sheet.graphics),
    ] {
        ensure!(
            pack.runtime_files.insert(path, bytes).is_none(),
            "occupied room asset"
        );
    }
    map.attributes.tileset_name.clone_from(&id);
    pack.data.tilesets.insert(
        id,
        TilesetDefinition {
            collision,
            palette_map: sheet.palettes,
        },
    );
    northstar_cave_overhaul::validate_native_art(pack, &map)?;
    authored_town_publication::replace(pack, map)
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::{Sheet, drawings};

    #[test]
    fn mothlight_home_art_fits_the_native_banks() -> Result<()> {
        let art = drawings()?;
        assert_eq!(art.rooms.len(), 111);
        for (name, room) in &art.rooms {
            let mut sheet = Sheet {
                metatiles: vec![0; 16],
                ..Sheet::default()
            };
            for block in room.blocks.values() {
                sheet.paint(art, 0, block)?;
            }
            for (_, _, _, block) in &room.details {
                sheet.paint(art, 0, block)?;
            }
            assert!(
                art.palettes.contains_key(&room.palette),
                "missing palette in {name}"
            );
            assert_eq!(sheet.graphics.len(), sheet.palettes.len() * 16);
            assert!(sheet.graphics.len() <= 4096, "oversized bank in {name}");
        }
        Ok(())
    }
}
