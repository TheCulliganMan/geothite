//! Merge Josie's current stop into an older checkpoint without rerunning room callbacks.

use anyhow::{Result, ensure};
use crystal_assets::{GameDataSet, northstar_friend};
use crystal_core::state::GameState;
use crystal_core::systems::map_context;

use super::northstar_treasure_save_migration;

pub(super) fn reconcile(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    let Some((map, tile, facing, mode)) = state.overworld.snapshot_identity() else {
        return Ok(());
    };
    let mut stops = data
        .map_module(map)?
        .objects
        .iter()
        .filter_map(|actor| actor.object_identifier.as_deref())
        .filter(|id| northstar_friend::STOPS.iter().any(|stop| stop.actor == *id))
        .peekable();
    if stops.peek().is_none() {
        return Ok(());
    }
    let current = northstar_friend::current_stop(|flag| {
        state
            .flags
            .is_event_flag_set(flag)
            .expect("valid friend milestone")
    });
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
    // Continue restores a live roster. Repeat only Josie's object masks, even
    // when two of her visits use different tiles of the same route.
    for id in stops {
        room.delete_loaded_object_struct(id);
        room.shown_object_identifiers.remove(id);
        room.hidden_object_identifiers.insert(id.to_owned());
        if northstar_friend::STOPS[current].actor != id {
            continue;
        }
        let at = room.object_runtime_tile_by_id(id)?;
        // If a wandering local is already here or the player can't safely
        // step aside, defer this appearance to the next ordinary map entry.
        if room.visible_object_at_checked(at)?.is_some() {
            continue;
        }
        if at == tile {
            let Some(landing) =
                northstar_treasure_save_migration::landing(&room, mode.traversal_state())?
            else {
                continue;
            };
            room.player.tile = landing;
        }
        room.hidden_object_identifiers.remove(id);
        room.shown_object_identifiers.insert(id.to_owned());
        ensure!(
            room.copy_object_struct_for_appear(id)?,
            "no slot for {id} in {map}"
        );
    }
    map_context::sync_state_object_overrides(state, &room)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};
    use crystal_core::map::CoordEvent;
    use crystal_core::state::GameState;
    use crystal_core::systems::map_context;
    use crystal_core::world::map::{Direction, TilePosition};

    use super::super::gym_tests;

    #[test]
    fn friend_migration_preserves_local_actors_and_only_shows_the_current_stop() -> Result<()> {
        const NAME: &str = "MnR01C00R00";
        const TRAIL: &str = "MN_FRIEND_TRAIL";
        const BLUFF: &str = "MN_FRIEND_BLUFF";
        let mut data = gym_tests::data();
        let mut map = gym_tests::map(NAME);
        let mut local = gym_tests::actor();
        local.x = 1;
        local.y = 2;
        map.objects.push(local);
        map.events.coord_events.push(CoordEvent {
            x: 2,
            y: 3,
            scene_id: String::new(),
            script_name: "MeetTrainer".into(),
        });
        data.maps.insert(NAME.into(), map);
        let original = TilePosition::new(2, 2);
        let mut room = data.overworld_session(NAME, original, 0)?;
        room.player.facing = Direction::Left;
        let mut base = GameState::reset_wram_for_new_game();
        base.flags
            .set_event_flag("EVENT_MN_WINONA_CYNDAQUIL", true)?;
        map_context::sync_state_object_overrides(&mut base, &room)?;
        let map = data.maps.get_mut(NAME).context("test route")?;
        for (id, x) in [(TRAIL, 2), (BLUFF, 5)] {
            let mut actor = gym_tests::actor();
            actor.object_identifier = Some(id.into());
            actor.event_flag = "-1".into();
            actor.x = x;
            actor.y = 2;
            map.objects.push(actor);
        }
        for (met, visited, visible, position) in [
            (false, false, Some(TRAIL), TilePosition::new(3, 2)),
            (true, false, None, original),
            (true, true, Some(BLUFF), original),
        ] {
            let mut state = base.clone();
            state.flags.set_event_flag("EVENT_MN_JOSIE_MET", met)?;
            state
                .flags
                .set_event_flag("EVENT_MN_JOSIE_FARM_VISIT", visited)?;
            let before = state.clone();
            super::reconcile(&data, &mut state)?;
            let (_, tile, direction, _) =
                state.overworld.snapshot_identity().context("overworld")?;
            assert_eq!((tile, direction), (position, Direction::Left));
            assert_eq!(state.flags, before.flags);
            let memory = &state.map_object_overrides[NAME];
            let slots = &memory.object_structs.structs;
            assert_eq!(
                slots[0],
                before.map_object_overrides[NAME].object_structs.structs[0]
            );
            for (index, id) in [(2, TRAIL), (3, BLUFF)] {
                let shown = visible == Some(id);
                assert_eq!(memory.hidden_object_identifiers.contains(id), !shown);
                assert_eq!(memory.shown_object_identifiers.contains(id), shown);
                assert_eq!(
                    slots.iter().any(|slot| slot.map_object_index == index),
                    shown
                );
            }
        }
        Ok(())
    }
}
