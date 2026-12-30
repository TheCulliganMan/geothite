//! Harvestable fruit on the numbered Minnesota routes. Install after the
//! route geometry, trainers and one-time discoveries have taken their places.
mod plantings;

use anyhow::{Context, Result, ensure};
use crystal_core::map::ObjectEvent;
use crystal_core::models::Item;
use crystal_core::northstar::berries::Berry;
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::object_capacity::MAX_MAP_OBJECTS;
use crystal_core::world::session::raw_event_tile_to_runtime_tile_checked;
use serde_json::json;

use crate::runtime_script_authoring::{command, refresh_event_section};
use crate::{GameDataSet, MapModule, TilesetDefinition};

fn harvest_item(data: &GameDataSet, berry: Berry) -> Result<Item> {
    // Keep the native menu targets, status masks, consumption and held effects.
    let (base, description) = match berry {
        Berry::Blueberry => ("BERRY", "Wild and sweet.\nRestores 10 HP."),
        Berry::Haskap => ("BERRY", "Tart honeyberry.\nRestores 20 HP."),
        Berry::Thimbleberry => ("GOLD_BERRY", "Soft scarlet cap.\nRestores 30 HP."),
        Berry::Juneberry => ("PRZCUREBERRY", "Purple and mild.\nCures paralysis."),
        Berry::Cranberry => ("PSNCUREBERRY", "Sharp bog fruit.\nCures poison."),
        Berry::Gooseberry => ("MINT_BERRY", "A sour jolt.\nWakes a sleeper."),
        Berry::Raspberry => ("ICE_BERRY", "Cool pink pulp.\nHeals a burn."),
        Berry::Cloudberry => ("MIRACLEBERRY", "Rare amber fruit.\nCures status."),
    };
    let mut item = data
        .items
        .get(base)
        .with_context(|| format!("missing {base}"))?
        .clone();
    item.script_name = berry.item().into();
    item.name = berry.item().trim_start_matches("MN_").into();
    item.description = description.into();
    if berry == Berry::Haskap {
        item.parameter = 20;
    }
    Ok(item)
}

fn floor(room: &MapModule, bank: &TilesetDefinition, x: u16, y: u16) -> bool {
    let width = room.attributes.width;
    if x >= width * 2 || y >= room.attributes.height * 2 {
        return false;
    }
    let index = usize::from(y / 2) * usize::from(width) + usize::from(x / 2);
    room.blocks
        .get(index)
        .and_then(|block| bank.collision.get(&format!("{block:02x}")))
        .and_then(|row| row.get(usize::from(y % 2 * 2 + x % 2)))
        .is_some_and(|kind| kind == "FLOOR")
}

fn approaches(x: u16, y: u16) -> [(u16, u16); 4] {
    [(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)]
}

// The authored sites sit beside the crossing, out of sight lines, jumps and
// doorways. Leave a site unplanted if a different pack has reclaimed the verge.
fn available(room: &MapModule, bank: &TilesetDefinition, x: u16, y: u16) -> bool {
    let near = |a: u16, b: u16| x.abs_diff(a) + y.abs_diff(b) <= 1;
    x > 0
        && y > 0
        && floor(room, bank, x, y)
        && !room.events.warps.iter().any(|w| near(w.x, w.y))
        && !room.events.coord_events.iter().any(|e| near(e.x, e.y))
        && !room.events.bg_events.iter().any(|e| near(e.x, e.y))
        && !room.objects.iter().any(|o| near(o.x, o.y))
        && !room
            .script_block_changes
            .iter()
            .any(|b| (b.x / 2, b.y / 2) == (x / 2, y / 2))
        && approaches(x, y)
            .into_iter()
            .filter(|&(a, b)| floor(room, bank, a, b))
            .count()
            >= 2
}

fn tree(id: String, script: String, x: u16, y: u16) -> ObjectEvent {
    ObjectEvent {
        sprite: "SPRITE_FRUIT_TREE".into(),
        sprite_has_facings: false,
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
        script,
        label: None,
        // Only the fruit disappears. Never hide the object or open its tile.
        event_flag: "-1".into(),
        object_identifier: Some(id),
        sightline_direction_override: None,
    }
}

impl GameDataSet {
    /// Append route trees to the native object and script catalogs. Position
    /// keys keep each daily harvest independent of ordering and future additions.
    ///
    /// # Errors
    /// Returns an error for missing native items, conflicting identities, a
    /// missing collision bank, or a map that cannot publish its new objects.
    pub fn materialize_route_berries(&mut self) -> Result<()> {
        for berry in Berry::ALL {
            if !self.items.contains_key(berry.item()) {
                let item = harvest_item(self, berry)?;
                self.items.insert(berry.item().into(), item);
            }
        }
        for &(name, sites) in plantings::PLANTINGS {
            let Some(room) = self.maps.get_mut(name) else {
                continue;
            };
            let bank = self
                .tilesets
                .get(&room.attributes.tileset_name)
                .with_context(|| format!("missing terrain for {name}"))?;
            let mut added = std::collections::BTreeMap::new();
            for &(x, y, berry) in sites {
                if !available(room, bank, x, y) {
                    continue;
                }
                let (key_x, key_y) = plantings::harvest_key(name, x, y);
                let address = format!("{}_{key_x}_{key_y}", name.trim_start_matches("Mn"));
                let id = format!("FRUITTREE_MN_{address}");
                let script = format!("MnPick_{address}");
                ensure!(
                    room.objects.len() < MAX_MAP_OBJECTS
                        && !room.scripts.contains_key(&script)
                        && !self.map_scripts.contains_key(&script)
                        && !self.fruit_trees.0.contains_key(&id),
                    "occupied berry tree location {address}"
                );
                added.insert(script.clone(), json!([command("fruittree", &[&id])]));
                self.fruit_trees.0.insert(id.clone(), berry.item().into());
                room.objects.push(tree(id, script, x, y));
            }
            if added.is_empty() {
                continue;
            }
            let pickups = crate::parse_script_field_pickups(name, &added, &room.objects)?;
            room.script_field_pickups.extend(pickups);
            room.scripts.extend(added);
            refresh_event_section(room);
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                name,
                room.attributes
                    .map_scripts_label
                    .as_deref()
                    .context("route scripts")?,
                room.attributes
                    .map_events_label
                    .as_deref()
                    .context("route events")?,
                room,
            )?;
        }
        Ok(())
    }

    /// Move only an older save standing on a newly planted tree, without
    /// harvesting it or initiating any route event.
    ///
    /// # Errors
    /// Reports invalid saved overrides or a tree with no safe landing.
    pub fn restore_route_berry_landing(&self, state: &mut GameState) -> Result<()> {
        let Some((name, tile, _, _)) = state.overworld.snapshot_identity() else {
            return Ok(());
        };
        let Some(room) = self.maps.get(name) else {
            return Ok(());
        };
        let Some(tree) = room.objects.iter().find(|o| {
            o.script.starts_with("MnPick_")
                && raw_event_tile_to_runtime_tile_checked(o.x, o.y) == Some(tile)
        }) else {
            return Ok(());
        };
        let candidates = approaches(tree.x, tree.y);
        let bank = self
            .tilesets
            .get(&room.attributes.tileset_name)
            .context("route bank")?;
        let mut landings = candidates
            .into_iter()
            .filter(|&(x, y)| floor(room, bank, x, y))
            .filter_map(|(x, y)| raw_event_tile_to_runtime_tile_checked(x, y));
        let start = landings
            .clone()
            .next()
            .context("missing berry tree approach")?;
        let mut session = self.overworld_session(name, start, state.frame_counter)?;
        self.apply_saved_overworld_overrides(&mut session, state)?;
        let occupied = session.occupied_tiles_checked()?;
        let landing = landings
            .find(|&p| {
                sample_collision(&session.map, &session.tileset, p)
                    .is_some_and(|sample| sample.permission == permissions::FLOOR)
                    && !occupied.iter().any(|a| a.tile == p)
            })
            .context("occupied berry tree approaches")?;
        if let OverworldMemory::Active { tile, .. } = &mut state.overworld {
            *tile = landing;
        }
        Ok(())
    }
}
