//! Street corrections for the installed Headwaters city. Keep the compiled
//! modules and the split payloads used on return from an interior in sync.
use anyhow::Result;
use serde_json::Value;

use crate::{GameDataSet, MapModule};

const WIDTH: usize = 40;
const CRAFT: &str = "MN_SPX_FAIR_CRAFT_HOUSE";
const CITY: &str = "MN_ST_PAUL";

impl GameDataSet {
    pub(super) fn materialize_st_paul_streets(&mut self) -> Result<()> {
        let Some(city) = self.maps.get_mut("MnStPaul") else {
            return Ok(());
        };
        if city.attributes.tileset_name != "kanto_glacier_rail"
            || (city.attributes.width, city.attributes.height) != (40, 34)
            || city.blocks.len() != WIDTH * 34
        {
            return Ok(());
        }
        let Some(sheet) = self.tilesets.get("kanto_glacier_rail") else {
            return Ok(());
        };
        let matches = |key: &str, cells: [&str; 4]| {
            sheet
                .collision
                .get(key)
                .is_some_and(|row| row.as_slice() == cells)
        };
        if !matches("55", ["FLOOR"; 4]) || !matches("0a", ["FLOOR"; 4]) {
            return Ok(());
        }
        let mut changed = false;
        // Give the short, wide Capitol a real tree line and reopen the
        // north walk. The granite flight joins the surviving western stairs.
        let ridge = 2 * WIDTH + 19;
        let steps = 7 * WIDTH + 19;
        if matches("01", ["FLOOR"; 4])
            && matches("0f", ["WALL"; 4])
            && matches("05", ["LADDER"; 4])
            && city.blocks[ridge..ridge + 4] == [0x8f, 0x90, 0x91, 0x92]
            && city.blocks[ridge + WIDTH..ridge + WIDTH + 4] == [0x96, 0x97, 0x98, 0x99]
            && city.blocks[steps - 1..steps + 4] == [0x05, 0x13, 0x13, 0x13, 0x07]
            && city.events.warps.iter().any(|w| {
                (w.x, w.y) == (40, 11) && w.target_map == "MN_ST_PAUL_CAPITOL_HALL"
            })
        {
            city.blocks[ridge..ridge + 4].fill(0x01);
            city.blocks[ridge + WIDTH..ridge + WIDTH + 4].fill(0x0f);
            city.blocks[steps..steps + 2].fill(0x55);
            changed = true;
        }
        // The Exchange tower reaches the north street. The first slate
        // roof course east of it starts 36 px in, leaving a full 32 px lane.
        let lane = 14 * WIDTH + 17;
        if matches("01", ["FLOOR"; 4])
            && city.blocks[lane - 2..lane + 3] == [0x8c, 0x8d, 0x8d, 0x8d, 0x8e]
            && city.blocks[lane + WIDTH..lane + WIDTH + 3] == [0x94, 0x94, 0x95]
            && city.events.warps.iter().any(|w| {
                (w.x, w.y) == (32, 39) && w.target_map == "MN_SPX_LOWERTOWN_EXCHANGE"
            })
        {
            city.blocks[lane..lane + 3].fill(0x01);
            changed = true;
        }
        if matches("9c", ["WALL", "WALL", "WALL", "DOOR"])
            && matches("9d", ["WALL"; 4])
            && let Some(label) = &city.attributes.map_events_label
            && let Some(Value::Array(events)) = self.map_scripts.get_mut(label)
        {
            changed |= move_craft_house(city, events);
        }
        if changed && let Some(label) = &city.attributes.blocks_label {
            let bytes = city
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            self.map_blocks.insert(label.clone(), crate::encode_base64_bytes(&bytes));
        }
        Ok(())
    }
}

// Warp 19 enters the shop. Both of its exits still address city warp 20.
// Only retarget those two rows, leaving scripts and other city events intact.
fn move_craft_house(city: &mut MapModule, events: &mut [Value]) -> bool {
    let old = 12 * WIDTH + 8;
    let new = 9 * WIDTH + 12;
    let walk = 10 * WIDTH + 10;
    if city.blocks[old..old + 2] != [0x9c, 0x9d]
        || city.blocks[new..new + 2] != [0x0a; 2]
        || city.blocks[walk..walk + 4] != [0x0a; 4]
        || city.blocks[old + WIDTH] != 0x55
        || city.objects.iter().any(|o| matches!((o.x, o.y), (24..=27, 18..=20)))
        || city.events.warps.iter().any(|w| matches!((w.x, w.y), (24..=27, 18..=20)))
    {
        return false;
    }
    let Some(warps) = city.events.warps.get_mut(18..20) else {
        return false;
    };
    let Some(rows) = city.map_event_section_commands.get_mut(20..22) else {
        return false;
    };
    let Some(split) = events.get_mut(20..22) else {
        return false;
    };
    for (i, (target, id)) in [(CRAFT, 3), (CITY, 20)].into_iter().enumerate() {
        let warp = &warps[i];
        let y = 25 + i as u16;
        if (warp.index, warp.x, warp.y) != (19 + i as u16, 17, y)
            || warp.target_map != target
            || warp.target_warp_id != id
            || rows[i].command != "warp_event"
            || rows[i].args != ["17", &y.to_string(), target, &id.to_string()]
            || split[i]["command"] != "warp_event"
            || split[i]["args"] != serde_json::json!(rows[i].args)
        {
            return false;
        }
    }
    // Face south beside Festival Mail, with a two-square cross street to
    // the barn. Continue the west sidewalk and the brick lane independently.
    city.blocks.copy_within(old..old + 2, new);
    city.blocks[walk..walk + 4].fill(0x55);
    city.blocks[old..old + 2].copy_from_slice(&[0x0a, 0x55]);
    city.blocks[old + WIDTH] = 0x0a;
    for (i, warp) in warps.iter_mut().enumerate() {
        warp.x = 25;
        warp.y = 19 + i as u16;
        rows[i].args[0] = warp.x.to_string();
        rows[i].args[1] = warp.y.to_string();
        split[i]["args"] = serde_json::json!(rows[i].args);
    }
    true
}
