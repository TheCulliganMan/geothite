//! Dispatch, forgery, destroyed complaints and detention at the Minneapolis HQ.

mod art;
#[cfg(test)]
mod tests;

use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{dialogue, put};
use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, northstar_cave_overhaul, northstar_control_faces};

const BANK: &str = "mn_ice_headquarters";
const CARGO: &str = "MnIceCargoBasement";
const RELAY: &str = "MnIceRelayFloor";

// The order is shared with the native drawings and the cutaway models.
// Each landmark covers a pair of old cabinets. The left one holds the note.
const ROOMS: [(&str, [u16; 2]); 4] = [
    ("MnIceOperations", [8, 8]),
    ("MnIceMaintenance", [6, 8]),
    ("MnIceRecords", [10, 14]),
    ("MnIceTransfer", [10, 10]),
];

pub(super) fn install(
    pack: &mut CompiledGamePack,
    parent: &CompiledGamePack,
    story: &Value,
    root: &Path,
) -> Result<()> {
    let art = art::Artwork::read(root)?;
    for (index, (id, [x, y])) in ROOMS.into_iter().enumerate() {
        let room = pack.data.maps.get_mut(id).context(id)?;
        ensure!(room.attributes.tileset_name == BANK, "{id} sheet");
        interior(room, u16::try_from(index)?, [x, y])?;
    }
    let cargo = pack.data.maps.get_mut(CARGO).context(CARGO)?;
    place(cargo, [12, 14], 0x0b, 0x55)?;
    place(cargo, [14, 14], 0x0b, 0x56)?;
    for at in [
        [8, 6],
        [16, 6],
        [6, 10],
        [20, 10],
        [18, 14],
        [12, 18],
        [18, 18],
    ] {
        place(cargo, at, 0x0b, 0x57)?;
    }
    for at in [
        [4, 16],
        [6, 16],
        [10, 16],
        [12, 16],
        [14, 16],
        [16, 16],
        [18, 16],
    ] {
        place(cargo, at, 0x48, 0x58)?;
    }
    let relay = pack.data.maps.get_mut(RELAY).context(RELAY)?;
    place(relay, [12, 8], 0x5b, 0x7d)?;

    art.install(pack, ROOMS[0].0, BANK)?;
    art.install(pack, CARGO, "underground")?;
    art.install(pack, RELAY, "facility")?;
    let pages = &story["beacon_ice_evidence"];
    for (id, [x, y]) in ROOMS
        .into_iter()
        .chain([(CARGO, [12, 14]), (RELAY, [12, 8])])
    {
        let mut room = pack.data.maps.get(id).context(id)?.clone();
        northstar_cave_overhaul::validate_native_art(pack, &room)?;
        let before = &parent.data.maps[id];
        let bank = &room.attributes.tileset_name;
        for (&old, &new) in before.blocks.iter().zip(&room.blocks) {
            ensure!(
                parent.data.tilesets[bank].collision[&format!("{old:02x}")]
                    == pack.data.tilesets[bank].collision[&format!("{new:02x}")],
                "{id} changed collision at block {old:02x} to {new:02x}"
            );
        }
        dialogue(&mut room, pages)?;
        let text = pages[id].as_object().context(id)?;
        ensure!(text.len() == 1, "expected a single inspection in {id}");
        let label = text.keys().next().context("missing evidence")?;
        let script = label.strip_suffix("Text").context("evidence text suffix")?;
        put(&mut room, script, vec![command("jumptext", &[label])])?;
        northstar_control_faces::read_faces(
            pack,
            &mut room,
            script,
            &[[x, y + 1], [x + 1, y + 1]],
        )?;
        pack.data.maps.insert(id.to_owned(), room);
    }
    Ok(())
}

fn place(room: &mut MapModule, [x, y]: [u16; 2], from: u16, to: u16) -> Result<()> {
    let i = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2);
    let block = room.blocks.get_mut(i).context("missing fixture")?;
    ensure!(
        *block == from,
        "{} at {x},{y} expected {from:02x} found {block:02x}",
        room.id
    );
    *block = to;
    Ok(())
}

fn interior(room: &mut MapModule, floor: u16, [x, y]: [u16; 2]) -> Result<()> {
    let prop = 0x5f + 2 * floor;
    place(room, [x, y], 0x45, prop)?;
    place(room, [x + 2, y], 0x45, prop + 1)?;
    let width = usize::from(room.attributes.width);
    let prefix = format!("{}Panel", room.id);
    for event in &room.events.bg_events {
        if let Some(letter) = event.script.strip_prefix(&prefix) {
            let [link @ b'A'..=b'H'] = *letter.as_bytes() else {
                anyhow::bail!("unexpected pad {}", event.script);
            };
            let i = usize::from(event.y / 2) * width + usize::from(event.x / 2);
            ensure!(
                room.blocks[i] == 0x40 && event.x % 2 == 1 && event.y % 2 == 0,
                "misaligned {letter} pad"
            );
            room.blocks[i] = if link == b'A' {
                0x67
            } else {
                0x70 + u16::from(link - b'B')
            };
        }
    }
    // Different floor inlays delineate each room's main working area.
    for (i, block) in room.blocks.iter_mut().enumerate() {
        let (col, row) = (i % width, i / width);
        *block = match *block {
            0x44 | 0x4c | 0x51 | 0x55 => {
                let inset = match floor {
                    0 => {
                        (col == 5 && (5..=9).contains(&row))
                            || (row == 7 && (5..=11).contains(&col))
                    }
                    1 => (2..=5).contains(&col) && (3..=5).contains(&row) || row == 4 && col >= 9,
                    2 => {
                        (row == 6 && col < 9)
                            || (col == 7 && (2..=9).contains(&row))
                            || (row == 8 && col > 9)
                    }
                    _ => (col == 4 && (2..=9).contains(&row)) || (row == 7 && col >= 4),
                };
                if inset { 0x68 + floor } else { 0x57 + floor }
            }
            0x45 => 0x5b + floor,
            0x41..=0x43 | 0x49..=0x4b | 0x4e..=0x50 | 0x53..=0x54 => 0x6c + floor,
            0x40 => anyhow::bail!("unlabelled pad in {}", room.id),
            other => other,
        };
    }
    Ok(())
}
