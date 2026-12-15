//! Preserve the saved position except for a newly occupied visitor square.
use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::state::{GameState, OverworldMemory, ScriptControlRuntimeKind};
use crystal_core::world::session::object_tile_position_checked;

use super::northstar_treasure_save_migration::landing;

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
