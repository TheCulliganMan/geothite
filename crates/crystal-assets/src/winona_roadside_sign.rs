//! Keep Winona's town board on the actual grass verge, not the two-cell lane.
use std::collections::BTreeMap;

use anyhow::{Context, Result};

use crate::{GameDataSet, MapModule};

const MAP: &str = "MnWinona";
const BANK: &str = "johto_glacier_rail";
const SIGN: &str = "MnWTownSign";
const OLD: [u16; 2] = [14, 16];
const NEW: [u16; 2] = [12, 16];
const OLD_BLOCK: usize = 8 * 16 + 7;
const NEW_BLOCK: usize = 8 * 16 + 6;
const SIGN_ART: [u8; 16] = [
    0x4e, 0x4f, 0x7c, 0x59, 0x5e, 0x5f, 0x7c, 0x59, 0x58, 0x7c, 0x7c, 0x59, 0x58, 0x7c, 0x7c, 0x59,
];
const ROAD_ART: [u8; 16] = [
    0x58, 0x7c, 0x7c, 0x59, 0x58, 0x7c, 0x7c, 0x59, 0x58, 0x7c, 0x7c, 0x59, 0x58, 0x7c, 0x7c, 0x59,
];
const VERGE_ART: [u8; 16] = [0x4e, 0x4f, 5, 5, 0x5e, 0x5f, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5];

fn guarded_square(x: u16, y: u16) -> bool {
    (12..16).contains(&x) && (16..18).contains(&y)
}

fn exact_site(room: &MapModule) -> bool {
    if (room.attributes.width, room.attributes.height) != (16, 14)
        || room.attributes.tileset_name != BANK
        || room.blocks.len() != 16 * 14
        || room.blocks[OLD_BLOCK] != 0xc0
        || room.blocks[NEW_BLOCK] != 2
        || room.blocks[7 * 16 + 7] != 0xb1
        || room.blocks.iter().filter(|&&block| block == 0xc0).count() != 1
        || room.attributes.border_block == 0xc0
    {
        return false;
    }
    let sign = room
        .events
        .bg_events
        .iter()
        .filter(|event| event.script == SIGN)
        .collect::<Vec<_>>();
    let wire = room
        .map_event_section_commands
        .iter()
        .filter(|row| {
            row.command == "bg_event" && row.args.get(3).is_some_and(|label| label == SIGN)
        })
        .collect::<Vec<_>>();
    sign.len() == 1
        && [sign[0].x, sign[0].y] == OLD
        && sign[0].event_type == "BGEVENT_READ"
        && wire.len() == 1
        && wire[0].args == ["14", "16", "BGEVENT_READ", SIGN]
        && !room
            .events
            .bg_events
            .iter()
            .any(|event| event.script != SIGN && guarded_square(event.x, event.y))
        && !room
            .events
            .coord_events
            .iter()
            .any(|event| guarded_square(event.x, event.y))
        && !room
            .events
            .warps
            .iter()
            .any(|warps| guarded_square(warps.x, warps.y))
        && !room
            .objects
            .iter()
            .any(|actor| guarded_square(actor.x, actor.y))
        && !room
            .script_block_changes
            .iter()
            .any(|change| guarded_square(change.x, change.y) || change.block_id == 0xc0)
}

impl GameDataSet {
    /// Move the original Winona notice from the uninterrupted brick lane to
    /// its west lawn, leaving the original interaction script and bank intact.
    /// Only the reviewed native preimages qualify; unrelated editions/custom
    /// packs retain their own placement and art.
    ///
    /// # Errors
    /// Returns an error if a reviewed map payload cannot be republished.
    pub fn materialize_winona_roadside_sign(
        &mut self,
        files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        let Some(room) = self.maps.get(MAP) else {
            return Ok(());
        };
        if !exact_site(room)
            || self
                .maps
                .values()
                .any(|other| other.id != MAP && other.attributes.tileset_name == BANK)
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
        if art.len() != 207 * 16
            || art[0xc0 * 16..0xc1 * 16] != SIGN_ART
            || art[0xb1 * 16..0xb2 * 16] != ROAD_ART
            || art[2 * 16..3 * 16] != [5; 16]
            || !bank
                .collision
                .get("c0")
                .is_some_and(|row| row == &["WALL", "FLOOR", "FLOOR", "FLOOR"])
            || !bank
                .collision
                .get("b1")
                .is_some_and(|row| row == &["FLOOR"; 4])
            || !bank
                .collision
                .get("02")
                .is_some_and(|row| row == &["FLOOR"; 4])
        {
            return Ok(());
        }
        let room = self.maps.get_mut(MAP).context("Winona sign map")?;
        room.blocks[OLD_BLOCK] = 0xb1;
        room.blocks[NEW_BLOCK] = 0xc0;
        let event = room
            .events
            .bg_events
            .iter_mut()
            .find(|event| event.script == SIGN)
            .context("Winona sign event")?;
        [event.x, event.y] = NEW;
        let row = room
            .map_event_section_commands
            .iter_mut()
            .find(|row| {
                row.command == "bg_event" && row.args.get(3).is_some_and(|label| label == SIGN)
            })
            .context("Winona sign wire")?;
        row.args[0] = NEW[0].to_string();
        row.args[1] = NEW[1].to_string();
        files.get_mut(&key).context("Winona sign atlas")?[0xc0 * 16..0xc1 * 16]
            .copy_from_slice(&VERGE_ART);
        self.publish_approach(MAP)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires authenticated packed Winona via CRYSTAL_INTERIOR_PACK"]
    fn winona_roadside_sign_reuses_only_local_lawn_and_restores_both_paved_lanes() {
        let path = std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("Winona pack");
        let loaded = crate::read_loaded_verified_compiled_game_pack(std::path::Path::new(&path))
            .expect("verified pack");
        let pack = loaded.pack();
        let mut data = pack.data.clone();
        let mut files = pack.runtime_files.clone();
        let before = data.maps[MAP].clone();
        assert!(exact_site(&before));
        data.materialize_winona_roadside_sign(&mut files).unwrap();
        let after = &data.maps[MAP];
        assert_eq!(after.blocks[OLD_BLOCK], 0xb1);
        assert_eq!(after.blocks[NEW_BLOCK], 0xc0);
        let mut expected = before.clone();
        expected.blocks[OLD_BLOCK] = 0xb1;
        expected.blocks[NEW_BLOCK] = 0xc0;
        let event = expected
            .events
            .bg_events
            .iter_mut()
            .find(|e| e.script == SIGN)
            .unwrap();
        [event.x, event.y] = NEW;
        let wire = expected
            .map_event_section_commands
            .iter_mut()
            .find(|r| r.command == "bg_event" && r.args.get(3).is_some_and(|label| label == SIGN))
            .unwrap();
        wire.args[0] = "12".into();
        assert_eq!(&expected, after);
        assert_eq!(data.tilesets, pack.data.tilesets);
        let key = format!("data/tilesets/{BANK}_metatiles.bin");
        let mut expected_art = pack.runtime_files.clone();
        expected_art.get_mut(&key).unwrap()[0xc0 * 16..0xc1 * 16].copy_from_slice(&VERGE_ART);
        assert_eq!(files, expected_art);
        assert!(
            data.maps
                .iter()
                .all(|(id, room)| id == MAP || pack.data.maps.get(id) == Some(room))
        );
        let label = after.attributes.blocks_label.as_ref().unwrap();
        let payload = crate::decode_base64_bytes(&data.map_blocks[label])
            .expect("mirrored native map blocks");
        assert_eq!(payload[OLD_BLOCK], 0xb1);
        assert_eq!(payload[NEW_BLOCK], 0xc0);
        let event_label = after.attributes.map_events_label.as_ref().unwrap();
        let mut expected_scripts = pack.data.map_scripts.clone();
        let event_rows = expected_scripts
            .get_mut(event_label)
            .unwrap()
            .as_array_mut()
            .unwrap();
        let split_row = event_rows
            .iter_mut()
            .find(|row| row["command"] == "bg_event" && row["args"][3] == SIGN)
            .unwrap();
        split_row["args"][0] = serde_json::json!("12");
        assert_eq!(data.map_scripts, expected_scripts);
        assert_eq!(data.npcs, pack.data.npcs);
        let mut expected_blocks = pack.data.map_blocks.clone();
        expected_blocks.insert(label.clone(), crate::encode_base64_bytes(&payload));
        assert_eq!(data.map_blocks, expected_blocks);
        let mut occupied = pack.data.clone();
        let mut original_files = pack.runtime_files.clone();
        let blocked = occupied.maps.get_mut(MAP).unwrap();
        blocked.objects[0].x = 12;
        blocked.objects[0].y = 16;
        let blocked_before = blocked.clone();
        occupied
            .materialize_winona_roadside_sign(&mut original_files)
            .unwrap();
        assert_eq!(occupied.maps[MAP], blocked_before);
        assert_eq!(original_files, pack.runtime_files);
    }
}
