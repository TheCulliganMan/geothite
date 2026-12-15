//! Signed town streets, winter trails and the two lake approaches.

#[cfg(test)]
mod tests;
mod winter;

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::{CompiledGamePack, MapModule, TilesetDefinition, northstar_cave_overhaul};

const MAPS: [&str; 8] = [
    "MnRochester",
    "MnMankato",
    "MnStCloud",
    "MnBrainerd",
    "MnLakeItasca",
    "MnMilleLacs",
    "MnGrandRapids",
    "MnInternationalFalls",
];

pub(super) fn install(pack: &mut CompiledGamePack, root: &Path) -> Result<()> {
    let directory = root.join("revisions/beacon-v01/streets");
    winter::install(pack)?;
    for id in MAPS {
        let plan = fs::read_to_string(directory.join(format!("{id}.txt")))?;
        let town = pack.data.maps.get_mut(id).context(id)?;
        let tiles = pack
            .data
            .tilesets
            .get(&town.attributes.tileset_name)
            .context(id)?;
        apply(town, tiles, &plan).with_context(|| format!("street plan for {id}"))?;
        northstar_cave_overhaul::validate_native_art(pack, &pack.data.maps[id])?;
    }
    Ok(())
}

// The two dots leave the parent block in place. Only solid pines can give way
// to new ground. Keep every old walking square valid for imported saves.
fn apply(town: &mut MapModule, tiles: &TilesetDefinition, plan: &str) -> Result<()> {
    let width = usize::from(town.attributes.width);
    let height = usize::from(town.attributes.height);
    ensure!(
        plan.lines().count() == height && town.blocks.len() == width * height,
        "map extent"
    );
    let pine = if town.id == "MnInternationalFalls" {
        0x81
    } else {
        0x05
    };
    for (y, row) in plan.lines().enumerate() {
        let cells = row.split_ascii_whitespace();
        ensure!(cells.clone().count() == width, "width at row {y}");
        for (x, cell) in cells.enumerate() {
            if cell == ".." {
                continue;
            }
            let block = &mut town.blocks[y * width + x];
            let next = u16::from(u8::from_str_radix(cell, 16)?);
            let from = tiles
                .collision
                .get(&format!("{block:02x}"))
                .context("source block")?;
            let to = tiles
                .collision
                .get(cell)
                .with_context(|| format!("unknown terrain {cell}"))?;
            let forest = *block == pine && from == &["WALL"; 4];
            ensure!(
                x > 0
                    && y > 0
                    && x + 1 < width
                    && y + 1 < height
                    && !town.script_block_changes.iter().any(|change| {
                        usize::from(change.x / 2) == x && usize::from(change.y / 2) == y
                    })
                    && (forest || from == &["FLOOR"; 4])
                    && (to == &["FLOOR"; 4] || (forest && to == &["WALL"; 4])),
                "protected terrain at {x},{y} ({block:02x} to {cell})"
            );
            *block = next;
        }
    }
    Ok(())
}
