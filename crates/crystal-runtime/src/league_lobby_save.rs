//! Continue from the former Ely gatehouse without replaying registration.

use anyhow::{Context, Result, ensure};
use crystal_assets::GameDataSet;
use crystal_core::state::{GameState, OverworldMemory, OverworldObjectMemory};
use crystal_core::world::collision::{self, PlayerTraversalState};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session;

const LOBBY: &str = "MnLeagueLobby";
const LANDING: TilePosition = TilePosition::new(5, 8);

pub(super) fn restore(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    let Some((LOBBY, saved, _, mode)) = state.overworld.snapshot_identity() else {
        return Ok(());
    };
    let map = data.map_module(LOBBY)?;
    let Some((registrar, staff)) = map.objects.split_first() else {
        return Ok(());
    };
    if (map.attributes.width, map.attributes.height) != (6, 5)
        || map.attributes.tileset_name != "mn_echo_league"
        || registrar.script != "MnElyRegister"
        || !staff.iter().any(|actor| actor.script == "MnLeagueNurse")
        || mode.traversal_state() != PlayerTraversalState::Walk
        || !matches!((saved.x, saved.y), (0..=9, 2..=7))
    {
        return Ok(());
    }

    // Every current checkpoint records all map objects, including actors
    // outside the camera. The old room contained just the registrar.
    if let Some(memory) = state.map_object_overrides.get(LOBBY)
        && (memory.objects.len() != 1
            || memory.objects.keys().next() != registrar.object_identifier.as_ref()
            || memory
                .object_structs
                .structs
                .iter()
                .any(|slot| slot.map_object_index != 1))
    {
        return Ok(());
    }

    let mut room = data.overworld_session_for_traversal_with_state(
        LOBBY,
        LANDING,
        state.frame_counter,
        PlayerTraversalState::Walk,
        Some(state),
    )?;
    // The floor behind the service desks is walkable but sealed off from
    // visitors. Keep the public alcove on row three when it is open.
    if saved.y > 2
        && collision::can_enter_tile(
            &room.map,
            &room.tileset,
            saved,
            Direction::Up,
            PlayerTraversalState::Walk,
        )
        && !staff
            .iter()
            .any(|actor| session::object_tile_position_checked(actor) == Some(saved))
    {
        room.player.tile = saved;
    } else if let OverworldMemory::Active { tile, facing, .. } = &mut state.overworld {
        *tile = LANDING;
        *facing = Direction::Up;
    }

    let Some(memory) = state.map_object_overrides.get_mut(LOBBY) else {
        // With no saved roster, Continue already allocates the new actors.
        return Ok(());
    };
    // Take visibility from a fresh entry at the final tile. Reuse the
    // engine's slot allocator around the registrar's saved pose and slot.
    room.sync_event_flag_memory(&state.flags);
    let mut nearby = Vec::new();
    for (index, actor) in map.objects.iter().enumerate().skip(1) {
        let id = actor
            .object_identifier
            .as_deref()
            .context("League staff ID")?;
        memory.objects.insert(
            id.to_owned(),
            OverworldObjectMemory {
                x: actor.x,
                y: actor.y,
            },
        );
        if room.object_has_loaded_struct(index) {
            nearby.push(id);
        }
    }
    room.restore_object_struct_roster_memory(&memory.object_structs)?;
    for id in nearby {
        ensure!(
            room.copy_object_struct_for_appear(id)?,
            "no slot for {id} in {LOBBY}"
        );
    }
    memory.object_structs.structs.extend(
        room.object_struct_roster_memory()?
            .structs
            .into_iter()
            .filter(|slot| slot.map_object_index > 1),
    );
    if saved != room.player.tile {
        memory.object_structs.player_last_tile = None;
        memory
            .object_structs
            .player_last_tile_occupied_remaining_frames = 0;
        memory.object_structs.last_step_direction = None;
    }
    Ok(())
}
