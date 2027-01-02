//! Count scheduled 3D color draws after batching. A multi-draw is one API
//! call, regardless of instance count or the GPU's subsequent visibility test.
use bevy::camera::Camera3d;
use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d};
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Query, Res, With};
use bevy::render::render_phase::{
    BinnedPhaseItem, BinnedRenderPhase, PhaseItem, ViewBinnedRenderPhases, ViewSortedRenderPhases,
};
use bevy::render::view::ExtractedView;

#[derive(Default, serde::Serialize)]
pub(super) struct Geometry {
    largest_view_px: [u32; 2],
    opaque: usize,
    alpha_mask: usize,
    transparent: usize,
}

#[derive(SystemParam)]
pub(super) struct Phases<'w, 's> {
    views: Query<'w, 's, &'static ExtractedView, With<Camera3d>>,
    opaque: Option<Res<'w, ViewBinnedRenderPhases<Opaque3d>>>,
    masked: Option<Res<'w, ViewBinnedRenderPhases<AlphaMask3d>>>,
    transparent: Option<Res<'w, ViewSortedRenderPhases<Transparent3d>>>,
}

fn draws<T: BinnedPhaseItem>(phase: &BinnedRenderPhase<T>) -> usize {
    phase.multidrawable_meshes.len()
        + phase.batchable_meshes.len()
        + phase
            .unbatchable_meshes
            .values()
            .map(|bin| bin.entities.len())
            .sum::<usize>()
        + phase
            .non_mesh_items
            .values()
            .map(|bin| bin.entities.len())
            .sum::<usize>()
}

impl Phases<'_, '_> {
    pub(super) fn sample(&self) -> Geometry {
        let mut result = Geometry::default();
        for view in &self.views {
            let id = &view.retained_view_entity;
            let [_, _, width, height] = view.viewport.to_array();
            if width * height > result.largest_view_px.iter().product::<u32>() {
                result.largest_view_px = [width, height];
            }
            if let Some(phase) = self.opaque.as_ref().and_then(|phases| phases.get(id)) {
                result.opaque += draws(phase);
            }
            if let Some(phase) = self.masked.as_ref().and_then(|phases| phases.get(id)) {
                result.alpha_mask += draws(phase);
            }
            if let Some(phase) = self.transparent.as_ref().and_then(|phases| phases.get(id)) {
                let mut index = 0;
                while let Some(item) = phase.items.get_index(index) {
                    let count = item.1.batch_range().len();
                    result.transparent += usize::from(count != 0);
                    index += count.max(1);
                }
            }
        }
        result
    }
}
