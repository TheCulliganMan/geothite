//! Continue a six-room Boundary Works save on the consolidated floors.

use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::systems::field_moves::CANOE_ACTIVE_MEMORY;
use crystal_core::world::map::Direction;
use crystal_core::world::movement::MovementMode;
use crystal_core::world::session::raw_event_tile_to_runtime_tile_checked;

const LANDING: &str = "MnBoundaryLanding";
const RESERVOIR: &str = "MnBoundaryReservoir";

// In the original numeric map order, starting at the current Landing ID.
const RETIRED: [(&str, &str); 6] = [
    ("MnBoundaryLift", LANDING),
    ("MnBoundarySluice", LANDING),
    ("MnBoundaryTurbine", LANDING),
    ("MnBoundaryCistern", RESERVOIR),
    ("MnBoundarySubstation", RESERVOIR),
    ("MnBoundaryDocks", RESERVOIR),
];

fn replacement(name: &str) -> Option<&'static str> {
    RETIRED
        .iter()
        .find_map(|&(old, new)| (name == old).then_some(new))
}

pub(super) fn restore(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    // These rooms are installed at runtime without changing the pack identity.
    if ![LANDING, RESERVOIR, "MnBoundaryCrossing"]
        .iter()
        .all(|name| data.maps.contains_key(*name))
        || RETIRED
            .iter()
            .any(|(name, _)| data.maps.contains_key(*name))
    {
        return Ok(());
    }
    let destination = state
        .overworld
        .snapshot_identity()
        .and_then(|(name, ..)| replacement(name));
    restore_battle_history(data, state, destination.is_some());
    for (name, _) in RETIRED {
        state.map_block_overrides.remove(name);
        state.map_object_overrides.remove(name);
        state.scenes.map_scenes.remove(name);
        state.scenes.map_scene_indices.remove(name);
    }
    if replacement(&state.scenes.current_map_name).is_some() {
        state.scenes.current_map_name.clear();
        state.scenes.scene_name.clear();
    }
    for (name, index) in [
        (
            &mut state.previous_warp_map_name,
            &mut state.previous_warp_index,
        ),
        (
            &mut state.backup_warp_map_name,
            &mut state.backup_warp_index,
        ),
        (&mut state.dig_warp_map_name, &mut state.dig_warp_index),
    ] {
        if name.as_deref().and_then(replacement).is_some() {
            *name = None;
            *index = None;
        }
    }
    if let Some(name) = destination {
        reenter(data, state, name)?;
    }
    Ok(())
}

// A battle can leave a numeric map in roaming history long after the player
// leaves the facility. Only the three vacant slots unambiguously mean an old
// room unless the save itself places the player inside one.
fn restore_battle_history(data: &GameDataSet, state: &mut GameState, inside: bool) {
    let maps = &data.runtime_map_metadata;
    let (Some(landing), Some(reservoir), Some(crossing)) = (
        maps.get("MN_BOUNDARY_LANDING"),
        maps.get("MN_BOUNDARY_RESERVOIR"),
        maps.get("MN_BOUNDARY_CROSSING"),
    ) else {
        return;
    };
    if landing.group_id != reservoir.group_id
        || landing.group_id != crossing.group_id
        || landing.map_id.checked_add(1) != Some(reservoir.map_id)
        || landing.map_id.checked_add(5) != Some(crossing.map_id)
    {
        return;
    }
    let history = &mut state.roaming_map_history;
    for (group, number) in [
        (history.current_map_group, &mut history.current_map_number),
        (history.last_map_group, &mut history.last_map_number),
    ] {
        if u16::from(group) != landing.group_id {
            continue;
        }
        let Some(index) = u16::from(*number).checked_sub(landing.map_id) else {
            continue;
        };
        if !inside && !(2..=4).contains(&index) {
            continue;
        }
        let Some(&(_, target)) = RETIRED.get(usize::from(index)) else {
            continue;
        };
        let map = if target == LANDING {
            landing
        } else {
            reservoir
        };
        if let Ok(id) = u8::try_from(map.map_id) {
            *number = id;
        }
    }
}

fn reenter(data: &GameDataSet, state: &mut GameState, name: &str) -> Result<()> {
    let tile = data
        .map_module(name)?
        .events
        .warps
        .iter()
        .find(|warp| warp.index == 2)
        .and_then(|warp| raw_event_tile_to_runtime_tile_checked(warp.x, warp.y))
        .with_context(|| format!("missing Boundary Works entrance on {name}"))?;
    state.overworld = OverworldMemory::Active {
        map_name: name.to_owned(),
        tile,
        facing: Direction::Up,
        mode: MovementMode::Normal,
    };
    let script = &mut state.script_runtime;
    script.memory.remove(CANOE_ACTIVE_MEMORY);
    script.last_talked_object = None;
    // Completed dialogue can point to a command offset in a retired script.
    // Do not consume any active script, pending choice or input fence.
    let local = |label: &str| label.starts_with("MnBasin") || label.starts_with("MN_BASIN_");
    if script
        .script_ended
        .as_ref()
        .is_some_and(|end| local(&end.source_script))
    {
        script.script_ended = None;
    }
    if !script.text_window_open && script.pending_text_wait.is_none() {
        script
            .text_events
            .retain(|event| !local(&event.source_script));
        if script.active_text_label.as_deref().is_some_and(local) {
            script.active_text_label = None;
        }
    }

    // Continue only replays tiles. Run the full entrance once on a copy, so
    // the saved flags decide who is present without changing story progress.
    data.sync_current_map_scene(state, name)?;
    let mut session = data.overworld_session(name, tile, state.frame_counter)?;
    session.player.facing = Direction::Up;
    session.set_time(state.time.registers.hours, state.time.time_of_day);
    session.sync_event_flag_memory(&state.flags);
    session.begin_map_object_setup();
    let mut arrival = state.clone();
    data.apply_map_setup_callbacks(&mut arrival, &mut session, name, "MAPSETUP_WARP")?;
    session.finish_map_object_setup()?;
    let mut objects = arrival
        .map_object_overrides
        .remove(name)
        .context("missing Boundary Works entrance objects")?;
    objects.object_structs = session.object_struct_roster_memory()?;
    state.map_object_overrides.insert(name.to_owned(), objects);
    if let Some(blocks) = arrival.map_block_overrides.remove(name) {
        state.map_block_overrides.insert(name.to_owned(), blocks);
    }
    Ok(())
}
