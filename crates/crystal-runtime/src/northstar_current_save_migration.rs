//! Preserve the saved position unless a revised map occupies that square.
use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::state::{GameState, OverworldMemory, ScriptControlRuntimeKind};
use crystal_core::systems::fair_food::FAIR_MAP;
use crystal_core::world::collision::{self, PlayerTraversalState, Terrain, permissions};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::{
    OverworldSession, object_tile_position_checked, raw_event_tile_to_runtime_tile_checked,
};

use super::fair_save_migration::nearest_reachable_landing;
use super::northstar_treasure_save_migration::landing;

// The old two-lane crossing and Gate 5 share a save identity. Stay on the
// player's side of the former boundary, on the same row wherever possible.
pub(crate) fn restore_fair_approach(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    let Some((map, saved, _, mode)) = state.overworld.snapshot_identity() else {
        return Ok(());
    };
    let x = match (map, saved.x, saved.y) {
        ("MnR05C00R02", 0..=15, 8..=9) => 18,
        (FAIR_MAP, 94..=95, 64..=65) => 93,
        _ => return Ok(()),
    };
    if mode.traversal_state() != PlayerTraversalState::Walk || data.fair_gate_landing().is_none() {
        return Ok(());
    }

    let mut room = data.overworld_session_for_traversal_with_state(
        map,
        TilePosition::new(x, saved.y),
        state.frame_counter,
        mode.traversal_state(),
        Some(state),
    )?;
    if !collision::sample_collision(&room.map, &room.tileset, saved).is_some_and(|square| {
        collision::describe_collision(square.permission).terrain == Terrain::Wall
    }) {
        return Ok(());
    }

    // From the westernmost pines the main road's actors were offscreen.
    // Keep existing slots and populate the newly visible part of the map.
    room.set_time(state.time.registers.hours, state.time.time_of_day);
    room.sync_event_flag_memory(&state.flags);
    data.apply_saved_overworld_overrides(&mut room, state)?;
    room.finish_map_object_setup()?;
    if room
        .occupied_tiles_checked()?
        .iter()
        .any(|actor| actor.tile == room.player.tile)
    {
        room.player.tile = landing(&room, mode.traversal_state())?
            .with_context(|| format!("no open square at the former fair crossing on {map}"))?;
        room.finish_map_object_setup()?;
    }
    save_new_footing(state, &room)
}

// Follow the original trail back from the closed Itasca bypass. The shortest
// geometric jump could put the player across a lake, ledge or gatehouse.
pub(crate) fn restore_itasca_path(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    const DIRECTIONS: [Direction; 4] = [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ];
    let Some((map, saved, _, mode)) = state.overworld.snapshot_identity() else {
        return Ok(());
    };
    if !matches!(map, "MnLakeItasca" | "MnR14C00R00")
        || mode.traversal_state() != PlayerTraversalState::Walk
    {
        return Ok(());
    }
    let edits = state.map_block_overrides.get(map);
    let previous_block = |p: TilePosition| {
        let (x, y) = (u16::try_from(p.x).ok()?, u16::try_from(p.y).ok()?);
        if edits.is_some_and(|blocks| blocks.contains_key(&(x / 2, y / 2))) {
            return None;
        }
        data.itasca_previous_block(map, x, y)
    };
    if previous_block(saved).is_none() {
        return Ok(());
    }

    let module = data.map_module(map)?;
    let mut room = OverworldSession::with_events_and_objects(
        data.overworld_map(map)?,
        module.events.clone(),
        module.objects.clone(),
        data.tileset_collision(&module.attributes.tileset_name)?,
        saved,
    );
    room.frame = state.frame_counter;
    room.set_time(state.time.registers.hours, state.time.time_of_day);
    room.sync_event_flag_memory(&state.flags);
    data.apply_saved_overworld_overrides(&mut room, state)?;
    let current = |p| collision::sample_collision(&room.map, &room.tileset, p);
    let previous = |p| {
        let now = current(p)?;
        let Some(id) = previous_block(p) else {
            return Some(now.permission);
        };
        let block = room.tileset.metatiles.get(usize::from(id))?;
        Some(block.collision[now.quadrant])
    };
    let trail = |permission| matches!(permission, permissions::FLOOR | permissions::TALL_GRASS);
    // A cove can replace dry ground just as the new tree line can. Leave
    // every valid square, including the two-layer footbridge, alone.
    if !previous(saved).is_some_and(trail)
        || DIRECTIONS.into_iter().any(|direction| {
            collision::can_enter_tile(
                &room.map,
                &room.tileset,
                saved,
                direction,
                mode.traversal_state(),
            )
        })
    {
        return Ok(());
    }

    let occupied = room.occupied_tiles_checked()?;
    let clear = |p: TilePosition| {
        let at = |x, y| raw_event_tile_to_runtime_tile_checked(x, y) == Some(p);
        current(p).is_some_and(|square| trail(square.permission))
            && !room.map_events.warps.iter().any(|w| at(w.x, w.y))
            && !room.map_events.coord_events.iter().any(|e| at(e.x, e.y))
            && !room
                .objects
                .iter()
                .any(|o| object_tile_position_checked(o) == Some(p))
            && !occupied.iter().any(|actor| actor.tile == p)
    };
    room.player.tile = nearest_reachable_landing(saved, mode.traversal_state(), previous, |p| {
        clear(p) && DIRECTIONS.into_iter().any(|dir| clear(p.moved(dir)))
    })
    .with_context(|| format!("no surviving trail on {map} from {saved:?}"))?;
    room.finish_map_object_setup()?;
    save_new_footing(state, &room)
}

fn save_new_footing(state: &mut GameState, room: &OverworldSession) -> Result<()> {
    if let Some(memory) = state.map_object_overrides.get_mut(&room.map.name) {
        let roster = &mut memory.object_structs;
        roster.structs = room.object_struct_roster_memory()?.structs;
        roster.player_last_tile = None;
        roster.player_last_tile_occupied_remaining_frames = 0;
        roster.last_step_direction = None;
    }
    if let OverworldMemory::Active { tile, .. } = &mut state.overworld {
        *tile = room.player.tile;
    }
    Ok(())
}

// The Craft House moved without a pack identity change. Resume on the sidewalk
// directly south of its new footprint before checking the saved tile for walls.
pub(crate) fn restore_craft_house_landing(data: &GameDataSet, state: &mut GameState) {
    let OverworldMemory::Active {
        map_name,
        tile,
        mode,
        ..
    } = &mut state.overworld
    else {
        return;
    };
    if map_name != "MnStPaul"
        || !matches!((tile.x, tile.y), (24..=27, 18..=19))
        || mode.traversal_state() != PlayerTraversalState::Walk
    {
        return;
    }
    let Some(city) = data.maps.get("MnStPaul") else {
        return;
    };
    let Some([door, sidewalk]) = city.events.warps.get(18..20) else {
        return;
    };
    let column = tile.x as u16 / 2;
    let house = 9 * 40 + 12;
    let walk = house + 40;
    if city.attributes.tileset_name == "kanto_glacier_rail"
        && (city.attributes.width, city.attributes.height) == (40, 34)
        && matches!(city.blocks.get(house..house + 2), Some([0x9c, 0x9d]))
        && matches!(city.blocks.get(walk..walk + 2), Some([0x55, 0x55]))
        && (door.index, door.x, door.y, door.target_warp_id) == (19, 25, 19, 3)
        && door.target_map == "MN_SPX_FAIR_CRAFT_HOUSE"
        && (sidewalk.index, sidewalk.x, sidewalk.y, sidewalk.target_warp_id) == (20, 25, 20, 20)
        && sidewalk.target_map == "MN_ST_PAUL"
        && !state.map_block_overrides.get("MnStPaul").is_some_and(|blocks| {
            blocks.contains_key(&(column, 9)) || blocks.contains_key(&(column, 10))
        })
    {
        tile.y = 20;
    }
}

// A fresh Daybreak home checkpoint can retain the completed Gear setup.
// Keep its exact record on resume. No other control sequence is portable.
pub(super) fn completed_home_setup(state: &GameState) -> bool {
    let Some(("MnWinonaHome1F", ..)) = state.overworld.snapshot_identity() else {
        return false;
    };
    let [jump, end] = state.script_runtime.control_events.as_slice() else {
        return false;
    };
    jump.kind == ScriptControlRuntimeKind::Jump
        && jump.source_script == "MnWHomeGearCallback"
        && jump.command_index == 1
        && jump.target_script.as_deref() == Some("MnWHomeGearCallbackDone")
        && end.kind == ScriptControlRuntimeKind::End
        && end.source_script == "MnWHomeGearCallbackDone"
        && end.command_index == 0
        && end.target_script.is_none()
}

pub(super) fn check_landing(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    let Some((map, tile, facing, mode)) = state.overworld.snapshot_identity() else {
        return Ok(());
    };
    let Some(actor) = data.map_module(map)?.objects.iter().find(|o| {
        (o.script.starts_with("MN_CASEY_")
            || matches!(
                o.script.as_str(),
                "MN_ELY_SCARF"
                    | "MN_ELY_RADIO"
                    | "MN_ELY_NELL"
                    | "MN_ELY_TAMARACK"
                    | "MN_ELY_CASEY"
                    | "MN_ELY_GREYTAG"
                    | "MnMillMiri"
                    | "MnLakeJudge"
            ))
            && object_tile_position_checked(o) == Some(tile)
    }) else {
        return Ok(());
    };
    let mut world = data.overworld_session_for_traversal_with_state(
        map,
        tile,
        state.frame_counter,
        mode.traversal_state(),
        Some(state),
    )?;
    world.player.mode = mode;
    world.player.facing = facing;
    world.set_time(state.time.registers.hours, state.time.time_of_day);
    world.sync_event_flag_memory(&state.flags);
    data.apply_saved_overworld_overrides(&mut world, state)?;
    // Evaluate the real Continue callbacks on a copy. Never replay a story
    // script, award a discovery or reset an existing local's movement.
    data.apply_map_setup_callbacks(&mut state.clone(), &mut world, map, "MAPSETUP_CONTINUE")?;
    if world.is_object_visible(actor) {
        let next = landing(&world, mode.traversal_state())?
            .with_context(|| format!("no open square by {} in {map}", actor.script))?;
        if let OverworldMemory::Active { tile, .. } = &mut state.overworld {
            *tile = next;
        }
    }
    Ok(())
}

// The expanded halls retain their old entrances, but the new exhibit cases
// cover two columns of the former eastern aisle. Move only those checkpoints
// to the adjacent aisle, preserving facing, actors, inventory and quest flags.
pub(crate) fn restore_exhibit_aisle(data: &GameDataSet, state: &mut GameState) {
    let OverworldMemory::Active { map_name, tile, mode, .. } = &mut state.overworld else {
        return;
    };
    if mode.traversal_state() != PlayerTraversalState::Walk {
        return;
    }
    let Some(room) = data.maps.get(map_name) else {
        return;
    };
    match (map_name.as_str(), room.attributes.width, room.attributes.height, tile.x) {
        ("MnMinneapolisGrainExchange", 13, 8, 12 | 13)
        | ("MnMinneapolisFoundryMuseum", 12, 8, 10 | 11) => {}
        _ => return,
    }
    let row = match tile.y {
        1 => 2,
        6 => 5,
        7 => 8,
        _ => return,
    };
    let Some(bank) = data.tilesets.get(&room.attributes.tileset_name) else {
        return;
    };
    let x = tile.x as usize;
    let collision = |y: usize| {
        let block = room.blocks.get(y / 2 * usize::from(room.attributes.width) + x / 2)?;
        bank.collision.get(&format!("{block:02x}"))?.get(y % 2 * 2 + x % 2).map(String::as_str)
    };
    if collision(tile.y as usize) == Some("WALL") && collision(row) == Some("FLOOR") {
        tile.y = row as i16;
    }
}
