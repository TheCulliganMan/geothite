//! Retire the old checkpoint masks and positions in Continue's active room.

use std::collections::BTreeMap;

use anyhow::Result;
use crystal_assets::GameDataSet;
use crystal_core::state::GameState;
use crystal_core::systems::map_context;
use crystal_core::world::session::object_tile_position_checked;

pub(super) fn reconcile(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    let Some((map, tile, facing, mode)) = state.overworld.snapshot_identity() else {
        return Ok(());
    };
    if !map.starts_with("Mn") {
        return Ok(());
    }
    let mut workers = BTreeMap::new();
    for (index, actor) in data.map_module(map)?.objects.iter().enumerate() {
        let Some(id) = actor.object_identifier.as_deref() else {
            continue;
        };
        if actor.sprite != "SPRITE_OFFICER"
            || !actor.script.starts_with("MnShift")
            || !matches!((actor.hram_x, actor.hram_y), (-1, 3 | 4))
        {
            continue;
        }
        if let Some(memory) = state.map_object_overrides.get_mut(map) {
            memory.objects.remove(id);
            memory.hidden_object_identifiers.remove(id);
            memory.shown_object_identifiers.remove(id);
        } else if object_tile_position_checked(actor) != Some(tile) {
            continue;
        }
        workers.insert(u8::try_from(index + 1)?, id);
    }
    if workers.is_empty() {
        return Ok(());
    }
    // A live slot takes precedence over its authored home on Continue.
    if let Some(memory) = state.map_object_overrides.get_mut(map) {
        memory
            .object_structs
            .structs
            .retain(|slot| !workers.contains_key(&slot.map_object_index));
    }
    let mut room = data.overworld_session_for_traversal_with_state(
        map,
        tile,
        state.frame_counter,
        mode.traversal_state(),
        Some(state),
    )?;
    room.player.facing = facing;
    room.player.mode = mode;
    room.set_time(state.time.registers.hours, state.time.time_of_day);
    room.sync_event_flag_memory(&state.flags);
    data.apply_saved_overworld_overrides(&mut room, state)?;

    // Keep the player's exact save spot and any wandering local's live tile.
    // A worker whose post is occupied can return on the next map entry.
    for (&index, &id) in &workers {
        if !room.is_object_visible(&room.objects[usize::from(index - 1)]) {
            continue;
        }
        let post = room.object_runtime_tile_by_id(id)?;
        if post == tile
            || room.visible_object_at_checked(post)?.is_some_and(|(other, _)| {
                other != u16::from(index)
            })
        {
            room.delete_loaded_object_struct(id);
            room.hidden_object_identifiers.insert(id.to_owned());
        }
    }
    if let Some(memory) = state.map_object_overrides.get_mut(map) {
        room.finish_map_object_setup()?;
        let roster = room.object_struct_roster_memory()?;
        memory.hidden_object_identifiers = room.hidden_object_identifiers;
        let slots = &mut memory.object_structs.structs;
        slots.extend(
            roster
                .structs
                .into_iter()
                .filter(|slot| workers.contains_key(&slot.map_object_index)),
        );
        slots.sort_by_key(|slot| slot.slot);
    } else if !room.hidden_object_identifiers.is_empty() {
        map_context::sync_state_object_overrides(state, &room)?;
    }
    Ok(())
}
