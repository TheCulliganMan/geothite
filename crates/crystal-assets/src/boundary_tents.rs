//! Each tent has its own native map identity so either carpet always leads
//! back to the correct campsite, including after saving inside the tent.

use anyhow::{Context, Result};
use crystal_core::northstar::boundary_tents::{BOUNDARY_TENT_DOOR, BOUNDARY_TENTS, BoundaryTent};
use serde_json::{Value, json};

use super::street_homes::{blocks, warp};
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule, SafariMap};

const CAMP: &str = "MnBoundaryWaters";
const BANK: &str = "mn_boundary_safari";
const TEMPLATE: &str = "VioletNicknameSpeechHouse";
const INTERIOR: &str = "traditional_house";

// One two-step strip under the fly. Enter facing the rear wall, then
// step down from either spot to leave through the same opening.
const ROOM: [[u16; 2]; 2] = [[0x09, 0x09], [0x21, 0x22]];

fn compatible(data: &GameDataSet) -> bool {
    let cells = |bank: &str, block: u16, expected: [&str; 4]| {
        data.tilesets
            .get(bank)
            .and_then(|sheet| sheet.collision.get(&format!("{block:02x}")))
            .is_some_and(|row| row.as_slice() == expected)
    };
    data.safari_zone.as_ref().is_some_and(|zone| {
        zone.id == "MN_BOUNDARY_WATERS_SAFARI"
            && zone.admission_map == CAMP
            && !zone.maps.contains_key(CAMP)
    }) && data.maps.get(TEMPLATE).is_some_and(|map| {
        let attrs = &map.attributes;
        attrs.tileset_name == INTERIOR
            && attrs.environment.as_deref() == Some("INDOOR")
            && attrs.connections.is_empty()
    }) && cells(BANK, BOUNDARY_TENT_DOOR, ["WALL", "WALL", "WALL", "DOOR"])
        && cells(INTERIOR, 0x09, ["WALL"; 4])
        && cells(INTERIOR, 0x21, ["FLOOR", "FLOOR", "FLOOR", "WARP_CARPET_DOWN"])
        && cells(INTERIOR, 0x22, ["FLOOR", "FLOOR", "WARP_CARPET_DOWN", "FLOOR"])
}

// Match the original tree and the clear approach below it independently
// for each site. A replacement room or occupied landing stays untouched.
fn plot(data: &GameDataSet, map: &MapModule, tent: BoundaryTent) -> Option<usize> {
    let zone = data.safari_zone.as_ref()?;
    let (width, height, apron, origin) = match tent.exterior {
        "MnBoundarySafariC00R00" => (32, 24, 0xe3, Some([0, 0])),
        "MnBoundarySafariC01R02" => (32, 8, 0x04, Some([64, 96])),
        CAMP => (64, 24, 0x01, None),
        _ => return None,
    };
    let attrs = &map.attributes;
    let constant = attrs.map_constant.as_ref()?;
    if attrs.tileset_name != BANK
        || (attrs.width, attrs.height) != (width, height)
        || data.runtime_map_metadata.get(constant)?.name != tent.exterior
        || zone.maps.get(tent.exterior).and_then(|m| m.origin_core) != origin
        || zone.maps.contains_key(tent.name)
        || !map.script_block_changes.is_empty()
    {
        return None;
    }
    let [x, y] = tent.origin;
    let index = usize::from(y / 2 * width + x / 2);
    let collision = &data.tilesets.get(BANK)?.collision;
    if *map.blocks.get(index)? != tent.tree
        || *map.blocks.get(index + usize::from(width))? != apron
        || collision.get(&format!("{:02x}", tent.tree))?.as_slice() != ["WALL"; 4]
        || collision.get(&format!("{apron:02x}"))?.as_slice() != ["FLOOR"; 4]
    {
        return None;
    }
    let reserved = |u, v| (x..=x + 1).contains(&u) && (y..=y + 2).contains(&v);
    if map.objects.iter().any(|o| reserved(o.x, o.y))
        || map.events.warps.iter().any(|e| reserved(e.x, e.y))
        || map.events.coord_events.iter().any(|e| reserved(e.x, e.y))
        || map.events.bg_events.iter().any(|e| reserved(e.x, e.y))
    {
        return None;
    }
    Some(index)
}

impl GameDataSet {
    /// Install the preserve sites and pick up the free site once the eastern
    /// half of basecamp has been added by the Arrowhead trail expansion.
    pub(crate) fn materialize_boundary_tents(&mut self) -> Result<()> {
        if !compatible(self) {
            return Ok(());
        }
        for tent in BOUNDARY_TENTS {
            let Some(map) = self.maps.get(tent.exterior) else {
                continue;
            };
            let Some(index) = plot(self, map, tent) else {
                continue;
            };
            let mut outside = map.clone();
            let mut rows: Vec<Value> = outside
                .map_event_section_commands
                .iter()
                .map(|row| json!({"command": row.command, "args": row.args}))
                .collect();
            let Some(end) = rows.iter().position(|row| row["command"] == "def_coord_events") else {
                continue;
            };
            // Append the door and its passive return after all old records
            // so the survey shelter's existing return indices stay valid.
            let landing = u16::try_from(outside.events.warps.len() + 2)?;
            let [x, y] = tent.origin;
            rows.splice(
                end..end,
                [
                    warp(x + 1, y + 1, tent.constant, 3),
                    warp(x + 1, y + 2, tent.constant, 3),
                ],
            );
            outside.blocks[index] = BOUNDARY_TENT_DOOR;
            if self.install_tent_room(&outside, tent, landing)? {
                self.publish_street(outside, rows)?;
            }
        }
        Ok(())
    }

    fn install_tent_room(
        &mut self,
        outside: &MapModule,
        tent: BoundaryTent,
        landing: u16,
    ) -> Result<bool> {
        let name = tent.name;
        let constant = tent.constant;
        let bank = format!("{name}_Blocks");
        let scripts = format!("{name}_MapScripts");
        let events = format!("{name}_MapEvents");
        if self.maps.contains_key(name)
            || self.map_attributes.contains_key(name)
            || self.runtime_map_metadata.contains_key(constant)
            || self.map_dimensions.contains_key(constant)
            || self.map_blocks.contains_key(&bank)
            || self.map_scripts.contains_key(&scripts)
            || self.map_scripts.contains_key(&events)
            || self.npcs.contains_key(name)
            || self.pokegear_landmarks.map_to_landmark.contains_key(name)
        {
            return Ok(false);
        }
        let Some(landmark) = self.pokegear_landmarks.map_to_landmark.get(&outside.id).cloned() else {
            return Ok(false);
        };
        let site = &outside.attributes;
        let target = site.map_constant.as_deref().context("campsite constant")?;
        let mut attrs = self.maps[TEMPLATE].attributes.clone();
        attrs.width = ROOM[0].len() as u16;
        attrs.height = ROOM.len() as u16;
        attrs.map_group_constant.clone_from(&site.map_group_constant);
        attrs.location.clone_from(&site.location);
        attrs.music.clone_from(&site.music);
        attrs.phone_service = site.phone_service;
        attrs.phone_flag = site.phone_flag;
        attrs.fishing_group = None;
        attrs.map_constant = Some(constant.into());
        attrs.blocks_label = Some(bank.clone());
        attrs.map_scripts_label = Some(scripts.clone());
        attrs.map_events_label = Some(events.clone());

        let mut meta = self.runtime_map_metadata[target].clone();
        meta.map_id = self
            .runtime_map_metadata
            .values()
            .filter(|m| m.group_id == meta.group_id)
            .map(|m| m.map_id)
            .max()
            .and_then(|id| id.checked_add(1))
            .context("Boundary Waters campsite map group full")?;
        meta.name = name.into();
        meta.constant = constant.into();
        meta.width = attrs.width;
        meta.height = attrs.height;
        meta.environment = "INDOOR".into();
        self.runtime_map_metadata.insert(constant.into(), meta);
        self.map_dimensions.insert(
            constant.into(),
            json!({"width": attrs.width, "height": attrs.height}),
        );
        self.map_attributes.insert(name.into(), attrs);
        self.map_blocks.insert(bank, blocks(ROOM.as_flattened())?);
        self.map_scripts.insert(
            scripts,
            json!([command("def_scene_scripts", &[]), command("def_callbacks", &[])]),
        );
        self.map_scripts.insert(
            events,
            json!([
                command("db", &["0", "0"]),
                command("def_warp_events", &[]),
                warp(1, 3, target, landing),
                warp(2, 3, target, landing),
                warp(1, 2, constant, 3),
                command("def_coord_events", &[]),
                command("def_bg_events", &[]),
                command("def_object_events", &[]),
            ]),
        );
        self.npcs.insert(name.into(), json!([]));
        self.pokegear_landmarks.map_to_landmark.insert(name.into(), landmark);
        let room = self.assemble_map_module_from_compiled_payloads(name)?;
        self.maps.insert(name.into(), room);

        // A permit stays active in an indoor stop, without any grass or
        // water habitat. The public basecamp remains outside that boundary.
        if tent.exterior != CAMP {
            self.safari_zone
                .as_mut()
                .context("Boundary Waters preserve")?
                .maps
                .insert(name.into(), SafariMap { origin_core: None });
        }
        Ok(true)
    }
}
