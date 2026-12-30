//! A stationary camera inside the Boundary Waters Preserve needs the same
//! admitted, disposable field fixture in the Guide and the location renderer.

use anyhow::{Context, Result, ensure};
use crystal_assets::SafariAdmissionOutcome;
use crystal_core::systems::field_moves::CANOE_ITEM;
use crystal_core::systems::map_context::SpawnMemoryUpdate;
use crystal_core::systems::safari::ADMISSION_FEE;
use crystal_core::world::map::TilePosition;
use crystal_runtime::{CrystalRuntime, RuntimeGameShell};

/// Start with a fresh shell at the configured ranger. Never use a player save.
pub(super) fn enter(
    shell: &mut RuntimeGameShell,
    runtime: &CrystalRuntime,
    name: &str,
    start: (i16, i16),
) -> Result<()> {
    let data = runtime.data();
    let zone = data.safari_zone.as_ref().context("missing preserve")?;
    ensure!(zone.maps.contains_key(name), "not a preserve section");
    let gate = &zone.return_to;
    let (state, world) = shell.session_mut().state_and_overworld_mut();
    state.money = ADMISSION_FEE;
    ensure!(
        state
            .bag
            .add_item(&data.items[CANOE_ITEM], 1)
            .map_err(anyhow::Error::msg)?
    );
    world.set_player_facing(gate.facing);
    data.commit_overworld_snapshot(state, world, SpawnMemoryUpdate::Preserve);
    let music = runtime.music_ids();
    let admission = data.admit_safari(state, world, true, &music)?;
    ensure!(matches!(admission, SafariAdmissionOutcome::Admitted), "ranger declined admission");
    data.transition_overworld_session(
        state,
        world,
        name,
        TilePosition::new(start.0, start.1),
        SpawnMemoryUpdate::Preserve,
        &music,
    )?;
    data.validate_saved_safari_references(state)
}
