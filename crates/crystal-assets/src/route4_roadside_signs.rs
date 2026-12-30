//! Keep Rose Walk's two original readable boards beside, not on, its dry lanes.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};

use crate::GameDataSet;

const MAP: &str = "MnR04C00R00";
const BANK: &str = "mn_river_park";
const LAYOUT: &str = "data/tilesets/mn_river_park_metatiles.bin";
const COLLISION: &str = "data/tilesets/mn_river_park.json";
const EFFECTIVE: &str = "bb187f8c2dcecea2023da568e701cd6470bee23800109d02d8716ae9bfb96621";
const ORIGINAL_LAYOUT: &str = "48bf463952c2bef3ab2c097658eff98b3d2c57b33fa56a50ed930c1cd78850a5";
const VERGE: u16 = 0x73;
const SIGN: [u8; 16] = [2, 2, 0x45, 0x46, 2, 2, 0x55, 0x56, 2, 2, 2, 2, 2, 2, 2, 2];
const ROAD: [u8; 16] = [0, 0x16, 0, 0x16, 6, 0, 6, 0, 0, 0x16, 0, 0x16, 6, 0, 6, 0];
const ORIGINAL_SIGN: [u8; 16] = [
    0x45, 0x46, 0, 0x16, 0x55, 0x56, 6, 0, 0, 0x16, 0, 0x16, 6, 0, 6, 0,
];
const SITES: [(&str, [u16; 2], [u16; 2], [u16; 2]); 2] = [
    ("MN_R04_GARDEN_SIGN", [12, 8], [11, 12], [12, 12]),
    ("MN_R04_BRIDGE_SIGN", [36, 14], [35, 14], [36, 14]),
];
fn index([x, y]: [u16; 2]) -> usize {
    usize::from(y / 2) * 28 + usize::from(x / 2)
}

impl GameDataSet {
    /// Install the two sign relocations on the reviewed post-Rose-Walk map.
    /// Do not change a custom/new bank or an earlier raw park.
    pub fn materialize_route4_roadside_signs(
        &mut self,
        files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        let Some(room) = self.maps.get(MAP) else {
            return Ok(());
        };
        if room.attributes.tileset_name != BANK
            || (room.attributes.width, room.attributes.height) != (28, 18)
            || room.blocks.len() != 504
        {
            return Ok(());
        }
        let Ok(bytes) = room
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()
        else {
            return Ok(());
        };
        if format!("{:x}", Sha256::digest(&bytes)) != EFFECTIVE {
            return Ok(());
        }
        // The real Rose Walk visitors must already exist; do not modify its
        // earlier parent or any shared terrain sheet.
        ensure!(
            (3..=6).all(|i| room
                .objects
                .iter()
                .any(|a| a.script == format!("MN_R04_T{i:02}"))),
            "Route 4 wayfinding requires post-Rose-Walk actors"
        );
        ensure!(
            self.maps
                .values()
                .filter(|m| m.attributes.tileset_name == BANK)
                .count()
                == 1,
            "Route 4 wayfinding must use a private sheet"
        );
        let mut room = room.clone();
        let bank = self
            .tilesets
            .get(BANK)
            .context("Route 4 wayfinding collision")?;
        let layout = files
            .get(LAYOUT)
            .context("Route 4 wayfinding native drawings")?;
        ensure!(
            layout.len() == usize::from(VERGE) * 16
                && format!("{:x}", Sha256::digest(layout)) == ORIGINAL_LAYOUT
                && layout[16..32] == ROAD
                && layout[32..48] == [2; 16]
                && layout[0x15 * 16..0x16 * 16] == ORIGINAL_SIGN,
            "Route 4 wayfinding bank preimage"
        );
        ensure!(
            bank.collision["01"] == ["FLOOR"; 4]
                && bank.collision["02"] == ["FLOOR"; 4]
                && bank.collision["15"] == ["WALL", "FLOOR", "FLOOR", "FLOOR"]
                && !bank.collision.contains_key("73"),
            "Route 4 wayfinding collision preimage"
        );
        let art = |b| &layout[usize::from(b) * 16..(usize::from(b) + 1) * 16];
        let mut authored = [2; 16];
        for (dst, src) in [(2, 0), (3, 1), (6, 4), (7, 5)] {
            authored[dst] = art(0x15u16)[src];
        }
        ensure!(authored == SIGN, "Route 4 sign glyph recipe");
        for (script, old, new, read) in SITES {
            let i = index(old);
            let j = index(new);
            ensure!(
                room.blocks[i] == 0x15
                    && room.blocks[j] == 2
                    && !room
                        .events
                        .warps
                        .iter()
                        .any(|e| [e.x, e.y] == new || [e.x, e.y] == old)
                    && !room
                        .events
                        .coord_events
                        .iter()
                        .any(|e| [e.x, e.y] == new || [e.x, e.y] == old)
                    && !room
                        .objects
                        .iter()
                        .any(|e| [e.x, e.y] == new || [e.x, e.y] == old)
                    && !room.events.bg_events.iter().any(|e| [e.x, e.y] == new)
                    && !room
                        .script_block_changes
                        .iter()
                        .any(|e| matches!(index([e.x,e.y]), k if k == i || k == j)),
                "occupied Route 4 roadside sign: {script}"
            );
            ensure!(
                read == old || room.blocks[index(read)] == 1,
                "Route 4 roadside approach is not on the dry lane"
            );
            let matches = room
                .events
                .bg_events
                .iter()
                .filter(|e| e.script == script)
                .count();
            ensure!(matches == 1, "ambiguous Route 4 sign: {script}");
            let event = room
                .events
                .bg_events
                .iter_mut()
                .find(|e| e.script == script)
                .context(script)?;
            ensure!(
                [event.x, event.y] == old && event.event_type == "BGEVENT_READ",
                "Route 4 sign preimage: {script}"
            );
            [event.x, event.y] = new;
            let original = [
                old[0].to_string(),
                old[1].to_string(),
                "BGEVENT_READ".into(),
                script.into(),
            ];
            let row = room
                .map_event_section_commands
                .iter_mut()
                .find(|r| r.command == "bg_event" && r.args == original)
                .with_context(|| format!("native Route 4 sign row {script}"))?;
            row.args[0] = new[0].to_string();
            row.args[1] = new[1].to_string();
            room.blocks[i] = 1;
            room.blocks[j] = VERGE;
        }
        let collision = &mut self
            .tilesets
            .get_mut(BANK)
            .context("Route 4 wayfinding collision")?
            .collision;
        collision.insert(
            "73".into(),
            ["FLOOR", "WALL", "FLOOR", "FLOOR"]
                .map(str::to_owned)
                .to_vec(),
        );
        files
            .get_mut(LAYOUT)
            .context("Route 4 wayfinding drawings")?
            .extend_from_slice(&SIGN);
        files.insert(COLLISION.into(), serde_json::to_vec(collision)?);
        self.maps.insert(MAP.into(), room);
        // A single effective source serves actual movement, rendering and the
        // exported Guide's map/program view.
        self.publish_approach(MAP)
    }
}
