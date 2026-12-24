//! Optional conversations in towns. Append after the shops, street changes
//! and challenges so existing map-object numbers keep their saved meanings.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use crystal_core::map::ObjectEvent;
use crystal_core::state::GameState;
use crystal_core::world::object_capacity::MAX_MAP_OBJECTS;
use crystal_core::world::session::object_tile_position_checked;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule, TilesetDefinition};

#[derive(Deserialize)]
struct Neighborhood {
    size: [u16; 2],
    people: Vec<Neighbor>,
}

#[derive(Deserialize)]
struct Neighbor {
    id: String,
    sprite: String,
    at: (u16, u16),
    motion: String,
}

pub(super) fn resident(
    script: &str,
    sprite: &str,
    (x, y): (u16, u16),
    facing: &str,
) -> (ObjectEvent, Value) {
    // The native movement limit is exclusive. Radius two leaves a three-tile walk.
    let (movement, dx, dy) = match facing {
        "WALK_LEFT_RIGHT" => ("SPRITEMOVEDATA_WALK_LEFT_RIGHT".to_owned(), 2, 0),
        "WALK_UP_DOWN" => ("SPRITEMOVEDATA_WALK_UP_DOWN".to_owned(), 0, 2),
        _ => (format!("SPRITEMOVEDATA_STANDING_{facing}"), 0, 0),
    };
    let event = command(
        "object_event",
        &[
            &x.to_string(),
            &y.to_string(),
            sprite,
            &movement,
            &dx.to_string(),
            &dy.to_string(),
            "-1",
            "-1",
            "0",
            "OBJECTTYPE_SCRIPT",
            "0",
            script,
            "-1",
        ],
    );
    let actor = ObjectEvent {
        sprite: sprite.into(),
        sprite_has_facings: true,
        x,
        y,
        spritemovedata: movement,
        move_range_x: dx,
        move_range_y: dy,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_SCRIPT".into(),
        radius: 0,
        script: script.into(),
        label: None,
        event_flag: "-1".into(),
        object_identifier: Some(script.into()),
        sightline_direction_override: None,
    };
    (actor, event)
}

// A modified pack can use the same map name. Check the actual floor and
// every tile of the walk, including the passive side of a door.
fn open(room: &MapModule, tiles: &TilesetDefinition, x: u16, y: u16) -> bool {
    let width = room.attributes.width;
    if x / 2 >= width || y / 2 >= room.attributes.height {
        return false;
    }
    let index = usize::from(y / 2) * usize::from(width) + usize::from(x / 2);
    let quadrant = usize::from(y % 2 * 2 + x % 2);
    room.blocks
        .get(index)
        .and_then(|id| tiles.collision.get(&format!("{id:02x}")))
        .and_then(|cells| cells.get(quadrant))
        .is_some_and(|kind| kind == "FLOOR")
        && !room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
        && !room
            .events
            .coord_events
            .iter()
            .any(|e| (e.x, e.y) == (x, y))
        && !room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
        && !room.objects.iter().any(|o| {
            x.abs_diff(o.x) < o.move_range_x.max(1) && y.abs_diff(o.y) < o.move_range_y.max(1)
        })
}

impl GameDataSet {
    pub(super) fn materialize_town_neighbors(&mut self) -> Result<()> {
        let towns: BTreeMap<String, Neighborhood> = serde_json::from_slice(include_bytes!(
            "../../../planning/minnesota/towns/neighbors.json"
        ))?;
        let mut dialogue: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(
            concat!(env!("OUT_DIR"), "/town_neighbors.json")
        ))?;
        for (name, town) in towns {
            let Some(room) = self.maps.get_mut(&name) else {
                continue;
            };
            let attrs = &room.attributes;
            let (Some(tiles), Some(scripts_label), Some(events_label)) = (
                self.tilesets.get(&attrs.tileset_name),
                attrs.map_scripts_label.as_deref(),
                attrs.map_events_label.as_deref(),
            ) else {
                continue;
            };
            if town.size != [attrs.width * 2, attrs.height * 2] {
                continue;
            }

            let mut scripts = BTreeMap::new();
            let mut events = Vec::new();
            for person in town.people {
                let id = format!("MN_NEIGHBOR_{}", person.id);
                let text = format!("{id}Text");
                if room.objects.len() >= MAX_MAP_OBJECTS
                    || self.map_scripts.contains_key(&id)
                    || self.map_scripts.contains_key(&text)
                    || room.scripts.contains_key(&id)
                    || room.scripts.contains_key(&text)
                {
                    continue;
                }
                let (actor, event) = resident(&id, &person.sprite, person.at, &person.motion);
                let (x, y) = person.at;
                let dx = actor.move_range_x.saturating_sub(1);
                let dy = actor.move_range_y.saturating_sub(1);
                if x < dx
                    || y < dy
                    || !(x - dx..=x + dx)
                        .all(|col| (y - dy..=y + dy).all(|row| open(room, tiles, col, row)))
                {
                    continue;
                }
                let pages = dialogue
                    .remove(&text)
                    .with_context(|| format!("missing {text}"))?;
                scripts.insert(id, json!([command("jumptextfaceplayer", &[&text])]));
                scripts.insert(text, pages);
                events.push(event);
                room.objects.push(actor);
            }
            if events.is_empty() {
                continue;
            }
            for mut row in
                crate::parse_map_event_section_commands(&name, events_label, &Value::Array(events))?
            {
                row.command_index = room.map_event_section_commands.len();
                room.map_event_section_commands.push(row);
            }
            room.script_text_bodies
                .extend(crate::parse_script_text_bodies(&name, &scripts)?);
            room.script_text_commands
                .extend(crate::parse_script_text_commands(&name, &scripts)?);
            room.script_runtime_commands
                .extend(crate::parse_script_runtime_commands(&name, &scripts)?);
            room.script_control_commands
                .extend(crate::parse_script_control_commands(&name, &scripts)?);
            room.script_object_commands
                .extend(crate::parse_script_object_commands(&name, &scripts)?);
            room.scripts.extend(scripts);
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                &name,
                scripts_label,
                events_label,
                room,
            )?;
        }
        Ok(())
    }

    /// Keep the player's exact Continue tile and the old roster's live positions.
    /// A newly occupied post stays vacant until the next normal map entry.
    pub fn restore_town_neighbors(&self, state: &mut GameState) {
        let Some((name, tile, _, _)) = state.overworld.snapshot_identity() else {
            return;
        };
        let Some(room) = self.maps.get(name) else {
            return;
        };
        for actor in &room.objects {
            let id = &actor.script;
            if !id.starts_with("MN_NEIGHBOR_") {
                continue;
            }
            let Some(post) = object_tile_position_checked(actor) else {
                continue;
            };
            let saved = state.map_object_overrides.get(name);
            if saved.is_some_and(|m| m.objects.contains_key(id)) {
                continue;
            }
            if post == tile
                || saved.is_some_and(|m| {
                    m.object_structs
                        .structs
                        .iter()
                        .any(|slot| slot.live_tile == post)
                })
            {
                state
                    .map_object_overrides
                    .entry(name.to_owned())
                    .or_default()
                    .hidden_object_identifiers
                    .insert(id.clone());
            }
        }
    }
}
