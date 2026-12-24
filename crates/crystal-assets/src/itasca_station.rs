//! Route 14 and Lake Itasca meet inside the East Contact Station.

use anyhow::{Context, Result};

use super::disconnect;
use crate::{GameDataSet, MapModule};

#[path = "itasca_trails.rs"]
mod trails;

const LAKE: &str = "MnLakeItasca";
const ROAD: &str = "MnR14C00R00";
const GATE: &str = "MnItascaGatehouse";

impl GameDataSet {
    /// Close the direct connection only on the paired, two-lane station layout.
    /// The original four exit mats, eight numbered anchors and all scripts stay put.
    ///
    /// # Errors
    /// Returns an error if a changed map cannot be written to the block catalog.
    pub fn materialize_itasca_gate(&mut self) -> Result<()> {
        let (Some(lake), Some(road), Some(gate)) =
            (self.maps.get(LAKE), self.maps.get(ROAD), self.maps.get(GATE))
        else {
            return Ok(());
        };
        if lake.attributes.tileset_name != "mn_headwaters"
            || road.attributes.tileset_name != "mn_itasca_thaw"
            || gate.attributes.tileset_name != "gate"
            || (lake.attributes.width, lake.attributes.height) != (24, 24)
            || (road.attributes.width, road.attributes.height) != (32, 24)
            || (gate.attributes.width, gate.attributes.height) != (5, 4)
            || !lake.attributes.connections.iter().any(|c| {
                c.direction == "east" && c.target_map == ROAD && c.offset == -9
            })
            || !road.attributes.connections.iter().any(|c| {
                c.direction == "west" && c.target_map == LAKE && c.offset == 9
            })
            || !trails::PARK.iter().all(|row| row.matches(lake))
            || !trails::ROAD.iter().all(|row| row.matches(road))
            || !self.paired_station(lake, road, gate)
        {
            return Ok(());
        }

        for (name, other, edits) in [(LAKE, ROAD, trails::PARK), (ROAD, LAKE, trails::ROAD)] {
            let room = self.maps.get_mut(name).context("Itasca approach")?;
            for row in edits {
                row.apply(room);
            }
            disconnect(room, other);
            self.map_attributes.insert(name.to_owned(), room.attributes.clone());
            let label = room.attributes.blocks_label.as_ref().context("Itasca block label")?;
            let bytes = room.blocks.iter().copied().map(u8::try_from).collect::<Result<Vec<_>, _>>()?;
            self.map_blocks.insert(label.clone(), crate::encode_base64_bytes(&bytes));
        }
        Ok(())
    }

    /// Return the previous metatile at a changed walking square for old saves.
    /// Custom layouts and unchanged walking squares have no migration.
    pub fn itasca_previous_block(&self, map: &str, x: u16, y: u16) -> Option<u16> {
        let room = self.maps.get(map)?;
        let (rows, other) = match map {
            LAKE => (trails::PARK, ROAD),
            ROAD => (trails::ROAD, LAKE),
            _ => return None,
        };
        if room.attributes.connections.iter().any(|link| link.target_map == other) {
            return None;
        }
        rows.iter().find_map(|strip| strip.previous(room, x, y))
    }

    fn paired_station(&self, lake: &MapModule, road: &MapModule, gate: &MapModule) -> bool {
        let west = ["WARP_CARPET_LEFT", "FLOOR", "WARP_CARPET_LEFT", "FLOOR"];
        let east = ["FLOOR", "WARP_CARPET_RIGHT", "FLOOR", "WARP_CARPET_RIGHT"];
        let matches = |map: &MapModule, x: u16, y: u16, expected: [&str; 4]| {
            let i = usize::from(y / 2 * map.attributes.width + x / 2);
            let Some(block) = map.blocks.get(i) else { return false };
            self.tilesets.get(&map.attributes.tileset_name)
                .and_then(|ts| ts.collision.get(&format!("{block:02x}")))
                .is_some_and(|cells| cells.as_slice() == expected)
        };
        if !matches(lake, 43, 24, east) || !matches(road, 4, 42, west)
            || !matches(gate, 0, 4, west) || !matches(gate, 9, 4, east)
        {
            return false;
        }
        // One-based warp IDs. Each lane has an active directional carpet
        // and a separate floor anchor in each map.
        for (outside, x, y, step, mat, inner, first) in
            [(lake, 43, 24, 42, 0, 1, 1), (road, 4, 42, 5, 9, 8, 3)]
        {
            for lane in 0..2 {
                let exit = first + lane;
                if !warp(outside, 1 + lane, (x, y + lane), gate, exit + 4)
                    || !warp(outside, 3 + lane, (step, y + lane), outside, 3 + lane)
                    || !warp(gate, exit, (mat, 4 + lane), outside, 3 + lane)
                    || !warp(gate, exit + 4, (inner, 4 + lane), outside, 3 + lane)
                {
                    return false;
                }
            }
        }
        true
    }
}

fn warp(room: &MapModule, id: u16, tile: (u16, u16), dest: &MapModule, anchor: u16) -> bool {
    room.events.warps.get(usize::from(id - 1)).is_some_and(|w| {
        w.index == id && (w.x, w.y) == tile
            && Some(w.target_map_constant.as_str()) == dest.attributes.map_constant.as_deref()
            && i32::from(w.target_warp_id) == i32::from(anchor)
    })
}
