//! Harvestable fruit on the numbered Minnesota routes. Install after the
//! route geometry, trainers and one-time discoveries have taken their places.
mod plantings;

use std::collections::{BTreeMap, VecDeque};

use anyhow::{Context, Result, ensure};
use crystal_core::map::ObjectEvent;
use crystal_core::models::Item;
use crystal_core::northstar::berries::Berry;
use crystal_core::northstar::pies::Pie;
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
        Berry::Blueberry => ("BERRY", "Below half HP:\n15 HP or 1/8."),
        Berry::WildStrawberry => ("BERRY", "Below 2/3 HP:\n10 HP or 1/10."),
        Berry::Haskap => ("BERRY", "Heals 20 HP and\nclears confusion."),
        Berry::Thimbleberry => ("GOLD_BERRY", "At 1/4 or less:\n30 HP or 1/4."),
        Berry::Juneberry => ("PRZCUREBERRY", "Cure paralysis\nand heal 1/8 HP."),
        Berry::Cranberry => ("PSNCUREBERRY", "Cure poison and\nheal 1/8 HP."),
        Berry::Gooseberry => ("MINT_BERRY", "Wake. Foe sleep\nadds 1/8 HP."),
        Berry::Raspberry => ("ICE_BERRY", "Cure burn and\nheal 1/8 HP."),
        Berry::Cloudberry => ("MIRACLEBERRY", "Cure status and\nconfusion."),
        Berry::Lingonberry => ("BURNT_BERRY", "Thaw and heal\n1/8 HP."),
        Berry::Wintergreen => ("BITTER_BERRY", "Cure confusion\nand attraction."),
        Berry::Dewberry => ("ETHER", "Restore 5 PP\nto one move."),
        Berry::Partridgeberry => ("ELIXER", "Restore 2 PP\nto every move."),
        Berry::BlackRaspberry => ("BERRY", "Hold at 1/4 HP:\nAttack up."),
        Berry::BlackCurrant => ("BERRY", "Hold at 1/4 HP:\nSp. Atk up."),
        Berry::RedCurrant => ("BERRY", "Hold at 1/4 HP:\nSpeed up."),
        Berry::Blackberry => ("BERRY", "Hold at 1/4 HP:\nDefense up."),
        Berry::Nannyberry => ("BERRY", "Hold at 1/4 HP:\nSp. Def up."),
        Berry::Buffaloberry => ("BERRY", "Halve a super\nElectric hit."),
        Berry::ArcticRaspberry => ("BERRY", "Halve a super\nFire hit."),
        Berry::Hackberry => ("BERRY", "Halve a super\nGround hit."),
        Berry::Bearberry => ("BERRY", "Halve a super\nFighting hit."),
        Berry::Bunchberry => ("BERRY", "Halve a super\nIce hit."),
        Berry::Chokeberry => ("BERRY", "Clear stat drops\ncaused by a foe."),
    };
    let mut item = data
        .items
        .get(base)
        .with_context(|| format!("missing {base}"))?
        .clone();
    item.script_name = berry.item().into();
    item.name = berry.name().into();
    if base == "BERRY" && !matches!(berry, Berry::Blueberry | Berry::Haskap | Berry::WildStrawberry) {
        item.field_usable = false;
        item.battle_usable = false;
        item.field_menu = "ITEMMENU_NOUSE".into();
        item.battle_menu = "ITEMMENU_NOUSE".into();
        item.parameter = 0;
    }
    if matches!(berry, Berry::Dewberry | Berry::Partridgeberry) {
        item.pp_restore_points = Some(if berry == Berry::Dewberry { 5 } else { 2 });
    }
    item.price = 10;
    item.description = description.into();
    item.parameter = match berry {
        Berry::Blueberry => 15,
        Berry::WildStrawberry => 10,
        Berry::Haskap => 20,
        Berry::Thimbleberry => 30,
        _ => item.parameter,
    };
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

// These road blocks share FLOOR collision with grass. Some other tilesets
// reuse a single block for both surfaces, so those need visual placement.
fn road(room: &MapModule, x: u16, y: u16) -> bool {
    let index = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2);
    let block = room.blocks[index];
    match room.attributes.tileset_name.as_str() {
        "johto" | "mn_headwaters" | "mn_river_park" | "mn_r10_rockstairs" | "mn_north_shore" => {
            block == 0x01
        }
        "mn_prairie_kanto" | "kanto" => block == 0x31,
        "mn_winter_outdoor" => block == 0x36,
        _ => false,
    }
}

// Walk clockwise around the trunk. Every open side must still connect to
// the others by walking around clear corners, even on a narrow bank.
fn clear_approaches(room: &MapModule, bank: &TilesetDefinition, x: u16, y: u16) -> bool {
    let ring = [
        (x, y - 1),
        (x + 1, y - 1),
        (x + 1, y),
        (x + 1, y + 1),
        (x, y + 1),
        (x - 1, y + 1),
        (x - 1, y),
        (x - 1, y - 1),
    ]
    .map(|(a, b)| floor(room, bank, a, b) && !room.objects.iter().any(|o| (o.x, o.y) == (a, b)));
    let sides = [0, 2, 4, 6];
    let open = sides.iter().filter(|&&i| ring[i]).count();
    let corners = sides
        .iter()
        .filter(|&&i| ring[i] && ring[i + 1] && ring[(i + 2) % 8])
        .count();
    open >= 2 && corners + 1 >= open
}

// The authored sites sit beside the crossing, out of sight lines, jumps and
// doorways. Leave a site unplanted if a different pack has reclaimed the verge.
fn available(room: &MapModule, bank: &TilesetDefinition, x: u16, y: u16) -> bool {
    let near = |a: u16, b: u16| x.abs_diff(a) + y.abs_diff(b) <= 1;
    x > 0
        && y > 0
        && floor(room, bank, x, y)
        && !road(room, x, y)
        && !room.events.warps.iter().any(|w| near(w.x, w.y))
        && !room.events.coord_events.iter().any(|e| near(e.x, e.y))
        && !room.events.bg_events.iter().any(|e| near(e.x, e.y))
        && !room.objects.iter().any(|o| near(o.x, o.y))
        && !room
            .script_block_changes
            .iter()
            .any(|b| (b.x / 2, b.y / 2) == (x / 2, y / 2))
        && clear_approaches(room, bank, x, y)
}

// Walk out from every picking spot, including earlier additions. A direct
// radius search can jump a river or put every new variety on the same bank.
// Prefer a gap of one classic screen. Tight sections may have less room.
fn spaced_site(room: &MapModule, bank: &TilesetDefinition) -> Option<(u16, u16)> {
    const IDEAL_GAP: u16 = 10;
    const MAX_WALK: u16 = 16;
    let trees = room.objects.iter().filter(|o| o.script.starts_with("MnPick_"));
    let mut queue: VecDeque<_> = trees.clone().map(|t| (t.x, t.y, 0u16)).collect();
    let width = room.attributes.width * 2;
    let height = room.attributes.height * 2;
    let mut seen = vec![false; usize::from(width) * usize::from(height)];
    let mut best = None;
    let mut best_gap = 0;
    while let Some((x, y, steps)) = queue.pop_front() {
        for (a, b) in approaches(x, y) {
            if a == 0 || b == 0 || a + 1 >= width || b + 1 >= height {
                continue;
            }
            let index = usize::from(b) * usize::from(width) + usize::from(a);
            if std::mem::replace(&mut seen[index], true)
                || !floor(room, bank, a, b)
                || room.objects.iter().any(|o| (o.x, o.y) == (a, b))
                || room.events.warps.iter().any(|w| (w.x, w.y) == (a, b))
                || room.events.coord_events.iter().any(|e| (e.x, e.y) == (a, b))
            {
                continue;
            }
            if steps + 1 < MAX_WALK {
                queue.push_back((a, b, steps + 1));
            }
            if a < 2 || b < 2 || a + 2 >= width || b + 2 >= height || steps < best_gap {
                continue;
            }
            let gap = trees.clone().map(|t| t.x.abs_diff(a) + t.y.abs_diff(b)).min()?;
            if gap <= best_gap || room.objects.iter().any(|o| {
                let horizontal = o.x.abs_diff(a).saturating_sub(o.move_range_x);
                let vertical = o.y.abs_diff(b).saturating_sub(o.move_range_y);
                horizontal + vertical < 4
                    || (horizontal == 0 || vertical == 0) && horizontal + vertical <= o.radius
            }) || !available(room, bank, a, b) {
                continue;
            }
            if gap >= IDEAL_GAP {
                return Some((a, b));
            }
            best = Some((a, b));
            best_gap = gap;
        }
    }
    best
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
    /// Append route trees to the native object and script catalogs. Stable
    /// keys keep each daily harvest independent of the tree's position.
    ///
    /// # Errors
    /// Returns an error for missing native items, conflicting identities, a
    /// missing collision bank, or a map that cannot publish its new objects.
    pub fn materialize_route_berries(&mut self) -> Result<()> {
        for berry in Berry::ALL {
            let item = harvest_item(self, berry)?;
            self.items.insert(berry.item().into(), item);
        }
        let portion = self.items.get("BERRY").context("pie base")?.clone();
        for pie in Pie::all() {
            let item = Item {
                name: pie.name.into(),
                script_name: pie.id.into(),
                description: pie.description(),
                price: 0,
                parameter: 1,
                ..portion.clone()
            };
            self.items.insert(pie.id.into(), item);
        }
        crate::pie_counter::install(self)?;
        for &(name, sites) in plantings::PLANTINGS {
            let Some(room) = self.maps.get_mut(name) else {
                continue;
            };
            let bank = self
                .tilesets
                .get(&room.attributes.tileset_name)
                .with_context(|| format!("missing terrain for {name}"))?;
            let mut added = BTreeMap::new();
            let established = sites.iter().map(|&(x, y, berry, key)| (berry, key, Some((x, y))));
            let additions = plantings::regional(name).iter().map(|&berry| (berry, berry.item(), None));
            for (berry, key, location) in established.chain(additions) {
                // Keep authored landmarks and persistent tree keys intact.
                let (x, y) = match location {
                    Some(site) => site,
                    None if room.objects.len() >= MAX_MAP_OBJECTS => break,
                    None => {
                        let Some(site) = spaced_site(room, bank) else { break };
                        site
                    }
                };
                if !available(room, bank, x, y) {
                    continue;
                }
                let address = format!("{}_{key}", name.trim_start_matches("Mn"));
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

    /// Discard daily flags for retired route trees and move a player standing
    /// on a new tree without harvesting it or initiating any route event.
    ///
    /// # Errors
    /// Reports invalid saved overrides or a tree with no safe landing.
    pub fn restore_route_berry_landing(&self, state: &mut GameState) -> Result<()> {
        if self.items.contains_key(Berry::Thimbleberry.item()) {
            state.flags.event_flags.retain(|flag, _| {
                let Some(id) = flag.strip_suffix("_COLLECTED") else {
                    return true;
                };
                let id = id.strip_suffix("_PARTIAL").unwrap_or(id);
                let route_tree = id.strip_prefix("FRUITTREE_MN_R").is_some_and(|suffix| {
                    matches!(suffix.as_bytes(), [b'0'..=b'9', b'0'..=b'9', b'C', ..])
                });
                !route_tree || self.fruit_trees.0.contains_key(id)
            });
        }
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
