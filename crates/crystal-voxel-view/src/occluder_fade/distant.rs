//! Shared upper-hemisphere depth sprites for distant, opaque scenery.
//! The ordinary leaves remain the only source of collision and cutaways.
use super::{OccluderGroup, PreparedGroup, tree_lod};
use crate::{SurfaceLight, VoxelMaterial, VoxelWorldCamera};
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::image::ImageSampler;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, Task, futures_lite::future};
use std::sync::{Arc, Weak};

mod bake;

pub(super) struct Source {
    pub(super) side: usize,
    center: Vec3,
    radius: f32,
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

pub(crate) fn outdoor_scenery(groups: &mut [PreparedGroup], ranges: &[std::ops::Range<usize>]) {
    for group in groups {
        if ranges.contains(&group.source_range) {
            prepare(group, true);
        } else if group.overlay.is_none() && group.opaque_leaf.as_ref().is_some_and(|leaf| {
            // Only dense, opaque studio paint and mineral pieces. Exclude
            // lights, glazing, live paint, moving parts and wind markers.
            let mesh = &leaf.mesh;
            let half = Vec3::from(leaf.bounds.half_extents);
            mesh.indices().is_some_and(|indices| indices.len() >= 3 * 1024)
                && half.max_element() < 2.5 * half.y
                && matches!(mesh.attribute(Mesh::ATTRIBUTE_UV_0),
                    Some(VertexAttributeValues::Float32x2(uvs)) if uvs.iter().all(|uv|
                        *uv == crate::scenery_finish::ATLAS_PAINT_UV ||
                        *uv == crate::scenery_finish::ATLAS_STONE_UV))
        }) {
            prepare_at_size(group, 64);
        }
    }
}

pub(crate) fn prepare(group: &mut PreparedGroup, building: bool) {
    prepare_at_size(group, if building { 128 } else { 96 });
}

pub(super) fn prepare_at_size(group: &mut PreparedGroup, side: usize) {
    if !tree_lod::enabled() || cfg!(target_arch = "wasm32") {
        return;
    }
    let Some(leaf) = group
        .opaque_leaf
        .as_ref()
        .or_else(|| (group.leaves.len() == 1).then(|| &group.leaves[0]))
    else {
        return;
    };
    let mesh = &leaf.mesh;
    let Some(indices) = mesh.indices() else {
        return;
    };
    // A handful of simple roof polygons is cheaper than shading a sprite.
    if indices.len() < 3 * 256 {
        return;
    }
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let colors = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(colors)) => {
            colors.iter().map(|c| [c[0], c[1], c[2]]).collect()
        }
        Some(VertexAttributeValues::Float32x3(colors)) => colors.clone(),
        Some(VertexAttributeValues::Unorm8x4(colors)) => colors
            .iter()
            .map(|c| [c[0], c[1], c[2]].map(|v| f32::from(v) / 255.))
            .collect(),
        _ => return,
    };
    let center = Vec3::from(leaf.bounds.center);
    let radius = positions
        .iter()
        .map(|p| Vec3::from_array(*p).distance_squared(center))
        .fold(0., f32::max)
        .sqrt()
        * 1.04;
    if !radius.is_finite() || radius <= 0. {
        return;
    }
    group.sprite = Some(Arc::new(Source {
        side,
        center,
        radius,
        colors,
        positions: positions.clone(),
        indices: indices.iter().map(|i| i as u32).collect(),
    }));
}

#[derive(Component)]
pub(super) struct Placement(
    pub(super) Arc<Source>,
    pub(super) Option<(Handle<Mesh>, Handle<VoxelMaterial>)>,
);

enum Phase {
    Baking(Task<Image>),
    Ready(Handle<Mesh>, Handle<VoxelMaterial>),
}

#[derive(Default)]
struct Cache(Vec<(Weak<Source>, Phase)>);

pub(super) fn register(app: &mut App) {
    app.add_systems(
        PostUpdate,
        sync.after(tree_lod::sync)
            .before(bevy::asset::AssetEventSystems)
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
}

fn card(source: &Source) -> Mesh {
    // The shader rotates this square in prototype space for each instance.
    // Bounds remain the real object's bounds on the original mesh entity.
    let c = source.center;
    let r = source.radius;
    let uv = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        uv.map(|[x, y]| (c + r * Vec3::new(x, y, 0.)).to_array())
            .to_vec(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 0., 1.]; 4])
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        uv.map(|[x, y]| [x * r, y * r]).to_vec(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.; 4]; 4])
    .with_inserted_indices(Indices::U16(vec![0, 1, 2, 0, 2, 3]))
}

#[allow(clippy::too_many_arguments)]
fn sync(
    cameras: Query<(&Camera, &Projection, &GlobalTransform), With<VoxelWorldCamera>>,
    mut cache: Local<Cache>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<VoxelMaterial>>,
    groups: Query<&OccluderGroup>,
    mut leaves: Query<(
        &mut Mesh3d,
        &mut MeshMaterial3d<VoxelMaterial>,
        &mut Placement,
        &Aabb,
        &GlobalTransform,
        &ChildOf,
        &ViewVisibility,
        Option<&tree_lod::TreeDetail>,
    )>,
) {
    cache.0.retain(|(key, _)| key.strong_count() > 0);
    let Ok((camera, projection, transform)) = cameras.single() else {
        return;
    };
    if !camera.is_active || !matches!(projection, Projection::Perspective(_)) {
        return;
    }
    let clip = projection.get_clip_from_view() * transform.to_matrix().inverse();
    let mut jobs = 0;
    for (weak, phase) in &mut cache.0 {
        let Phase::Baking(task) = phase else { continue };
        let Some(image) = future::block_on(future::poll_once(task)) else {
            jobs += 1;
            continue;
        };
        let Some(source) = weak.upgrade() else {
            continue;
        };
        let mut material = crate::solid_terrain_material();
        material.extension.light = SurfaceLight::Distant;
        material.base.base_color_texture = Some(images.add(image));
        material.base.alpha_mode = AlphaMode::Mask(0.44);
        material.base.cull_mode = None;
        *phase = Phase::Ready(meshes.add(card(&source)), materials.add(material));
    }
    for (mut mesh, mut paint, mut placement, bounds, world, parent, visible, tree) in &mut leaves {
        if !visible.get() && placement.1.is_none() {
            continue;
        }
        let height = if let Some(tree) = tree {
            tree.sprite_height
        } else if !visible.get()
            || !groups
                .get(parent.parent())
                .is_ok_and(|group| !group.blending && !group.blocked && group.fade.opacity >= 1.)
        {
            f32::INFINITY
        } else {
            tree_lod::projected_height(bounds, world, clip).unwrap_or(f32::INFINITY)
        };
        // Budget the projected silhouette against the actual baked texels.
        // Don't chase individual adaptive resolution steps as the camera moves.
        let side = placement.0.side as f32;
        let enter = (side - 12.) / 800.;
        let leave = enter + 0.025;
        if height >= leave || !height.is_finite() {
            if let Some((original, material)) = placement.1.take() {
                // A reveal or first-frame visibility change can already have
                // selected the full crown or a transparent material.
                if materials
                    .get(&paint.0)
                    .is_some_and(|m| m.extension.light == SurfaceLight::Distant)
                {
                    paint.0 = material;
                }
                if cache
                    .0
                    .iter()
                    .any(|(_, phase)| matches!(phase, Phase::Ready(h, _) if *h == mesh.0))
                {
                    mesh.0 = original;
                }
            }
            continue;
        }
        if height >= enter && placement.1.is_none() {
            continue;
        }
        let key = Arc::downgrade(&placement.0);
        match cache.0.iter().find(|(weak, _)| weak.ptr_eq(&key)) {
            Some((_, Phase::Ready(card, material))) => {
                if placement.1.is_none() {
                    placement.1 = Some((mesh.0.clone(), paint.0.clone()));
                }
                if mesh.0 != *card {
                    mesh.0 = card.clone();
                }
                if paint.0 != *material {
                    paint.0 = material.clone();
                }
            }
            None if jobs < 2 && cache.0.len() < 24 => {
                let source = placement.0.clone();
                let task = AsyncComputeTaskPool::get().spawn(async move { bake::atlas(&source) });
                cache.0.push((key, Phase::Baking(task)));
                jobs += 1;
            }
            _ => {}
        }
    }
}
