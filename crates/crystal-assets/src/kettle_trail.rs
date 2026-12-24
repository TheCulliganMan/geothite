//! Walk all the way up the Cedar Approach before entering Devil's Kettle.
//! Floor crossings use coordinate scripts. The numbered warps also give
//! other map consumers the same pair of destinations.

use anyhow::{Context, Result};
use serde_json::json;

use crate::{GameDataSet, MapModule};

const CEDAR: &str = "MnMaraisCedarApproach";
const KETTLE: &str = "MnDevilsKettle";
const ENTRY: &str = "MnKettleTrailEntry";
const EXIT: &str = "MnKettleTrailExit";
const CEDAR_ID: &str = "MN_MARAIS_CEDAR_APPROACH";
const KETTLE_ID: &str = "MN_DEVILS_KETTLE";
const SUMMIT: u16 = 4;
const RETURN: (u16, u16) = (12, SUMMIT + 1);

impl GameDataSet {
    /// Extend both lanes into the cedar cut and open the lower return lane.
    /// Keep the Shore Gate, Lodge and encounter scripts at their existing IDs.
    ///
    /// # Errors
    /// Returns an error if an installed event cannot be updated or published.
    pub fn materialize_kettle_trail(&mut self) -> Result<()> {
        let (Some(cedar), Some(kettle)) = (self.maps.get(CEDAR), self.maps.get(KETTLE)) else {
            return Ok(());
        };
        if !original_trail(cedar, kettle) {
            return Ok(());
        }
        for room in [cedar, kettle] {
            let Some(sheet) = self.tilesets.get(&room.attributes.tileset_name) else {
                return Ok(());
            };
            if !sheet.collision.get("01").is_some_and(|c| c.as_slice() == ["FLOOR"; 4])
                || !sheet.collision.get("82").is_some_and(|c| {
                    c.as_slice() == ["FLOOR", "FLOOR", "FLOOR", "WALL"]
                })
            {
                return Ok(());
            }
        }

        let cedar = self.maps.get_mut(CEDAR).context("Cedar Approach")?;
        // The flat lead-in continues to the lodge path. Keep the two patches
        // of wild grass beside it. Every former walking square stays open.
        for y in 2..=6 {
            cedar.blocks[y * 25 + 6] = 0x01;
        }
        cedar.blocks[5 * 25 + 5] = 0x01;
        cedar.blocks[6 * 25 + 4..6 * 25 + 6].fill(0x03);
        for warp in &mut cedar.events.warps[8..10] {
            warp.y = SUMMIT;
        }
        let anchor = &mut cedar.events.warps[10];
        (anchor.x, anchor.y) = RETURN;
        for event in &mut cedar.events.coord_events {
            if event.script_name == ENTRY {
                event.y = SUMMIT;
            }
        }
        for row in &mut cedar.map_event_section_commands {
            match row.command.as_str() {
                "warp_event" if row.args.get(2).is_some_and(|dest| dest == KETTLE_ID) => {
                    row.args[1] = SUMMIT.to_string();
                }
                "warp_event" if row.args == ["14", "9", CEDAR_ID, "11"] => {
                    row.args[0] = RETURN.0.to_string();
                    row.args[1] = RETURN.1.to_string();
                }
                "coord_event" if row.args.get(3).is_some_and(|name| name == ENTRY) => {
                    row.args[1] = SUMMIT.to_string();
                }
                _ => {}
            }
        }

        let kettle = self.maps.get_mut(KETTLE).context("Devil's Kettle")?;
        // The old southeast rock boxed in (28,33) behind the upper trigger.
        kettle.blocks[16 * 20 + 14] = 0x01;
        let command = kettle.script_map_commands.iter_mut()
            .find(|op| op.source_script == EXIT && op.command == "warp")
            .context("Cedar return command")?;
        command.x = Some(RETURN.0);
        command.y = Some(RETURN.1);
        let script = kettle.scripts.get_mut(EXIT).context("Cedar return script")?;
        script[0]["args"] = json!([CEDAR_ID, RETURN.0.to_string(), RETURN.1.to_string()]);
        self.publish_approach(CEDAR)?;
        self.publish_approach(KETTLE)
    }
}

fn original_trail(cedar: &MapModule, kettle: &MapModule) -> bool {
    let warp = |room: &MapModule, id: usize, tile, target: &str, landing| {
        room.events.warps.get(id - 1).is_some_and(|w| {
            (w.x, w.y) == tile && w.target_map == target && w.target_warp_id == landing
        })
    };
    let trigger = |room: &MapModule, tile, script: &str| {
        room.events.coord_events.iter().any(|event| {
            (event.x, event.y) == tile && event.scene_id == "-1" && event.script_name == script
        })
    };
    let jump = |room: &MapModule, script: &str, target: &str, tile| {
        room.script_map_commands.iter().any(|op| {
            op.source_script == script && op.command_index == 0 && op.command == "warp"
                && op.target_map.as_deref() == Some(target) && op.x.zip(op.y) == Some(tile)
        })
    };
    cedar.attributes.tileset_name == "mn_mothlight_exterior"
        && (cedar.attributes.width, cedar.attributes.height) == (25, 12)
        && cedar.blocks.len() == 25 * 12
        && [2, 3, 4, 5, 6].map(|y| cedar.blocks[y * 25 + 6]) == [5, 5, 0x82, 3, 5]
        && cedar.blocks[5 * 25 + 5] == 3
        && cedar.blocks[6 * 25 + 4..6 * 25 + 6] == [5, 5]
        && kettle.attributes.tileset_name == "mn_north_shore"
        && (kettle.attributes.width, kettle.attributes.height) == (20, 18)
        && kettle.blocks.get(16 * 20 + 14) == Some(&0x82)
        && warp(cedar, 11, (14, 9), CEDAR_ID, 11)
        && warp(kettle, 3, (30, 32), KETTLE_ID, 3)
        && jump(cedar, ENTRY, KETTLE, (30, 32))
        && jump(kettle, EXIT, CEDAR, (14, 9))
        && kettle.scripts.get(EXIT).is_some_and(|ops| {
            ops[0]["command"] == "warp" && ops[0]["args"] == json!([CEDAR_ID, "14", "9"])
        })
        && (0..2).all(|lane| {
            let entry = (12 + lane, 8);
            let exit = (28, 32 + lane);
            warp(cedar, 9 + usize::from(lane), entry, KETTLE_ID, 3)
                && warp(kettle, 1 + usize::from(lane), exit, CEDAR_ID, 11)
                && trigger(cedar, entry, ENTRY)
                && trigger(kettle, exit, EXIT)
        })
}
