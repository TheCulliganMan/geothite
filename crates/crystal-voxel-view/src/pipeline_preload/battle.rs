//! Compile the first arena view during quiet Minnesota field frames. The real
//! camera still targets its private 1×1 image and no battle entities are shown.
use std::any::TypeId;

use bevy::{
    asset::AssetId,
    material::key::{ErasedMaterialPipelineKey, ErasedMeshPipelineKey},
    pbr::{MeshPipelineKey, PreparedMaterial, ViewKeyCache},
    prelude::{Entity, Mesh, Resource, StandardMaterial, World},
    render::{
        erased_render_asset::ErasedRenderAssets, mesh::RenderMesh, render_asset::RenderAssets,
        view::RetainedViewEntity,
    },
};

use super::{Pass, Signature, Work, main_key, specialized};
use crate::{VoxelMaterial, VoxelViewStatus};

#[derive(Clone, Copy)]
pub(super) struct Inputs {
    camera: Entity,
    shadow: (AssetId<Mesh>, AssetId<StandardMaterial>),
    ball: (AssetId<Mesh>, AssetId<VoxelMaterial>),
}

#[derive(Resource, Default)]
pub(crate) struct BattleWarmup {
    inputs: Option<Inputs>,
    quiet_frames: u8,
    draws: u8,
    drawing: bool,
}

impl BattleWarmup {
    pub(crate) fn bind(
        &mut self,
        camera: Entity,
        shadow: (AssetId<Mesh>, AssetId<StandardMaterial>),
        ball: (AssetId<Mesh>, AssetId<VoxelMaterial>),
    ) {
        self.inputs = Some(Inputs { camera, shadow, ball });
    }

    pub(crate) fn advance(
        &mut self,
        field: Option<&VoxelViewStatus>,
        encounter: bool,
        available: bool,
    ) -> bool {
        self.drawing = false;
        if encounter {
            // A real encounter owns the camera from here on, even after
            // returning to the field or changing the window dimensions.
            self.inputs = None;
        }
        if self.inputs.is_none() || self.draws >= 2 {
            return false;
        }
        if !available || !field.is_some_and(|view| {
            view.active
                && view.terrain_map.as_deref().is_some_and(|map| map.starts_with("Mn"))
                && !view.progressive
                && !view.warming_field
                && !view.scene_held
                && !view.terrain_pending
                && !view.models_pending
                && !view.profiles_pending
        }) {
            self.quiet_frames = 0;
            return false;
        }
        if self.quiet_frames < 30 {
            self.quiet_frames += 1;
            return false;
        }
        self.draws += 1;
        self.drawing = true;
        drop(crate::loading_trace::span("battle.warm_view", || {
            serde_json::json!({"draw": self.draws})
        }));
        true
    }

    pub(super) fn request(&self) -> Option<Inputs> {
        self.inputs.filter(|_| self.drawing)
    }
}

impl Inputs {
    /// Consume only unused pipeline slots. These are the actual retained
    /// contact shadow and ball meshes, including their live material keys.
    pub(super) fn next(self, world: &World) -> Option<Work> {
        let camera = RetainedViewEntity::new(self.camera.into(), None, 0);
        let view = *world.resource::<ViewKeyCache>().get(&camera)?;
        let meshes = world.resource::<RenderAssets<RenderMesh>>();
        let materials = world.resource::<ErasedRenderAssets<PreparedMaterial>>();
        let work = |id, mesh_id: AssetId<Mesh>, material: &PreparedMaterial| {
            let mesh = meshes.get(mesh_id)?;
            let properties = &material.properties;
            let bits = MeshPipelineKey::from_bits_retain(mesh.key_bits.bits());
            let signature = Signature {
                key: ErasedMaterialPipelineKey {
                    type_id: id,
                    mesh_key: ErasedMeshPipelineKey::new(main_key(view, bits, properties)),
                    material_key: properties.material_key.clone(),
                },
                layout: mesh.layout.clone(),
                pass: Pass::Color,
            };
            (!specialized(world, &signature)).then(|| Work {
                signature,
                properties: properties.clone(),
            })
        };
        materials.get(self.shadow.1)
            .and_then(|material| work(TypeId::of::<StandardMaterial>(), self.shadow.0, material))
            .or_else(|| {
                work(TypeId::of::<VoxelMaterial>(), self.ball.0, materials.get(self.ball.1)?)
            })
    }
}
