//! Move the two Detroit signs out of the beach gate and north arrival lane.
use std::collections::BTreeMap;

use anyhow::{Context, Result};

use crate::{GameDataSet, MapModule};

const MAP: &str = "MnDetroitLakes";
const BANK: &str = "mn_detroit_lakes_glacier_rail";
const NEW_BLOCK: u16 = 0xa4;
const SIGN_ART: [u8; 16] = [0x4e, 0x4f, 6, 6, 0x5e, 0x5f, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6];
const VERGE_ART: [u8; 16] = [0x4e, 0x4f, 5, 5, 0x5e, 0x5f, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5];
const SITES: [(&str, [u16; 2], [u16; 2]); 2] = [
    ("MN_DETROIT_BEACH_SIGN", [18, 20], [22, 20]),
    ("MN_DETROIT_NORTH_SIGN", [26, 4], [28, 4]),
];
fn index([x, y]: [u16; 2]) -> usize {
    usize::from(y / 2) * 24 + usize::from(x / 2)
}
fn exact_sites(room: &MapModule) -> bool {
    if room.attributes.tileset_name != BANK
        || (room.attributes.width, room.attributes.height) != (24, 18)
        || room.blocks.len() != 24 * 18
        || room.blocks.contains(&NEW_BLOCK)
        || u16::from(room.attributes.border_block) == NEW_BLOCK
    {
        return false;
    }
    // The other three quadrants keep their original FLOOR permissions. In
    // particular the northern ranger's arrival movement along y=5 stays open.
    for (label, old, new) in SITES {
        if room.blocks[index(old)] != 0x45 || room.blocks[index(new)] != 2 {
            return false;
        }
        let events = room
            .events
            .bg_events
            .iter()
            .filter(|e| e.script == label)
            .collect::<Vec<_>>();
        let rows = room
            .map_event_section_commands
            .iter()
            .filter(|r| r.command == "bg_event" && r.args.get(3).is_some_and(|s| s == label))
            .collect::<Vec<_>>();
        if events.len() != 1
            || [events[0].x, events[0].y] != old
            || events[0].event_type != "BGEVENT_READ"
            || rows.len() != 1
            || rows[0].args
                != [
                    old[0].to_string(),
                    old[1].to_string(),
                    "BGEVENT_READ".into(),
                    label.into(),
                ]
        {
            return false;
        }
        let changed = |x, y| [x, y] == old || [x, y] == new;
        if room
            .events
            .bg_events
            .iter()
            .any(|e| e.script != label && changed(e.x, e.y))
            || room.events.warps.iter().any(|e| changed(e.x, e.y))
            || room.events.coord_events.iter().any(|e| changed(e.x, e.y))
            || room.objects.iter().any(|e| changed(e.x, e.y))
            || room.script_block_changes.iter().any(|e| {
                index([e.x, e.y]) == index(old)
                    || index([e.x, e.y]) == index(new)
                    || e.block_id == NEW_BLOCK
            })
        {
            return false;
        }
    }
    // Exact original two-cell fence gap and north gate. No widening over
    // forest, railing, water, warp or encounter grass is authorized.
    room.blocks[10 * 24 + 8] == 0x41
        && room.blocks[10 * 24 + 10] == 0x41
        && room.blocks[9 * 24 + 9] == 1
        && room.blocks[11 * 24 + 9] == 1
        && room.blocks[2 * 24 + 12] == 1
}

impl GameDataSet {
    /// Restore the beach and north arrival lane, placing each board on the
    /// neighboring grass. Append one local sign-backed metatile (no new pixels).
    /// The shipped native preimages must match; custom edits are unaffected.
    ///
    /// # Errors
    /// Returns an error if reviewed map/catalog publication cannot complete.
    pub fn materialize_detroit_roadside_signs(
        &mut self,
        files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        let Some(room) = self.maps.get(MAP) else {
            return Ok(());
        };
        if !exact_sites(room)
            || self
                .maps
                .values()
                .any(|m| m.id != MAP && m.attributes.tileset_name == BANK)
        {
            return Ok(());
        }
        let Some(bank) = self.tilesets.get(BANK) else {
            return Ok(());
        };
        let key = format!("data/tilesets/{BANK}_metatiles.bin");
        let Some(art) = files.get(&key) else {
            return Ok(());
        };
        if art.len() != usize::from(NEW_BLOCK) * 16
            || bank.collision.len() != usize::from(NEW_BLOCK)
            || bank.collision.contains_key("a4")
            || art[0x45 * 16..0x46 * 16] != SIGN_ART
            || art[16..32] != [6; 16]
            || art[32..48] != [5; 16]
            || !bank
                .collision
                .get("45")
                .is_some_and(|row| row == &["WALL", "FLOOR", "FLOOR", "FLOOR"])
            || !bank
                .collision
                .get("01")
                .is_some_and(|row| row == &["FLOOR"; 4])
            || !bank
                .collision
                .get("02")
                .is_some_and(|row| row == &["FLOOR"; 4])
        {
            return Ok(());
        }
        let roles = bank.collision["45"].clone();
        let bank = self
            .tilesets
            .get_mut(BANK)
            .context("Detroit road sign bank")?;
        bank.collision.insert("a4".into(), roles);
        files.insert(
            format!("data/tilesets/{BANK}.json"),
            serde_json::to_vec(&bank.collision)?,
        );
        files
            .get_mut(&key)
            .context("Detroit sign layout")?
            .extend(VERGE_ART);
        let room = self.maps.get_mut(MAP).context("Detroit sign map")?;
        for (label, old, new) in SITES {
            room.blocks[index(old)] = 1;
            room.blocks[index(new)] = NEW_BLOCK;
            let event = room
                .events
                .bg_events
                .iter_mut()
                .find(|e| e.script == label)
                .context("Detroit sign event")?;
            [event.x, event.y] = new;
            let row = room
                .map_event_section_commands
                .iter_mut()
                .find(|r| r.command == "bg_event" && r.args.get(3).is_some_and(|s| s == label))
                .context("Detroit sign command")?;
            row.args[0] = new[0].to_string();
            row.args[1] = new[1].to_string();
        }
        self.publish_approach(MAP)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires verified Detroit via CRYSTAL_INTERIOR_PACK"]
    fn detroit_two_roadside_signs_restore_original_gate_and_ranger_lane() {
        let path = std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("Detroit pack");
        let loaded = crate::read_loaded_verified_compiled_game_pack(std::path::Path::new(&path))
            .expect("verified pack");
        let pack = loaded.pack();
        let mut data = pack.data.clone();
        let mut files = pack.runtime_files.clone();
        let mut expected = pack.data.maps[MAP].clone();
        assert!(exact_sites(&expected));
        data.materialize_detroit_roadside_signs(&mut files).unwrap();
        for (label, old, new) in SITES {
            expected.blocks[index(old)] = 1;
            expected.blocks[index(new)] = NEW_BLOCK;
            let event = expected
                .events
                .bg_events
                .iter_mut()
                .find(|e| e.script == label)
                .unwrap();
            [event.x, event.y] = new;
            let row = expected
                .map_event_section_commands
                .iter_mut()
                .find(|r| r.command == "bg_event" && r.args.get(3).is_some_and(|s| s == label))
                .unwrap();
            row.args[0] = new[0].to_string();
            row.args[1] = new[1].to_string();
        }
        assert_eq!(data.maps[MAP], expected);
        assert!(
            data.maps
                .iter()
                .all(|(id, room)| id == MAP || pack.data.maps.get(id) == Some(room))
        );
        let mut tilesets = pack.data.tilesets.clone();
        let bank = tilesets.get_mut(BANK).unwrap();
        bank.collision
            .insert("a4".into(), bank.collision["45"].clone());
        assert_eq!(data.tilesets, tilesets);
        let mut expected_files = pack.runtime_files.clone();
        expected_files
            .get_mut(&format!("data/tilesets/{BANK}_metatiles.bin"))
            .unwrap()
            .extend(VERGE_ART);
        expected_files.insert(
            format!("data/tilesets/{BANK}.json"),
            serde_json::to_vec(&tilesets[BANK].collision).unwrap(),
        );
        assert_eq!(files, expected_files);
        let label = expected.attributes.blocks_label.as_ref().unwrap();
        assert_eq!(
            crate::decode_base64_bytes(&data.map_blocks[label]).unwrap(),
            expected.blocks.iter().map(|&v| v as u8).collect::<Vec<_>>()
        );
        let mut expected_scripts = pack.data.map_scripts.clone();
        let event_rows = expected_scripts
            .get_mut(expected.attributes.map_events_label.as_ref().unwrap())
            .unwrap()
            .as_array_mut()
            .unwrap();
        for (label, _, new) in SITES {
            let row = event_rows
                .iter_mut()
                .find(|r| r["command"] == "bg_event" && r["args"][3] == label)
                .unwrap();
            row["args"][0] = serde_json::json!(new[0].to_string());
            row["args"][1] = serde_json::json!(new[1].to_string());
        }
        assert_eq!(data.map_scripts, expected_scripts);
        assert_eq!(data.npcs, pack.data.npcs);
        // A single occupied destination must leave both boards and the bank untouched.
        let mut blocked = pack.data.clone();
        let mut intact = pack.runtime_files.clone();
        let map = blocked.maps.get_mut(MAP).unwrap();
        map.objects[0].x = 28;
        map.objects[0].y = 4;
        let before = map.clone();
        blocked
            .materialize_detroit_roadside_signs(&mut intact)
            .unwrap();
        assert_eq!(blocked.maps[MAP], before);
        assert_eq!(intact, pack.runtime_files);
    }
}
