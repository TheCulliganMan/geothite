//! Small pictures set into Minnesota's public walks. The streets show
//! through the joints and the open parts of each design.

mod pictures;
mod sites;
#[cfg(test)]
mod tests;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::{
    App, Assets, Commands, Component, IntoScheduleConfigs, Local, Mesh, Mesh3d, MeshMaterial3d,
    Query, Res, ResMut, StandardMaterial, Transform, Update, Vec3, Visibility,
};
use crystal_render_api::{VisualWorldFrame, WorldRenderSet};

use crate::{
    TerrainCacheKey, TerrainRevisionCache, VOXEL_RENDER_LAYER, VoxelViewSettings, VoxelViewStatus,
};

#[derive(Component)]
struct Mural {
    site: &'static sites::Site,
    local: Option<Vec3>,
}

pub(super) fn register(app: &mut App) {
    app.add_systems(Update, crate::scene_setup::on_demand(setup)).add_systems(
        Update,
        sync.after(crate::sync_voxel_view)
            .in_set(WorldRenderSet::RenderSync),
    );
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ceramic = materials.add(StandardMaterial {
        perceptual_roughness: 0.84,
        ..Default::default()
    });
    for site in sites::STREETS {
        commands.spawn((
            Mural { site, local: None },
            Mesh3d(meshes.add(pictures::mesh(site.picture).into_compact_mesh())),
            MeshMaterial3d(ceramic.clone()),
            Transform::default(),
            Visibility::Hidden,
            RenderLayers::layer(VOXEL_RENDER_LAYER),
            NotShadowCaster,
        ));
    }
}

// Only check the underlying sixteen faces when the terrain itself changes.
// Reuse their offsets across camera pans and retained map transitions.
fn sync(
    frame: Res<VisualWorldFrame>,
    settings: Res<VoxelViewSettings>,
    status: Res<VoxelViewStatus>,
    cache: Res<TerrainRevisionCache>,
    mut previous: Local<Option<(TerrainCacheKey, Vec3)>>,
    mut murals: Query<(&mut Mural, &mut Transform, &mut Visibility)>,
) {
    let built = cache.built_frame.as_ref().filter(|source| {
        frame.active
            && settings.enabled
            && status.active
            && source.connected_source_shift(&frame).is_some()
    });
    let (Some(source), Some(key)) = (built, cache.key.as_ref()) else {
        if previous.take().is_some() {
            for (_, _, mut visible) in &mut murals {
                *visible = Visibility::Hidden;
            }
        }
        return;
    };
    let offset = crate::retained_terrain_transform(&frame, &cache)
        .unwrap_or_else(|| crate::terrain_transform(&frame))
        .translation;
    let changed = previous.as_ref().is_none_or(|(old, _)| old != key);
    if !changed && previous.as_ref().is_some_and(|(_, at)| *at == offset) {
        return;
    }
    *previous = Some((key.clone(), offset));
    for (mut mural, mut transform, mut visible) in &mut murals {
        if changed {
            mural.local = mural.site.position(source, &cache.built_footing_heights);
            *visible = if mural.local.is_some() {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        if let Some(center) = mural.local {
            transform.translation = offset + center;
            transform.scale = Vec3::new(source.tile_size.x, 1., source.tile_size.y);
        }
    }
}
