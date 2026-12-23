//! Extend only the shipped Brainerd. Keep both the compiled town and the
//! split event table used by returning door warps at the same revision.
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use crystal_core::map::{MapAttributes, ObjectEvent};
use crystal_core::world::map::RuntimeMapMetadata;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::timber_interiors::brainerd::{CAFE, HOMES, Home};
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

const TOWN: &str = "MnBrainerd";
const CITY: &str = "MN_BRAINERD";
const STATION: &str = "MN_BRAINERD_RANGER_STATION";
const DRINKS: &str = "MART_MN_MP_MARKET_SNACK";
const BLOCK_HASH: &str = "ced68a848c684915d0b5d578a35982142aad3c939220aaca14bf52ed9c119b29";
const WIDTH: usize = 32;

#[cfg(test)]
#[path = "brainerd_doors.rs"]
mod doors;

// Block coordinates. Only pine blocks become walls. Paths open the grove
// or pave lawn, preserving the four roads out of town and the pier scene.
fn streets(blocks: &mut [u8]) {
    // A side street from Route 7, with two short cuts past the camp sign.
    blocks[5 * WIDTH + 6..5 * WIDTH + 16].fill(0x01);
    for x in [7, 10, 13] {
        blocks[6 * WIDTH + x] = 0x01;
    }
    // Carry the lane behind the terrace house up to the main road.
    // Its front step shares the gym walk, clear of the stair landing.
    blocks[15 * WIDTH + 10] = 0x01;
    // A dogleg from the crossroads to the water tower, with a return
    // walk past the outfitter instead of a dead end behind the houses.
    blocks[17 * WIDTH + 17..17 * WIDTH + 21].fill(0x01);
    blocks[16 * WIDTH + 20..16 * WIDTH + 25].fill(0x01);
    blocks[18 * WIDTH + 20] = 0x01;
    blocks[15 * WIDTH + 23] = 0x04;
    blocks[17 * WIDTH + 21] = 0x04;
    for home in HOMES {
        let (x, y) = home.door;
        let at = usize::from(y / 2) * WIDTH + usize::from(x / 2);
        blocks[at - WIDTH..at - WIDTH + 2].copy_from_slice(&[0x95, 0x96]);
        blocks[at..at + 2].copy_from_slice(&[0x97, 0x98]);
        blocks[at + WIDTH] = 0x01;
    }
}

fn warp(x: u16, y: u16, target: &str, index: usize) -> Value {
    command(
        "warp_event",
        &[&x.to_string(), &y.to_string(), target, &index.to_string()],
    )
}

fn vacant(city: &MapModule, x: u16, y: u16) -> bool {
    let occupied = |a, b| (x..x + 4).contains(&a) && (y..y + 5).contains(&b);
    !city.objects.iter().any(|a| occupied(a.x, a.y))
        && !city.events.bg_events.iter().any(|e| occupied(e.x, e.y))
        && !city.events.coord_events.iter().any(|e| occupied(e.x, e.y))
        && !city.events.warps.iter().any(|w| occupied(w.x, w.y))
        && !city.script_block_changes.iter().any(|c| occupied(c.x, c.y))
}

impl GameDataSet {
    pub(super) fn materialize_brainerd_streets(&mut self) -> Result<()> {
        let Some(city) = self.maps.get(TOWN) else {
            return Ok(());
        };
        let Some(meta) = self.runtime_map_metadata.get(STATION).cloned() else {
            return Ok(());
        };
        let Some(template) = self.map_attributes.get(&meta.name).cloned() else {
            return Ok(());
        };
        let Some(sheet) = self.tilesets.get("mn_outdoor_johto_stairs") else {
            return Ok(());
        };
        let Some(events_label) = city.attributes.map_events_label.clone() else {
            return Ok(());
        };
        let Some(blocks_label) = city.attributes.blocks_label.clone() else {
            return Ok(());
        };
        let Some(Value::Array(mut events)) = self.map_scripts.get(&events_label).cloned() else {
            return Ok(());
        };
        let matches = |block: &str, expected: [&str; 4]| {
            sheet
                .collision
                .get(block)
                .is_some_and(|v| v.as_slice() == expected)
        };
        if city.attributes.tileset_name != "mn_outdoor_johto_stairs"
            || (city.attributes.width, city.attributes.height) != (32, 24)
            || city.events.warps.len() != 10
            || !events
                .get(12)
                .is_some_and(|r| r["command"] == "def_coord_events")
            || events.len() != city.map_event_section_commands.len()
            || events
                .iter()
                .zip(&city.map_event_section_commands)
                .any(|(row, original)| {
                    row["command"] != original.command || row["args"] != json!(original.args)
                })
            || meta.group_id != 69
            || meta.map_id != 4
            || self
                .runtime_map_metadata
                .values()
                .any(|m| m.group_id == 69 && m.map_id > 5)
            || !matches("01", ["FLOOR"; 4])
            || !matches("04", ["FLOOR"; 4])
            || !["95", "96", "98"].iter().all(|id| matches(id, ["WALL"; 4]))
            || !matches("97", ["WALL", "WALL", "WALL", "DOOR"])
            || !self
                .marts
                .inventory_ids(DRINKS)
                .is_ok_and(|stock| stock == ["FRESH_WATER", "SODA_POP", "LEMONADE"])
            || !self.tilesets.get("house").is_some_and(|bank| {
                [
                    (
                        "0b",
                        ["FLOOR", "FLOOR", "WARP_CARPET_DOWN", "WARP_CARPET_DOWN"],
                    ),
                    ("26", ["COUNTER", "COUNTER", "FLOOR", "COUNTER"]),
                    ("2f", ["WALL", "WALL", "FLOOR", "WALL"]),
                ]
                .into_iter()
                .all(|(block, expected)| {
                    bank.collision
                        .get(block)
                        .is_some_and(|v| v.as_slice() == expected)
                })
            })
        {
            return Ok(());
        }
        let Ok(mut blocks) = city
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()
        else {
            return Ok(());
        };
        if format!("{:x}", Sha256::digest(&blocks)) != BLOCK_HASH {
            return Ok(());
        }
        let words: BTreeMap<String, Value> =
            serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/brainerd.json")))?;
        for home in HOMES {
            let (x, y) = home.door;
            if !vacant(city, x - 1, y - 3)
                || self.maps.contains_key(home.name)
                || self.runtime_map_metadata.contains_key(home.constant)
                || self.map_attributes.contains_key(home.name)
                || self.map_dimensions.contains_key(home.constant)
                || self.npcs.contains_key(home.name)
                || self
                    .map_blocks
                    .contains_key(&format!("{}_Blocks", home.name))
                || [
                    "_MapEvents",
                    "_MapScripts",
                    "Talk",
                    "Read",
                    "TalkText",
                    "ReadText",
                ]
                .iter()
                .any(|suffix| {
                    self.map_scripts
                        .contains_key(&format!("{}{suffix}", home.name))
                })
            {
                return Ok(());
            }
        }
        streets(&mut blocks);
        let mut doors = Vec::new();
        for (i, home) in HOMES.iter().enumerate() {
            let (x, y) = home.door;
            let sidewalk = 12 + 2 * i;
            doors.push(warp(x, y, home.constant, 3));
            doors.push(warp(x, y + 1, CITY, sidewalk));
            self.add_brainerd_room(home, &template, &meta, 6 + i as u16, sidewalk, &words)?;
        }
        events.splice(12..12, doors);
        let payload = Value::Array(events);
        let city = self.maps.get_mut(TOWN).context("Brainerd streets")?;
        city.events = crate::parse_map_events(TOWN, &payload)?;
        city.map_event_section_commands =
            crate::parse_map_event_section_commands(TOWN, &events_label, &payload)?;
        city.blocks = blocks.iter().copied().map(u16::from).collect();
        self.map_blocks
            .insert(blocks_label, crate::encode_base64_bytes(&blocks));
        self.map_scripts.insert(events_label, payload);
        Ok(())
    }

    fn add_brainerd_room(
        &mut self,
        home: &Home,
        template: &MapAttributes,
        meta: &RuntimeMapMetadata,
        map_id: u16,
        sidewalk: usize,
        words: &BTreeMap<String, Value>,
    ) -> Result<()> {
        let name = home.name;
        let talk = format!("{name}Talk");
        let read = format!("{name}Read");
        let block_key = format!("{name}_Blocks");
        let scripts_key = format!("{name}_MapScripts");
        let events_key = format!("{name}_MapEvents");
        let mut attributes = template.clone();
        attributes.map_constant = Some(home.constant.into());
        attributes.tileset_name = "house".into();
        attributes.border_block = 0x0a;
        attributes.width = 5;
        attributes.height = 4;
        attributes.blocks_label = Some(block_key.clone());
        attributes.map_scripts_label = Some(scripts_key.clone());
        attributes.map_events_label = Some(events_key.clone());
        attributes.music = Some(
            if name == CAFE {
                "MUSIC_MN_TUCK_IN"
            } else {
                "MUSIC_MN_LAKE_STREET"
            }
            .into(),
        );
        self.map_attributes.insert(name.into(), attributes);
        self.map_dimensions
            .insert(home.constant.into(), json!({"width": 5, "height": 4}));
        self.runtime_map_metadata.insert(
            home.constant.into(),
            RuntimeMapMetadata {
                name: name.into(),
                constant: home.constant.into(),
                map_id,
                width: 5,
                height: 4,
                ..meta.clone()
            },
        );
        self.pokegear_landmarks
            .map_to_landmark
            .insert(name.into(), "LANDMARK_MN_BRAINERD".into());
        self.map_blocks
            .insert(block_key, crate::encode_base64_bytes(&home.blocks()?));
        let (sprite, x, y) = home.resident;
        let resident = ObjectEvent {
            sprite: sprite.into(),
            sprite_has_facings: true,
            x,
            y,
            spritemovedata: "SPRITEMOVEDATA_STANDING_DOWN".into(),
            move_range_x: 0,
            move_range_y: 0,
            hram_x: -1,
            hram_y: -1,
            pal: 0,
            object_type: "OBJECTTYPE_SCRIPT".into(),
            radius: 0,
            script: talk.clone(),
            label: None,
            event_flag: "-1".into(),
            object_identifier: Some(talk.clone()),
            sightline_direction_override: None,
        };
        self.npcs.insert(name.into(), json!([resident]));
        self.map_scripts.insert(
            scripts_key,
            json!([
                command("def_scene_scripts", &[]),
                command("def_callbacks", &[]),
            ]),
        );
        self.map_scripts.insert(
            events_key,
            json!([
                command("db", &["0", "0"]),
                command("def_warp_events", &[]),
                warp(4, 7, CITY, sidewalk),
                warp(5, 7, CITY, sidewalk),
                warp(4, 5, CITY, sidewalk),
                command("def_coord_events", &[]),
                command("def_bg_events", &[]),
                command(
                    "bg_event",
                    &[
                        &home.read.0.to_string(),
                        &home.read.1.to_string(),
                        "BGEVENT_READ",
                        &read
                    ]
                ),
                command("def_object_events", &[]),
                command(
                    "object_event",
                    &[
                        &x.to_string(),
                        &y.to_string(),
                        sprite,
                        &resident.spritemovedata,
                        "0",
                        "0",
                        "-1",
                        "-1",
                        "0",
                        "OBJECTTYPE_SCRIPT",
                        "0",
                        &talk,
                        "-1",
                    ]
                ),
            ]),
        );
        for label in [&read, &talk] {
            let key = format!("{label}Text");
            let lines = words.get(&key).with_context(|| format!("missing {key}"))?;
            self.map_scripts.insert(key, lines.clone());
        }
        self.map_scripts.insert(
            read.clone(),
            json!([command("jumptext", &[&format!("{read}Text")])]),
        );
        let text = format!("{talk}Text");
        let conversation = if name == CAFE {
            json!([
                command("faceplayer", &[]),
                command("opentext", &[]),
                command("writetext", &[&text]),
                command("waitbutton", &[]),
                command("pokemart", &["MARTTYPE_STANDARD", DRINKS]),
                command("closetext", &[]),
                command("end", &[]),
            ])
        } else {
            json!([command("jumptextfaceplayer", &[&text])])
        };
        self.map_scripts.insert(talk, conversation);
        let room = self.assemble_map_module_from_compiled_payloads(name)?;
        self.maps.insert(name.into(), room);
        Ok(())
    }
}
