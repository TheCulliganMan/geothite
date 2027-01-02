//! Compile the first arena view during the initial field handoff. The real
//! camera still targets its private 1×1 image and no battle entities are shown.
use std::any::TypeId;
use std::collections::HashSet;
use std::sync::Arc;

use bevy::{
    asset::AssetId,
    material::key::{ErasedMaterialKey, ErasedMaterialPipelineKey, ErasedMeshPipelineKey},
    mesh::{MeshVertexBufferLayoutRef, MeshVertexBufferLayouts},
    pbr::{MeshPipelineKey, PreparedMaterial, ViewKeyCache},
    prelude::{AlphaMode, Entity, Handle, Mesh, Resource, StandardMaterial, World},
    render::{
        erased_render_asset::ErasedRenderAssets, mesh::RenderMesh, render_asset::RenderAssets,
        render_resource::AsBindGroup,
        view::RetainedViewEntity,
    },
};

use super::{
    FadeVariant, Pass, Queue, Signature, Work, main_key, shadow_key, specialized, variant_properties,
};
use crate::sky::SkyMaterial;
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
                && !view.scene_held
                && !view.terrain_pending
        }) {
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

// The private camera starts without a probe. The first outdoor arena adds
// the field probe, whereas fixed-palette stages keep the unlit sky.
fn arena_views(view: MeshPipelineKey) -> impl Iterator<Item = MeshPipelineKey> {
    let alternate = crate::render_quality::requested()
        .materials()
        .then_some(view ^ MeshPipelineKey::ENVIRONMENT_MAP);
    std::iter::once(view).chain(alternate)
}

impl Inputs {
    // Use the arena's actual lighting, tone mapper and vertex specializations.
    // Only layouts are interned. No dummy actors, images or meshes enter Assets.
    pub(super) fn warm_stage(
        self,
        world: &mut World,
        queue: &mut Queue,
        lights: &HashSet<MeshPipelineKey>,
    ) {
        let camera = RetainedViewEntity::new(self.camera.into(), None, 0);
        let Some(&view) = world.resource::<ViewKeyCache>().get(&camera) else { return };
        let Some([_, skin, _]) = queue.field_layouts.clone() else { return };
        let meshes = world.resource::<RenderAssets<RenderMesh>>();
        let Some(ball) = meshes.get(self.ball.0) else { return };
        let bits = MeshPipelineKey::from_bits_retain(ball.key_bits.bits());
        let materials = world.resource::<ErasedRenderAssets<PreparedMaterial>>();
        let Some(stage) = materials.get(self.ball.1) else { return };
        let stage = stage.properties.clone();
        let standard = materials.get(Handle::<StandardMaterial>::default().id())
            .map(|material| material.properties.clone());
        let mut compact = crate::mesh::SurfaceMeshData::default().into_compact_mesh();
        let mut layouts = world.resource_mut::<MeshVertexBufferLayouts>();
        let rgba = crate::mesh::SurfaceMeshData::default()
            .into_mesh()
            .get_mesh_vertex_buffer_layout(&mut layouts);
        let rgb = compact.get_mesh_vertex_buffer_layout(&mut layouts);
        let packed = compact.compress_normals().ok()
            .map(|mesh| mesh.get_mesh_vertex_buffer_layout(&mut layouts));
        let mut enqueue = |type_id, layout: MeshVertexBufferLayoutRef,
                           properties: Arc<bevy::material::MaterialProperties>, casts: bool| {
            let color = arena_views(view).map(|v| (Pass::Color, main_key(v, bits, &properties)));
            let shadows = lights.iter().filter(|_| casts).map(|&light| {
                (Pass::Shadow, shadow_key(light, bits, &properties))
            });
            for (pass, key) in color.chain(shadows) {
                let signature = Signature {
                    pass,
                    layout: layout.clone(),
                    key: ErasedMaterialPipelineKey {
                        type_id,
                        mesh_key: ErasedMeshPipelineKey::new(key),
                        material_key: properties.material_key.clone(),
                    },
                };
                if !specialized(world, &signature) && queue.signatures.insert(signature.clone()) {
                    queue.work.push_back(Work { signature, properties: properties.clone() });
                }
            }
        };
        if let Some(standard) = standard {
            enqueue(TypeId::of::<StandardMaterial>(), skin.clone(), standard.clone(), true);
            enqueue(TypeId::of::<StandardMaterial>(), rgba.clone(), standard, true);
        }
        let mut voxel = |layout, data: <VoxelMaterial as AsBindGroup>::Data| {
            let properties = variant_properties(&stage, FadeVariant {
                alpha: AlphaMode::Opaque,
                key: ErasedMaterialKey::new(data),
            });
            let casts = layout == skin;
            enqueue(TypeId::of::<VoxelMaterial>(), layout, properties, casts);
        };
        // The trainer skin is two-sided. Reusing the ball's material key
        // would warm the same shader definitions with the wrong cull mode.
        let actor = StandardMaterial {
            cull_mode: None,
            ..Default::default()
        };
        voxel(
            skin.clone(),
            crate::lit_material(actor, crate::SurfaceLight::LocalFigure).bind_group_data(),
        );
        let mut terrain = crate::solid_terrain_material().bind_group_data();
        // Supplying a base color texture does not select the water family.
        // The captured field uses both atlas and exterior on RGBA vertices,
        // alongside the compact solid and packed-normal draws.
        let mut atlas = crate::textured_terrain_material(Handle::default()).bind_group_data();
        voxel(rgba.clone(), atlas.clone());
        atlas.extension.family = crate::SurfaceFamily::Atlas;
        // Retaining the location at command time can bring in the same
        // atlas on an RGB terrain chunk after the RGBA establishing shot.
        voxel(rgb.clone(), atlas.clone());
        voxel(rgba.clone(), atlas);
        terrain.extension.family = crate::SurfaceFamily::Exterior;
        voxel(rgba, terrain.clone());
        voxel(rgb, terrain.clone());
        if let Some(packed) = packed {
            voxel(packed, terrain);
        }
    }

    /// Use the retained contact shadow, ball and outdoor sky with their
    /// actual vertex layouts and material keys.
    pub(super) fn next(
        self,
        world: &World,
        sky: Option<(AssetId<Mesh>, AssetId<SkyMaterial>)>,
    ) -> Option<Work> {
        let camera = RetainedViewEntity::new(self.camera.into(), None, 0);
        let view = *world.resource::<ViewKeyCache>().get(&camera)?;
        let meshes = world.resource::<RenderAssets<RenderMesh>>();
        let materials = world.resource::<ErasedRenderAssets<PreparedMaterial>>();
        let work = |view, id, mesh_id: AssetId<Mesh>, material: &PreparedMaterial| {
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
        arena_views(view).find_map(|key| {
            materials.get(self.shadow.1)
                .and_then(|m| work(key, TypeId::of::<StandardMaterial>(), self.shadow.0, m))
                .or_else(|| {
                    work(key, TypeId::of::<VoxelMaterial>(), self.ball.0, materials.get(self.ball.1)?)
                })
                .or_else(|| {
                    let (mesh, material) = sky?;
                    if !key.contains(MeshPipelineKey::ENVIRONMENT_MAP) {
                        return None;
                    }
                    work(key, TypeId::of::<SkyMaterial>(), mesh, materials.get(material)?)
                })
        })
    }
}
