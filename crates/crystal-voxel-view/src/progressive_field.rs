//! The first playable surface uses the live atlas and shared terrace data.
//! The full mesh has its own immutable atlas and can finish independently.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use bevy::{
    asset::{AssetId, RenderAssetUsages},
    camera::visibility::RenderLayers,
    mesh::Indices,
    prelude::{Assets, Commands, Entity, Image, Mesh, Mesh3d, MeshMaterial3d, Vec2, Vec3},
    render::render_resource::PrimitiveTopology,
};
use crystal_render_api::{VisualTerraceDatum, VisualWorldFrame};

use crate::{
    VOXEL_RENDER_LAYER, VoxelMaterial, profile, terrain_transform, textured_terrain_material,
};

// The retiring scene can still own hundreds of visible child entities. Switch
// the field camera once instead of changing every old model's visibility.
pub(super) const LAYER: usize = 23;

// A structural upload receipt can precede shader specialization by seconds.
// Observe the render queue without waiting on the device or the game thread.
#[derive(bevy::prelude::Resource, Default, Clone)]
pub(super) struct Pipelines(Arc<AtomicBool>);

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn register(app: &mut bevy::prelude::App) {
    use bevy::prelude::Res;
    use bevy::render::{Render, RenderApp, render_resource::PipelineCache};
    let pipelines = Pipelines::default();
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        let waiting = pipelines.0.clone();
        render.add_systems(Render, move |cache: Res<PipelineCache>| {
            waiting.store(
                cache.waiting_pipelines().next().is_some(),
                Ordering::Relaxed,
            );
        });
        app.insert_resource(pipelines);
    }
}

#[derive(Default)]
pub(super) struct Base {
    surface: Option<Surface>,
    heights: Vec<f32>,
    warming_since: Option<bevy::platform::time::Instant>,
    quiet_frames: u8,
}

struct Surface {
    entity: Entity,
    camera: Entity,
    texture: AssetId<Image>,
    origin: bevy::math::IVec2,
    size: bevy::math::UVec2,
    tile_size: Vec2,
    datum: Option<Arc<VisualTerraceDatum>>,
}

impl Base {
    // Keep the atlas beneath the real geometry while it first draws. A few
    // quiet frames allow extraction and specialization to reach the render
    // thread. Unrelated shader requests cannot retain the extra mesh forever.
    pub(super) fn warming(&mut self, pipelines: Option<&Pipelines>) -> bool {
        let Some(pipelines) = pipelines.filter(|_| self.surface.is_some()) else {
            return false;
        };
        let start = self
            .warming_since
            .get_or_insert_with(bevy::platform::time::Instant::now);
        if pipelines.0.load(Ordering::Relaxed) {
            self.quiet_frames = 0;
        } else {
            self.quiet_frames = self.quiet_frames.saturating_add(1);
        }
        // Cold High pipelines can take over a minute on a synchronous driver.
        // Keep rendering the underlay through that first compile, while still
        // bounding the wait for broken or unrelated background pipelines.
        self.quiet_frames < 6 && start.elapsed().as_secs() < 180
    }

    pub(super) fn clear(&mut self, commands: &mut Commands) {
        self.warming_since = None;
        self.quiet_frames = 0;
        if let Some(old) = self.surface.take() {
            commands.entity(old.entity).despawn();
            commands
                .entity(old.camera)
                .insert(RenderLayers::layer(VOXEL_RENDER_LAYER));
        }
    }

    pub(super) fn show(
        &mut self,
        frame: &VisualWorldFrame,
        underlay: bool,
        camera: Entity,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<VoxelMaterial>,
    ) -> &[f32] {
        let mut transform = terrain_transform(frame);
        let layers = if underlay {
            transform.translation.y -= frame.tile_size.y * 0.25;
            RenderLayers::from_layers(&[LAYER, VOXEL_RENDER_LAYER])
        } else {
            self.warming_since = None;
            self.quiet_frames = 0;
            RenderLayers::layer(LAYER)
        };
        // Atlas animation and actor motion do not change the height field.
        if let Some(surface) = &self.surface
            && surface.camera == camera
            && surface.origin == frame.grid_origin
            && surface.size == frame.grid_size
            && surface.tile_size == frame.tile_size
            && surface.texture == frame.map_texture.id()
            && match (&surface.datum, &frame.terrace_datum) {
                (None, None) => true,
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                _ => false,
            }
        {
            commands.entity(surface.entity).insert(transform);
            commands.entity(camera).insert(layers);
            return &self.heights;
        }
        self.clear(commands);
        let mesh = meshes.add(ground(frame, &mut self.heights));
        let material = materials.add(textured_terrain_material(frame.map_texture.clone()));
        let entity = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                transform,
                RenderLayers::layer(LAYER),
            ))
            .id();
        commands.entity(camera).insert(layers);
        self.surface = Some(Surface {
            entity,
            camera,
            texture: frame.map_texture.id(),
            origin: frame.grid_origin,
            size: frame.grid_size,
            tile_size: frame.tile_size,
            datum: frame.terrace_datum.clone(),
        });
        &self.heights
    }
}

fn ground(frame: &VisualWorldFrame, heights: &mut Vec<f32>) -> Mesh {
    let (w, h) = (frame.grid_size.x, frame.grid_size.y);
    let count = ((w + 1) * (h + 1)) as usize;
    let mut positions = Vec::with_capacity(count);
    let mut uv = Vec::with_capacity(count);
    let mut indices = Vec::with_capacity((w * h * 6) as usize);
    let rise = profile::JUMP_LEDGE_HEIGHT * frame.tile_size.y / profile::SOURCE_TILE_HEIGHT;
    let size = frame.grid_size.as_vec2();
    // Share grid vertices even across sharp ledges so the first surface
    // cannot expose cracks. The detailed pass supplies the vertical faces.
    for y in 0..=h {
        for x in 0..=w {
            let cell = bevy::math::IVec2::new(x as i32, y as i32);
            let height = frame
                .terrace_datum
                .as_deref()
                .and_then(|datum| {
                    let p = frame.grid_origin + cell - datum.origin;
                    if p.min_element() < 0 || !p.as_uvec2().cmplt(datum.size).all() {
                        return None;
                    }
                    datum
                        .levels
                        .get(p.y as usize * datum.size.x as usize + p.x as usize)
                })
                .map_or(0., |levels| levels[0] * rise);
            let point = cell.as_vec2();
            let local = (point - size * 0.5) * frame.tile_size;
            positions.push([local.x, height, local.y]);
            uv.push((point / size).to_array());
        }
    }
    heights.clear();
    heights.reserve((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let nw = y * (w + 1) + x;
            let sw = nw + w + 1;
            indices.extend_from_slice(&[nw, sw, sw + 1, nw, sw + 1, nw + 1]);
            heights.push((positions[nw as usize][1] + positions[(sw + 1) as usize][1]) * 0.5);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y.to_array(); count]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
