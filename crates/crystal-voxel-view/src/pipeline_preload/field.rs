//! Warm both the rigid and skinned field layouts before a sighting comes into view.
use std::any::TypeId;
use std::collections::HashSet;
use std::sync::Arc;

use bevy::{
    material::{
        MaterialProperties,
        key::{ErasedMaterialKey, ErasedMaterialPipelineKey, ErasedMeshPipelineKey},
    },
    mesh::{MeshVertexBufferLayoutRef, MeshVertexBufferLayouts, VertexAttributeValues},
    pbr::{MeshPipelineKey, PreparedMaterial},
    prelude::{AlphaMode, Handle, Mesh, StandardMaterial, World},
    render::{
        erased_render_asset::ErasedRenderAssets,
        render_resource::{AsBindGroup, PrimitiveTopology},
    },
};

use super::{
    FadeVariant, Pass, Queue, Signature, Work, main_key, prepass_key, shadow_key, specialized,
    variant_properties,
};
use crate::{SurfaceFamily, SurfaceLight, VoxelMaterial, mesh::SurfaceMeshData, occluder_fade};

pub(super) struct ViewKeys {
    views: HashSet<MeshPipelineKey>,
    lights: HashSet<MeshPipelineKey>,
    prepasses: HashSet<MeshPipelineKey>,
}

pub(super) fn warm_layouts(
    world: &mut World,
    queue: &mut Queue,
    views: &HashSet<MeshPipelineKey>,
    lights: &HashSet<MeshPipelineKey>,
    prepasses: &HashSet<MeshPipelineKey>,
) {
    if queue.warmed_field.as_ref().is_some_and(|keys| {
        &keys.views == views && &keys.lights == lights && &keys.prepasses == prepasses
    }) {
        return;
    }
    // The field's opaque StandardMaterial and regional finish chart use the
    // default specialization. Pigment and roughness are material data.
    let Some(material) = world
        .resource::<ErasedRenderAssets<PreparedMaterial>>()
        .get(Handle::<StandardMaterial>::default().id())
    else {
        return;
    };
    let properties = material.properties.clone();
    let [rigid, skin, compact] = queue
        .field_layouts
        .get_or_insert_with(|| {
            // Ely also needs the 48-byte rigid surface with UVs and color.
            // Intern the layout before and after SpeciesRig's joint attributes.
            let mut mesh = SurfaceMeshData::default().into_mesh();
            let mut registry = world.resource_mut::<MeshVertexBufferLayouts>();
            let rigid = mesh.get_mesh_vertex_buffer_layout(&mut registry);
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_JOINT_INDEX,
                VertexAttributeValues::Uint16x4(Vec::new()),
            );
            mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, Vec::<[f32; 4]>::new());
            let skin = mesh.get_mesh_vertex_buffer_layout(&mut registry);
            let compact = SurfaceMeshData::default()
                .into_compact_mesh()
                .get_mesh_vertex_buffer_layout(&mut registry);
            [rigid, skin, compact]
        })
        .clone();
    let mesh = MeshPipelineKey::from_primitive_topology_and_strip_index(
        PrimitiveTopology::TriangleList,
        None,
    );
    let mut warm = |type_id: TypeId,
                    layout: &MeshVertexBufferLayoutRef,
                    properties: Arc<MaterialProperties>| {
        let keys = views
            .iter()
            .map(|&view| (Pass::Color, main_key(view, mesh, &properties)))
            .chain(
                lights
                    .iter()
                    .map(|&light| (Pass::Shadow, shadow_key(light, mesh, &properties))),
            )
            .chain(prepasses.iter().filter_map(|&view| {
                prepass_key(view, mesh, &properties).map(|key| (Pass::CameraPrepass, key))
            }));
        for (pass, mesh_key) in keys {
            let signature = Signature {
                pass,
                layout: layout.clone(),
                key: ErasedMaterialPipelineKey {
                    type_id,
                    mesh_key: ErasedMeshPipelineKey::new(mesh_key),
                    material_key: properties.material_key.clone(),
                },
            };
            if !specialized(world, &signature) && queue.signatures.insert(signature.clone()) {
                queue.work.push_back(Work {
                    signature,
                    properties: properties.clone(),
                });
            }
        }
    };
    let standard = TypeId::of::<StandardMaterial>();
    warm(standard, &skin, properties.clone());
    warm(standard, &rigid, properties.clone());
    // A matching shader and vertex stride alone do not imply a cache hit.
    // Rigid attachments also use two-sided and translucent-wing finishes.
    for finish in [
        StandardMaterial {
            cull_mode: None,
            ..Default::default()
        },
        StandardMaterial {
            diffuse_transmission: 0.5,
            ..Default::default()
        },
    ] {
        warm(
            standard,
            &rigid,
            variant_properties(
                &properties,
                FadeVariant {
                    alpha: finish.alpha_mode,
                    key: ErasedMaterialKey::new(finish.bind_group_data()),
                },
            ),
        );
    }
    // A field may contain no occluder until well after its first visible
    // frame. Use the live material layout with the reveal recipes seen on
    // North Shore Trail. No entity, material asset or draw is required.
    let Some(source) = queue.field_material.and_then(|id| {
        world
            .resource::<ErasedRenderAssets<PreparedMaterial>>()
            .get(id)
    }) else {
        return;
    };
    let voxel = TypeId::of::<VoxelMaterial>();
    let surface = crate::solid_terrain_material();
    for (family, coverage, depth) in [
        (SurfaceFamily::Dry, false, false),
        (SurfaceFamily::Dry, true, false),
        (SurfaceFamily::Dry, true, true),
        (SurfaceFamily::Exterior, false, false),
        (SurfaceFamily::Atlas, false, true),
    ] {
        let material = occluder_fade::fade_material(&surface, coverage, depth);
        let mut data = material.bind_group_data();
        data.extension.family = family;
        warm(
            voxel,
            &compact,
            variant_properties(
                &source.properties,
                FadeVariant {
                    alpha: material.base.alpha_mode,
                    key: ErasedMaterialKey::new(data),
                },
            ),
        );
    }
    let mut card = surface;
    card.extension.light = SurfaceLight::Distant;
    card.base.base_color_texture = Some(Handle::default());
    card.base.alpha_mode = AlphaMode::Mask(0.44);
    card.base.cull_mode = None;
    let fade = occluder_fade::fade_material(&card, true, true);
    warm(
        voxel,
        &rigid,
        variant_properties(
            &source.properties,
            FadeVariant {
                alpha: fade.base.alpha_mode,
                key: ErasedMaterialKey::new(fade.bind_group_data()),
            },
        ),
    );
    queue.warmed_field = Some(ViewKeys {
        views: views.clone(),
        lights: lights.clone(),
        prepasses: prepasses.clone(),
    });
}
