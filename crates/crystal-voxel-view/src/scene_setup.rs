//! Allocate retained 3D scenes only when a player requests the renderer.

use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{IntoScheduleConfigs, Res, SystemCondition, run_once};
use crystal_render_api::WorldRenderSet;

use crate::VoxelViewSettings;

pub(super) fn requested(settings: Res<VoxelViewSettings>) -> bool {
    settings.enabled
}

/// Keyboard, gamepad and settings changes have all landed by extraction.
/// Flush spawned cameras and resources before the same frame's render sync.
/// Short-circuiting leaves the one-shot pending throughout classic play.
pub(super) fn on_demand<M>(
    systems: impl IntoScheduleConfigs<ScheduleSystem, M>,
) -> ScheduleConfigs<ScheduleSystem> {
    systems
        .after(WorldRenderSet::PresentationExtract)
        .before(WorldRenderSet::RenderSync)
        .run_if(requested.and_then(run_once))
}
