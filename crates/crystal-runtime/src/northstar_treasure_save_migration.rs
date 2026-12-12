//! Keep Continue's current-room object image in sync with the treasure revision.

use std::collections::BTreeSet;
use std::collections::btree_map::Entry;

use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::state::{GameState, OverworldMemory, OverworldObjectMemory};
use crystal_core::world::collision::{self, PlayerTraversalState, permissions};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::{self, OverworldSession};

pub(super) fn reconcile(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    let OverworldMemory::Active {
        map_name,
        tile,
        mode,
        ..
    } = &state.overworld
    else {
        return Ok(());
    };
    if !map_name.starts_with("Mn") {
        return Ok(());
    }
    let map = data.map_module(map_name)?;
    let mut changed = BTreeSet::new();
    for (index, actor) in map.objects.iter().enumerate() {
        let Some(id) = actor.object_identifier.as_deref() else {
            continue;
        };
        if actor.object_type == "OBJECTTYPE_ITEMBALL" {
            if let Some(home) = state
                .map_object_overrides
                .get_mut(map_name)
                .and_then(|memory| memory.objects.get_mut(id))
            {
                if (home.x, home.y) == (actor.x, actor.y) {
                    continue;
                }
                (home.x, home.y) = (actor.x, actor.y);
            } else if session::object_tile_position_checked(actor) != Some(*tile) {
                continue;
            }
        } else if id.starts_with("MN_TREASURE_") {
            let Some(memory) = state.map_object_overrides.get_mut(map_name) else {
                continue;
            };
            let Entry::Vacant(home) = memory.objects.entry(id.to_owned()) else {
                continue;
            };
            home.insert(OverworldObjectMemory {
                x: actor.x,
                y: actor.y,
            });
        } else {
            continue;
        }
        changed.insert(u8::try_from(index + 1)?);
    }
    if changed.is_empty() {
        return Ok(());
    }

    // A saved live sprite wins over its map event on Continue. Reallocate only
    // the stationary pickups and new obstacles in view, preserving all other
    // slots, trainer positions, visibility receipts and movement history.
    if let Some(memory) = state.map_object_overrides.get_mut(map_name) {
        memory
            .object_structs
            .structs
            .retain(|actor| !changed.contains(&actor.map_object_index));
    }
    let mut room = data.overworld_session_for_traversal_with_state(
        map_name,
        *tile,
        state.frame_counter,
        mode.traversal_state(),
        Some(state),
    )?;
    room.set_time(state.time.registers.hours, state.time.time_of_day);
    room.sync_event_flag_memory(&state.flags);
    data.apply_saved_overworld_overrides(&mut room, state)?;
    room.finish_map_object_setup()?;
    let overlap = changed.iter().any(|&index| {
        let actor = &room.objects[usize::from(index - 1)];
        actor.object_type == "OBJECTTYPE_ITEMBALL"
            && session::object_tile_position_checked(actor) == Some(*tile)
            && room.is_object_visible(actor)
    });
    if overlap {
        room.player.tile = landing(&room, mode.traversal_state())?
            .with_context(|| format!("no safe landing beside moved item in {}", room.map.name))?;
        room.finish_map_object_setup()?;
    }
    if let Some(memory) = state.map_object_overrides.get_mut(map_name) {
        let roster = room.object_struct_roster_memory()?;
        memory.object_structs.structs.extend(
            roster
                .structs
                .into_iter()
                .filter(|actor| changed.contains(&actor.map_object_index)),
        );
        memory
            .object_structs
            .structs
            .sort_by_key(|actor| actor.slot);
    }
    if overlap && let OverworldMemory::Active { tile, .. } = &mut state.overworld {
        *tile = room.player.tile;
    }
    Ok(())
}

/// Finds a reachable, unoccupied adjacent square without triggering map events.
pub(super) fn landing(
    room: &OverworldSession,
    mode: PlayerTraversalState,
) -> Result<Option<TilePosition>> {
    let occupied = room.occupied_tiles_checked()?;
    let origin = collision::sample_collision(&room.map, &room.tileset, room.player.tile)
        .context("missing collision at saved position")?;
    for direction in [
        Direction::Down,
        Direction::Left,
        Direction::Right,
        Direction::Up,
    ] {
        let to = room.player.tile.moved(direction);
        let Some(square) = collision::sample_collision(&room.map, &room.tileset, to) else {
            continue;
        };
        let matches =
            |x: u16, y: u16| session::raw_event_tile_to_runtime_tile_checked(x, y) == Some(to);
        if matches!(
            square.permission,
            permissions::FLOOR | permissions::TALL_GRASS | permissions::LONG_GRASS
        ) && !collision::is_direction_blocked_leaving(origin.permission, direction)
            && collision::is_permission_passable(square.permission, direction, mode)
            && !occupied.iter().any(|actor| actor.tile == to)
            && !room.map_events.warps.iter().any(|w| matches(w.x, w.y))
            && !room
                .map_events
                .coord_events
                .iter()
                .any(|e| matches(e.x, e.y))
        {
            return Ok(Some(to));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};
    use crystal_core::map::CoordEvent;
    use crystal_core::state::{GameState, OverworldMemory};
    use crystal_core::systems::map_context;
    use crystal_core::world::map::{Direction, TilePosition};
    use crystal_core::world::movement::MovementMode;

    use super::super::gym_tests;
    use super::reconcile;

    #[test]
    fn treasures_preserve_claims_and_reconcile_the_active_roster() -> Result<()> {
        const NAME: &str = "MnR13Cave1F";
        let mut data = gym_tests::data();
        let mut map = gym_tests::map(NAME);
        let mut ball = gym_tests::actor();
        ball.object_identifier = Some("MN_BALL".into());
        ball.object_type = "OBJECTTYPE_ITEMBALL".into();
        ball.event_flag = "EVENT_MN_BALL".into();
        let mut local = gym_tests::actor();
        local.x = 1;
        local.y = 2;
        map.objects = vec![ball, local];
        map.events.coord_events.push(CoordEvent {
            x: 2,
            y: 3,
            scene_id: String::new(),
            script_name: "Trigger".into(),
        });
        data.maps.insert(NAME.into(), map);
        let origin = TilePosition::new(2, 2);
        let mut original = data.overworld_session(NAME, origin, 0)?;
        original.player.mode = MovementMode::Bike;
        original.player.facing = Direction::Left;
        let map = data.maps.get_mut(NAME).context("test map")?;
        map.objects[0].x = 2;
        map.objects[0].y = 2;
        let mut gate = gym_tests::actor();
        gate.object_identifier = Some("MN_TREASURE_GATE".into());
        gate.spritemovedata = "SPRITEMOVEDATA_STRENGTH_BOULDER".into();
        gate.event_flag = "-1".into();
        gate.x = 3;
        gate.y = 2;
        map.objects.push(gate);
        for claimed in [false, true] {
            let mut state = GameState::reset_wram_for_new_game();
            state.flags.set_event_flag("EVENT_MN_BALL", claimed)?;
            let mut saved = original.clone();
            saved.sync_event_flag_memory(&state.flags);
            map_context::sync_state_object_overrides(&mut state, &saved)?;
            let before = state.clone();
            reconcile(&data, &mut state)?;
            let migrated = state.clone();
            reconcile(&data, &mut state)?;
            assert_eq!(state, migrated);
            let mut expected = before;
            if let OverworldMemory::Active { tile, .. } = &mut expected.overworld
                && !claimed
            {
                *tile = TilePosition::new(2, 1);
            }
            let updated = state
                .map_object_overrides
                .remove(NAME)
                .context("updated room")?;
            let prior = expected
                .map_object_overrides
                .remove(NAME)
                .context("old room")?;
            assert_eq!(state, expected);
            let home = &updated.objects["MN_BALL"];
            assert_eq!((home.x, home.y), (2, 2));
            let slots = &updated.object_structs.structs;
            let ball = slots.iter().find(|s| s.map_object_index == 1);
            assert_eq!(
                ball.map(|s| (s.initial_tile, s.live_tile)),
                (!claimed).then_some((origin, origin))
            );
            assert_eq!(
                slots.iter().find(|s| s.map_object_index == 2),
                prior
                    .object_structs
                    .structs
                    .iter()
                    .find(|s| s.map_object_index == 2)
            );
            assert!(
                slots
                    .iter()
                    .any(|s| s.map_object_index == 3 && s.live_tile == TilePosition::new(3, 2))
            );
        }
        Ok(())
    }
}
