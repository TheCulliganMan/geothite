//! Optional conversations in towns. Append after the shops, street changes
//! and challenges so existing map-object numbers keep their saved meanings.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use crystal_core::state::GameState;
use crystal_core::world::object_capacity::MAX_MAP_OBJECTS;
use crystal_core::world::session::{OverworldSession, object_tile_position_checked};
use serde::Deserialize;
use serde_json::{Value, json};

use super::street_homes::resident;
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule, TilesetDefinition};

#[path = "town_neighbors/hours.rs"]
pub(super) mod hours;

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
    #[serde(skip)]
    day_visit: bool,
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

fn new_post(map: &str, id: &str) -> bool {
    id.starts_with("MN_NEIGHBOR_")
        || (matches!(map, "MnMinneapolis" | "MnStPaul") && id.starts_with("MN_CITY_NOTE_"))
        || hours::mask(id) != -1
        || id.starts_with("MN_TRADE_")
        || crate::route_training::river_valley::new_post(map, id)
        || matches!(
            (map, id),
            (
                "MnR10C00R00",
                "MN_R10_T09" | "MN_R10_T10" | "MN_R10_T11" | "MN_R10_T12" | "MN_R10_T13"
            ) | ("MnR10C01R00", "MN_R10_T14" | "MN_R10_T15" | "MN_R10_T16")
        )
        || super::neighborhood_homes::is_street_neighbor(map, id)
        || (map.starts_with("MnDuluth") && super::duluth_neighborhoods::is_neighbor(id))
}

impl GameDataSet {
    // Continue restores the saved live slots verbatim. Only add posts absent
    // from that save which were already in the ordinary spawn viewport.
    pub(crate) fn arriving_neighbors(world: &OverworldSession, state: &GameState) -> Vec<String> {
        let name = &world.map.name;
        let Some(saved) = state.map_object_overrides.get(name) else {
            return Vec::new();
        };
        world
            .objects
            .iter()
            .filter_map(|actor| {
                let id = actor.object_identifier.as_ref()?;
                if !new_post(name, id)
                    || (saved.objects.contains_key(id) && hours::mask(id) == -1)
                    || saved.hidden_object_identifiers.contains(id)
                {
                    return None;
                }
                world.object_struct_slot(id).map(|_| id.clone())
            })
            .collect()
    }

    pub(super) fn materialize_town_neighbors(&mut self) -> Result<()> {
        let towns: BTreeMap<String, Neighborhood> = serde_json::from_slice(include_bytes!(
            "../../../planning/minnesota/towns/neighbors.json"
        ))?;
        let dialogue: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/town_neighbors.json"
        )))?;
        self.install_neighbors(towns, dialogue)?;
        self.install_day_visits()
    }

    fn install_neighbors(
        &mut self,
        towns: BTreeMap<String, Neighborhood>,
        mut dialogue: BTreeMap<String, Value>,
    ) -> Result<()> {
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
                let id = if person.day_visit {
                    person.id
                } else {
                    format!("MN_NEIGHBOR_{}", person.id)
                };
                let text = format!("{id}Text");
                if room.objects.len() >= MAX_MAP_OBJECTS
                    || (!person.day_visit
                        && (self.map_scripts.contains_key(&id)
                            || self.map_scripts.contains_key(&text)))
                    || room.scripts.contains_key(&id)
                    || room.scripts.contains_key(&text)
                {
                    continue;
                }
                let (mut actor, mut event) =
                    resident(&id, &person.sprite, person.at, &person.motion);
                if person.day_visit {
                    actor.hram_y = hours::DAY;
                    event["args"][7] = json!(hours::DAY.to_string());
                }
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
        self.restore_duluth_berth(state);
        self.restore_duluth_manor(state);
        let Some((name, tile, _, _)) = state.overworld.snapshot_identity() else {
            return;
        };
        let Some(room) = self.maps.get(name) else {
            return;
        };
        // Continue restores live slots by one-based map index. Release only
        // off-shift optional talks and leave every other slot number intact.
        let now = state.time.time_of_day;
        if let Some(saved) = state.map_object_overrides.get_mut(name) {
            saved.object_structs.structs.retain(|slot| {
                let Some(index) = slot.map_object_index.checked_sub(1) else {
                    return true;
                };
                room.objects
                    .get(usize::from(index))
                    .is_none_or(|actor| hours::is_scheduled(actor, now))
            });
            saved.shown_object_identifiers.retain(|id| {
                room.objects
                    .iter()
                    .find(|o| o.script == *id)
                    .is_none_or(|actor| hours::is_scheduled(actor, now))
            });
        }
        for (index, actor) in room.objects.iter().enumerate() {
            let id = &actor.script;
            if !new_post(name, id) {
                continue;
            }
            let Some(post) = object_tile_position_checked(actor) else {
                continue;
            };
            let saved = state.map_object_overrides.get(name);
            if saved.is_some_and(|m| m.objects.contains_key(id)) && hours::mask(id) == -1 {
                continue;
            }
            if post == tile
                || saved.is_some_and(|m| {
                    m.object_structs.structs.iter().any(|slot| {
                        usize::from(slot.map_object_index) != index + 1 && slot.live_tile == post
                    })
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
