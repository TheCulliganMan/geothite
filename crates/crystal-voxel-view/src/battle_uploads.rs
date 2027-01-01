//! Prepare pose-independent battle meshes while the real camera is fitting.
//! Only the main world publishes handles, at most one new actor per hidden update.
use std::sync::Arc;

use bevy::prelude::{Assets, Handle, Mesh, Quat};
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::{Task, futures_lite::future};
use crystal_render_api::{VisualBattleBattler, VisualBattleFrame};

use super::{ActorKey, BattleScene, actor_mesh, layout_uses_species_model, uses_source_picture};
use crate::mesh::SurfaceMeshData;
use crate::species_rig::SpeciesRig;

pub(super) fn modeled(frame: &VisualBattleFrame, battler: &VisualBattleBattler) -> bool {
    layout_uses_species_model(frame, battler)
        && !uses_source_picture(frame, battler)
        && (!battler.shiny || battler.model_palette.is_some())
        && battler.pokedex_size_m.is_some_and(|v| v.is_finite() && v > 0.)
}

pub(super) struct Baked {
    mesh: Mesh,
    colors: Option<Vec<[f32; 4]>>,
    appearance: Option<Arc<SurfaceMeshData>>,
}

pub(super) struct Uploaded {
    pub mesh: Handle<Mesh>,
    pub colors: Option<Vec<[f32; 4]>>,
    pub appearance: Option<Arc<SurfaceMeshData>>,
}

impl Baked {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn neutral(rig: &SpeciesRig) -> Self {
        let (mesh, colors) = actor_mesh(&rig.neutral, Some(rig), Quat::IDENTITY, false);
        Self { mesh, colors, appearance: None }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn payload_bytes(&self) -> usize {
        use bevy::mesh::Indices;
        let indices = match self.mesh.indices() {
            Some(Indices::U16(values)) => values.capacity() * 2,
            Some(Indices::U32(values)) => values.capacity() * 4,
            None => 0,
        };
        self.mesh.get_vertex_buffer_size() + indices
            + self.colors.as_ref().map_or(0, |colors| colors.capacity() * 16)
    }

    pub(super) fn publish(self, meshes: &mut Assets<Mesh>) -> Uploaded {
        let _trace = crate::loading_trace::span("battle.actor_upload", || serde_json::json!({}));
        Uploaded {
            mesh: meshes.add(self.mesh),
            colors: self.colors,
            appearance: self.appearance,
        }
    }
}

pub(super) fn build(
    data: &SurfaceMeshData,
    rig: Option<&SpeciesRig>,
    key: &ActorKey,
    rotation: Quat,
    vertex_lighting: bool,
) -> Baked {
    let _trace = crate::loading_trace::span("battle.prepare_mesh", || {
        serde_json::json!({"species":key.species.as_ref()})
    });
    let appearance = key.model_palette.map(|palette| {
        Arc::new(crate::pokemon_appearance::mesh(data, palette, rig))
    });
    let (mesh, colors) = actor_mesh(appearance.as_deref().unwrap_or(data), rig, rotation, vertex_lighting);
    Baked { mesh, colors, appearance }
}

#[derive(Default)]
pub(super) struct Lineup {
    pub native: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) prefetch: super::BattleMeshPrefetch,
    #[cfg(not(target_arch = "wasm32"))]
    tasks: [Option<(ActorKey, Task<Baked>)>; 4],
    ready: [Option<(ActorKey, Uploaded)>; 4],
}

impl Lineup {
    pub(super) fn take(&mut self, slot: usize, key: &ActorKey) -> Option<Uploaded> {
        self.ready[slot].take().filter(|(prepared, _)| prepared == key).map(|(_, mesh)| mesh)
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn stage(_: &mut BattleScene, _: &VisualBattleFrame, _: bool, _: &mut Assets<Mesh>) -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn stage(
    scene: &mut BattleScene,
    frame: &VisualBattleFrame,
    preparing: bool,
    meshes: &mut Assets<Mesh>,
) -> bool {
    // Vertex paint depends on the final camera-relative rotation. That path,
    // restored battles and direct visual previews retain exact synchronous poses.
    if !scene.uploads.native || scene.vertex_lighting {
        return false;
    }
    let Some(pool) = crate::BattleWorkers::get() else { return false };
    let mut published = false;
    let mut pending = false;
    for slot in 0..4 {
        let Some(battler) = frame.actor(slot).filter(|b| {
            preparing && !frame.models_pending && modeled(frame, b)
        }) else {
            scene.uploads.tasks[slot] = None;
            scene.uploads.ready[slot] = None;
            continue;
        };
        let key = ActorKey::for_battler(battler, true);
        if scene.actor(slot).is_some_and(|actor| actor.key == key) {
            scene.uploads.tasks[slot] = None;
            scene.uploads.ready[slot] = None;
            continue;
        }
        let uploads = &mut scene.uploads;
        if uploads.ready[slot].as_ref().is_some_and(|(id, _)| *id == key) {
            continue;
        }
        uploads.ready[slot] = None;
        if uploads.tasks[slot].as_ref().is_none_or(|(id, _)| *id != key) {
            uploads.tasks[slot] = None;
            let Some(rig) = crate::battle_species_models::rig(battler.model_id()) else {
                continue;
            };
            // Each actor can mutate its colors independently. Consume the
            // prepared buffer once, under the same one-upload-per-update cap.
            if key.model_palette.is_none() && published && uploads.prefetch.contains(rig) {
                pending = true;
                continue;
            }
            if key.model_palette.is_none() && !published
                && let Some(baked) = uploads.prefetch.take(rig)
            {
                let _trace = crate::loading_trace::span("battle.publish_prefetched", || {
                    serde_json::json!({"slot": slot, "species": key.species.as_ref()})
                });
                uploads.ready[slot] = Some((key, baked.publish(meshes)));
                published = true;
                continue;
            }
            let job_key = key.clone();
            let task = pool.spawn("mesh", move || {
                build(&rig.neutral, Some(rig), &job_key, Quat::IDENTITY, false)
            });
            uploads.tasks[slot] = Some((key.clone(), task));
        }
        let Some((_, task)) = &mut uploads.tasks[slot] else { continue };
        if !published && let Some(baked) = future::block_on(future::poll_once(task)) {
            uploads.tasks[slot] = None;
            uploads.ready[slot] = Some((key, baked.publish(meshes)));
            published = true;
        } else {
            pending = true;
        }
    }
    pending
}
