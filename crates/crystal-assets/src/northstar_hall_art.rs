//! Fit the painted gym halls into the native and 3D clients' shared tile banks.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::northstar_gym_art::{Gallery, Sheet};
use crate::{CompiledGamePack, MapModule, northstar_gym_interiors_art};

/// Build the original wall signatures before the hall layout moves any fixtures.
/// The Sun and Moon follow the two trainers. The Star lights with the badge.
pub(super) fn install(
    pack: &mut CompiledGamePack,
    room: &mut MapModule,
    slot: usize,
    stations: [[u16; 2]; 3],
) -> Result<()> {
    restore_base_blocks(pack, room)?;
    let art = Gallery::load()?;
    art.install(pack, room, slot)?;
    let events = ["TRAINER_1_DEFEATED", "TRAINER_2_DEFEATED", "DEFEATED"]
        .map(|suffix| format!("EVENT_MN_GYM_{slot}_{suffix}"));
    art.install_wall_marks(pack, room, slot, stations, events)?;
    northstar_gym_interiors_art::install(pack, room, slot)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Inlay {
    ink: u8,
    rows: [String; 16],
    at: Vec<[u16; 2]>,
}

/// Append flat, walkable drawings after all numbered gates and raised panels.
/// A floor marking cannot paint over a switch, a wall or a moving surface.
pub(super) fn inlay(
    pack: &mut CompiledGamePack,
    room: &mut MapModule,
    drawings: &BTreeMap<String, Inlay>,
) -> Result<()> {
    let bank = &room.attributes.tileset_name;
    let path = format!("data/tilesets/{bank}_metatiles.bin");
    let mut layout = pack
        .runtime_files
        .get(&path)
        .context("hall blocks")?
        .clone();
    let mut sheet = Sheet::resume(pack, bank, &layout)?;
    let collision = &mut pack
        .data
        .tilesets
        .get_mut(bank)
        .context("hall tileset")?
        .collision;
    let changes = crate::parse_script_block_changes(&room.id, &room.scripts)?;
    let mut used = BTreeSet::new();
    let mut tiles = BTreeMap::new();
    let width = room.attributes.width;
    for drawing in drawings.values() {
        let glyphs =
            sheet.panel_quadrant(drawing.ink, drawing.rows.each_ref().map(String::as_str))?;
        for &[x, y] in &drawing.at {
            ensure!(
                x < width * 2
                    && y < room.attributes.height * 2
                    && used.insert([x, y])
                    && !changes.iter().any(|c| c.x / 2 == x / 2 && c.y / 2 == y / 2),
                "inlay overlaps a fixture or edge at {x},{y}"
            );
            let i = usize::from(y / 2) * usize::from(width) + usize::from(x / 2);
            let id = *room.blocks.get(i).context("missing inlay block")?;
            ensure!(
                collision
                    .get(&format!("{id:02x}"))
                    .context("missing inlay footing")?
                    .iter()
                    .all(|role| role == "FLOOR"),
                "inlay must lie on plain floor at {x},{y}"
            );
            let start = usize::from(id) * 16;
            let base = layout.get(start..start + 16).context("missing inlay art")?;
            let tile = tiles.entry(i).or_insert_with(|| base.to_vec());
            let offset = usize::from(y % 2 * 8 + x % 2 * 2);
            tile[offset..offset + 2].copy_from_slice(&glyphs[..2]);
            tile[offset + 4..offset + 6].copy_from_slice(&glyphs[2..]);
        }
    }
    let mut patterns = BTreeMap::new();
    for (i, tile) in tiles {
        if let Some(&id) = patterns.get(&tile) {
            room.blocks[i] = id;
            continue;
        }
        let id = u8::try_from(layout.len() / 16)?;
        layout.extend_from_slice(&tile);
        ensure!(
            collision
                .insert(format!("{id:02x}"), vec!["FLOOR".into(); 4])
                .is_none()
        );
        room.blocks[i] = u16::from(id);
        patterns.insert(tile, u16::from(id));
    }
    sheet.write(pack, room, layout)
}

// Mothlight split repeated blocks into individual paintings. Its shape index
// records each original address. The gym panels reuse those addresses and the
// slots immediately after them, so no old color overrides may survive.
fn restore_base_blocks(pack: &mut CompiledGamePack, room: &mut MapModule) -> Result<()> {
    let bank = &room.attributes.tileset_name;
    let data = format!("data/tilesets/{bank}");
    let files = &mut pack.runtime_files;
    let index = files
        .remove(&format!("{data}_repaint.json"))
        .context("missing gym repaint index")?;
    let (source, shapes): (String, BTreeMap<u16, u16>) = serde_json::from_slice(&index)?;
    ensure!(source == *bank, "unexpected gym repaint source");
    let tileset = pack.data.tilesets.get_mut(bank).context("gym bank")?;
    for (&painted, &original) in &shapes {
        let footing = tileset
            .collision
            .remove(&format!("{painted:02x}"))
            .context("missing painted gym block")?;
        ensure!(
            tileset.collision.get(&format!("{original:02x}")) == Some(&footing),
            "painted gym block {painted} changed collision"
        );
    }
    for block in &mut room.blocks {
        if let Some(&original) = shapes.get(block) {
            *block = original;
        }
    }
    files
        .remove(&format!("{data}_foregrounds.json"))
        .context("missing gym repaint colors")?;

    // Only Brainerd retains its atlas. Preserve all twelve rows of 16 lake
    // glyphs, including the reserved space preceding the animated beacons.
    if bank == "mn_gym_6" {
        const LAKE_GLYPHS: usize = 192;
        let layout = files
            .get_mut(&format!("{data}_metatiles.bin"))
            .context("missing lake blocks")?;
        layout.truncate(tileset.collision.len() * 16);
        ensure!(
            layout.len() == tileset.collision.len() * 16
                && layout.iter().all(|&id| usize::from(id) < LAKE_GLYPHS),
            "incompatible lake blocks"
        );
        let pixels = files
            .get_mut(&format!("gfx/tilesets/{bank}.2bpp"))
            .context("missing lake glyphs")?;
        ensure!(pixels.len() >= LAKE_GLYPHS * 16, "incomplete lake atlas");
        pixels.truncate(LAKE_GLYPHS * 16);
    }
    Ok(())
}
