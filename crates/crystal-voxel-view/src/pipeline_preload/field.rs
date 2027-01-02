//! Warm the skin used by field sightings before the first creature comes into view.
use std::any::TypeId;
use std::collections::HashSet;

use bevy::{
    material::key::{ErasedMaterialPipelineKey, ErasedMeshPipelineKey},
    mesh::{MeshVertexBufferLayouts, VertexAttributeValues},
    pbr::{MeshPipelineKey, PreparedMaterial},
    prelude::{Handle, Mesh, StandardMaterial, World},
    render::{erased_render_asset::ErasedRenderAssets, render_resource::PrimitiveTopology},
};

use super::{Pass, Queue, Signature, Work, main_key, prepass_key, shadow_key, specialized};
use crate::mesh::SurfaceMeshData;

pub(super) fn warm_skin(
    world: &mut World,
    queue: &mut Queue,
    views: &HashSet<MeshPipelineKey>,
    lights: &HashSet<MeshPipelineKey>,
    prepasses: &HashSet<MeshPipelineKey>,
) {
    // The field's opaque StandardMaterial and regional finish chart use the
    // default specialization. Pigment and roughness are material data.
    let Some(material) = world
        .resource::<ErasedRenderAssets<PreparedMaterial>>()
        .get(Handle::<StandardMaterial>::default().id())
    else {
        return;
    };
    let properties = material.properties.clone();
    let layout = queue.skin_layout.get_or_insert_with(|| {
        // Match SpeciesRig::upload_skin on a SurfaceMeshData mesh. Intern only
        // the layout in Bevy's render-world cache. No vertices, asset or draw.
        let mut mesh = SurfaceMeshData::default().into_mesh();
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(Vec::new()),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, Vec::<[f32; 4]>::new());
        mesh.get_mesh_vertex_buffer_layout(&mut world.resource_mut::<MeshVertexBufferLayouts>())
    });
    let mesh = MeshPipelineKey::from_primitive_topology_and_strip_index(
        PrimitiveTopology::TriangleList,
        None,
    );
    let keys = views
        .iter()
        .map(|&view| (Pass::Color, main_key(view, mesh, &properties)))
        .chain(lights.iter().map(|&light| {
            (Pass::Shadow, shadow_key(light, mesh, &properties))
        }))
        .chain(prepasses.iter().filter_map(|&view| {
            prepass_key(view, mesh, &properties).map(|key| (Pass::CameraPrepass, key))
        }));
    for (pass, mesh_key) in keys {
        let signature = Signature {
            pass,
            layout: layout.clone(),
            key: ErasedMaterialPipelineKey {
                type_id: TypeId::of::<StandardMaterial>(),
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
}
