//! Continue from either former Ely lobby without replaying registration.

use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::state::{GameState, OverworldMemory, OverworldObjectMemory};
use crystal_core::world::collision::{self, PlayerTraversalState};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session;

const LOBBY: &str = "MnLeagueLobby";
const LANDING: TilePosition = TilePosition::new(11, 16);
// The gatehouse had only the first post. The small service hall kept it
// and added a nurse, a clerk and a challenger in that order.
const OLD_POSTS: [(u16, u16); 4] = [(5, 2), (3, 2), (8, 2), (9, 6)];

pub(super) fn restore(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    let Some((LOBBY, saved, _, mode)) = state.overworld.snapshot_identity() else {
        return Ok(());
    };
    let map = data.map_module(LOBBY)?;
    if (map.attributes.width, map.attributes.height) != (12, 9)
        || map.attributes.tileset_name != "mn_echo_league"
        || map.objects.len() != OLD_POSTS.len()
        || map.objects[0].script != "MnElyRegister"
        || map.objects[1].script != "MnLeagueNurse"
        || mode.traversal_state() != PlayerTraversalState::Walk
        || !matches!((saved.x, saved.y), (0..=11, 2..=9))
    {
        return Ok(());
    }

    // Compare the saved posts, including offscreen actors. A current save
    // can have exactly the same player tile and actor IDs as the small hall.
    if let Some(memory) = state.map_object_overrides.get(LOBBY) {
        let count = memory.objects.len();
        if !matches!(count, 1 | 4)
            || (count == 1 && (saved.x > 9 || saved.y > 7))
            || map.objects[..count]
                .iter()
                .zip(OLD_POSTS)
                .any(|(actor, post)| {
                    actor
                        .object_identifier
                        .as_ref()
                        .and_then(|id| memory.objects.get(id))
                        .map(|saved| (saved.x, saved.y))
                        != Some(post)
                })
            || memory
                .object_structs
                .structs
                .iter()
                .any(|slot| !(1..=count).contains(&usize::from(slot.map_object_index)))
        {
            return Ok(());
        }
    }

    let mut room = data.overworld_session_for_traversal_with_state(
        LOBBY,
        LANDING,
        state.frame_counter,
        PlayerTraversalState::Walk,
        Some(state),
    )?;
    // In the old footprint, only the central aisle and the two rows
    // below the counters are public. Staff bays also have walkable floor.
    if matches!((saved.x, saved.y), (8..=11, 4..=7) | (_, 8..=9))
        && collision::can_enter_tile(
            &room.map,
            &room.tileset,
            saved,
            Direction::Up,
            PlayerTraversalState::Walk,
        )
        && !map
            .objects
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
    // Match a fresh entry's viewport, retaining the poses and slots of
    // residents still in view. Continue restores both posts and live tiles.
    room.hidden_object_identifiers
        .clone_from(&memory.hidden_object_identifiers);
    room.shown_object_identifiers
        .clone_from(&memory.shown_object_identifiers);
    room.sync_event_flag_memory(&state.flags);
    for actor in &map.objects {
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
    }
    memory.object_structs.structs.retain_mut(|slot| {
        let index = usize::from(slot.map_object_index - 1);
        if !room.object_has_loaded_struct(index) {
            return false;
        }
        let post = session::object_tile_position_checked(&map.objects[index])
            .expect("League posts fit inside the lobby");
        slot.initial_tile = post;
        slot.live_tile = post;
        slot.last_tile = slot.last_tile.map(|_| post);
        true
    });
    room.restore_object_struct_roster_memory(&memory.object_structs)?;
    room.finish_map_object_setup()?;
    memory.object_structs.structs = room.object_struct_roster_memory()?.structs;
    if saved != room.player.tile {
        memory.object_structs.player_last_tile = None;
        memory
            .object_structs
            .player_last_tile_occupied_remaining_frames = 0;
        memory.object_structs.last_step_direction = None;
    }
    Ok(())
}
