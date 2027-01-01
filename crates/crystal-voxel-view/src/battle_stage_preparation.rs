//! Build confirmed arena geometry without holding the main world. Entities,
//! materials and asset handles are only published by the live battle scene.
use bevy::prelude::{Mesh, Quat};
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::{Task, futures_lite::future};

use super::{
    BattleArena, GroundCover, arena_parts_with_cover, diffuse_vertex_colors, ground_material,
    kettle, venues, vertex_lit_colors,
};
use crate::mesh::SurfaceMeshData;

pub(super) struct Geometry {
    pub arena: Mesh,
    pub floor: Option<(usize, Mesh)>,
    pub gorge: Option<[Mesh; 2]>,
    pub plate: Option<(venues::soudan::Plate, Mesh)>,
}

impl Geometry {
    pub(super) fn build(stage: BattleArena, vertex_lighting: bool) -> Self {
        let _trace = crate::loading_trace::span("battle.prepare_stage", || {
            serde_json::json!({"doubles": stage.doubles, "kettle": stage.kettle,
                "vertex_lighting": vertex_lighting})
        });
        let mut stone = SurfaceMeshData::default();
        let mut falls = SurfaceMeshData::default();
        let (mut arena, floor) = if stage.kettle {
            let mut ground = SurfaceMeshData::default();
            let mut scenery = SurfaceMeshData::default();
            kettle::append(&mut ground, &mut scenery, &mut stone, &mut falls, stage.trees);
            (scenery, ground)
        } else {
            arena_parts_with_cover(stage.environment, stage.doubles, stage.cover, stage.trees)
        };
        crate::foliage::calendar::color_stage(&mut arena, stage.trees.season);
        let lit = |mut data: SurfaceMeshData| {
            if vertex_lighting {
                data.colors = vertex_lit_colors(&data, Quat::IDENTITY);
            }
            data
        };
        let surface = |data: SurfaceMeshData| {
            let mut mesh = data.into_mesh();
            if !vertex_lighting {
                let _ = mesh.generate_tangents();
            }
            mesh
        };
        let slot = if stage.kettle {
            Some(ground_material::BRULE_SHELF)
        } else {
            ground_material::slot(stage.environment)
        };
        let floor = slot
            .filter(|_| !floor.indices.is_empty())
            .map(|slot| (slot, surface(lit(floor))));
        let gorge = stage.kettle.then(|| {
            if vertex_lighting {
                falls.colors = diffuse_vertex_colors(
                    &falls, Quat::IDENTITY, [0.85, 0.91, 0.94], 0.08, 0.18,
                );
            }
            [surface(lit(stone)), surface(falls)]
        });
        let plate = match stage.cover {
            GroundCover::Soudan(station) => {
                let (plate, display) = venues::soudan::plate(station);
                Some((plate, lit(display).into_mesh()))
            }
            _ => None,
        };
        Self { arena: lit(arena).into_mesh(), floor, gorge, plate }
    }
}

// Keep one confirmed job keyed by every input to the geometry builder.
#[cfg(not(target_arch = "wasm32"))]
type Key = (BattleArena, bool);

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub(super) struct Preparation {
    job: Option<(Key, Task<Box<Geometry>>)>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Preparation {
    /// Returns a finished build once. A changed request retires its old job
    /// before polling, so a result can never reach a different environment.
    pub(super) fn advance(&mut self, request: Option<Key>) -> Option<Box<Geometry>> {
        if self.job.as_ref().is_some_and(|(key, _)| Some(*key) != request) {
            self.job = None;
        }
        let key = request?;
        if let Some((_, task)) = &mut self.job {
            let ready = future::block_on(future::poll_once(task))?;
            self.job = None;
            return Some(ready);
        }
        let pool = crate::BattleWorkers::get()?;
        self.job = Some((key, pool.spawn("stage", move || {
            Box::new(Geometry::build(key.0, key.1))
        })));
        None
    }

    pub(super) fn pending(&self) -> bool {
        self.job.is_some()
    }
}
