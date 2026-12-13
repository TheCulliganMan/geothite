//! Entry from a street door to the floor just inside a Minnesota building.

use anyhow::Result;
use crystal_core::state::GameState;
use crystal_core::world::collision::{self, permissions};
use crystal_core::world::map::TilePosition;
use crystal_core::world::session::{self, WarpTransition, WarpTrigger};

use crate::{GameDataSet, MapModule};

impl GameDataSet {
    /// Only a step onto a door may adjust the landing. Keep the original warp
    /// record for return links, script warp checks and recovery points.
    pub(super) fn resolve_step_warp_transition(
        &self,
        state: &mut GameState,
        trigger: &WarpTrigger,
    ) -> Result<WarpTransition> {
        let mut transition = self.resolve_warp_transition_with_state(state, trigger)?;
        let destination = &transition.destination;
        if trigger.permission != permissions::DOOR
            || trigger.warp.target_warp_id <= 0
            || !trigger.map_name.starts_with("Mn")
            || !destination.map_name.starts_with("Mn")
            || !matches!(self.map_environment(&trigger.map_name)?, "TOWN" | "ROUTE")
            || self.map_environment(&destination.map_name)? != "INDOOR"
        {
            return Ok(transition);
        }

        let outside = self.map_module(&trigger.map_name)?;
        let room = self.map_module(&destination.map_name)?;
        let Some((landing, carpet)) = entrance_tiles(outside, room, &transition, state) else {
            return Ok(transition);
        };
        let map = self.overworld_map(&room.id)?;
        let tileset = self.tileset_collision(&room.attributes.tileset_name)?;
        let permission =
            |tile| collision::sample_collision(&map, &tileset, tile).map(|s| s.permission);
        if permission(destination.tile) == Some(permissions::FLOOR)
            && permission(landing) == Some(permissions::FLOOR)
            && permission(carpet) == Some(permissions::WARP_CARPET_DOWN)
        {
            transition.destination.tile = landing;
        }
        Ok(transition)
    }
}

fn entrance_tiles(
    outside: &MapModule,
    room: &MapModule,
    transition: &WarpTransition,
    state: &GameState,
) -> Option<(TilePosition, TilePosition)> {
    let arrival = &transition.destination.warp;
    let x = arrival.x;
    let y = arrival.y.checked_add(1)?;
    let bottom = room.attributes.height.checked_mul(2)?.checked_sub(1)?;
    if y.checked_add(1)? != bottom {
        return None;
    }

    // The landing and mat share the last metatile. Map setup can replace
    // saved edits with callback writes, so leave dynamic entrances alone.
    let block = (x / 2, y / 2);
    if state
        .map_block_overrides
        .get(&room.id)
        .is_some_and(|edits| edits.contains_key(&block))
        || room
            .script_block_changes
            .iter()
            .any(|edit| (edit.x / 2, edit.y / 2) == block)
    {
        return None;
    }

    // Some passive arrivals point back into their own room. Only the active
    // carpet identifies the exterior return tile paired with this door.
    let exit = room.events.warps.iter().find(|warp| {
        (warp.x, warp.y) == (x, bottom)
            && Some(&warp.target_map_constant) == outside.attributes.map_constant.as_ref()
    })?;
    let return_index = u16::try_from(exit.target_warp_id).ok()?;
    let door = &transition.trigger.warp;
    let street = (door.x, door.y.checked_add(1)?);
    if !outside
        .events
        .warps
        .iter()
        .any(|warp| warp.index == return_index && (warp.x, warp.y) == street)
    {
        return None;
    }

    let at_landing = |a, b| (a, b) == (x, y);
    if room.events.warps.iter().any(|w| at_landing(w.x, w.y))
        || room
            .events
            .coord_events
            .iter()
            .any(|e| at_landing(e.x, e.y))
        || room.events.bg_events.iter().any(|e| at_landing(e.x, e.y))
        || room.objects.iter().any(|object| {
            object.x.abs_diff(x) <= object.move_range_x
                && object.y.abs_diff(y) <= object.move_range_y
        })
    {
        return None;
    }
    Some((
        session::raw_event_tile_to_runtime_tile_checked(x, y)?,
        session::warp_tile_position_checked(exit)?,
    ))
}
