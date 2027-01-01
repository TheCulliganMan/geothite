//! Merge Lena's current stop into an older checkpoint without rerunning room callbacks.

use anyhow::{Result, ensure};
use crystal_assets::{GameDataSet, northstar_friend};
use crystal_core::models::Pokemon;
use crystal_core::state::{BattleMemory, GameState, ScriptControlRuntimeKind};
use crystal_core::systems::map_context;

use super::northstar_treasure_save_migration;

// The new walk and name swap shipped against the same pack identity. Both
// primary and backup slots need this translation before normal validation.
pub(crate) fn restore_trail_checkpoint(data: &GameDataSet, state: &mut GameState) {
    restore_trainer_name(data, state);
    let runtime = &mut state.script_runtime;
    if runtime.pending_text_wait.is_some()
        || runtime.next_script.is_some()
        || !runtime.call_stack.is_empty()
    {
        return;
    }

    // The old entry played the photo dialogue inline. Both lanes now have
    // identical text commands three rows earlier. These are history only.
    const ENTRY: &str = "MnN2SouthJosieEntry";
    const PHOTO: &str = "MnN2SouthPhoto24";
    let has_walk = data.maps.get("MnR01C00R00")
        .is_some_and(|route| route.scripts.contains_key(PHOTO));
    if has_walk {
        for event in &mut runtime.text_events {
            if event.source_script == ENTRY && (6..=11).contains(&event.command_index) {
                event.source_script = PHOTO.into();
                event.command_index -= 3;
            }
        }
    }
    let move_end = |script: &mut String, index: &mut usize| {
        if has_walk && script == ENTRY && *index == 14 {
            *script = PHOTO.into();
            *index = 13;
        } else if matches!(script.as_str(), "MN_FRIEND_NELSON" | "MnJosieTrailPlan")
            && let Some(rows) = data.compiled_script_body(script).and_then(|v| v.as_array())
            && rows.len().checked_sub(2) == Some(*index)
            && rows[*index]["command"] == "scall"
            && rows[*index + 1]["command"] == "end"
        {
            // The departure call was inserted immediately before the old end.
            *index += 1;
        }
    };
    if let Some(end) = &mut runtime.script_ended {
        move_end(&mut end.source_script, &mut end.command_index);
    }
    for event in &mut runtime.control_events {
        if event.kind == ScriptControlRuntimeKind::End {
            move_end(&mut event.source_script, &mut event.command_index);
        }
    }
}

fn restore_trainer_name(data: &GameDataSet, state: &mut GameState) {
    let BattleMemory::Trainer {
        trainer_id,
        trainer_name,
        enemy_pokemon,
        enemy_party,
        battle_type,
        ..
    } = &mut state.battle
    else {
        return;
    };
    let Some(trainer) = data.trainers.get(trainer_id.as_str()) else {
        return;
    };
    let (old, new) = match trainer_id.as_str() {
        "MN_R01_T02" => ("LENA", "JOSIE"),
        id if id.starts_with("MN_JOSIE_") => ("JOSIE", "LENA"),
        _ => return,
    };
    if battle_type == "BATTLETYPE_LINK" || trainer_name != old || trainer.name != new {
        return;
    }
    *trainer_name = new.into();
    let rename = |mon: &mut Pokemon| {
        if mon.original_trainer_name == old {
            mon.original_trainer_name = new.into();
        }
    };
    rename(enemy_pokemon);
    enemy_party.iter_mut().for_each(rename);
    if let Some(combat) = &mut state.script_runtime.active_battle_combat {
        rename(&mut combat.enemy);
        combat.enemy_party.iter_mut().for_each(rename);
    }
}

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
    // Continue restores a live roster. Repeat only Lena's object masks, even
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
