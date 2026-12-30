//! Street art belongs to the published town, including its connected edges.
//! Only the wind-driven part moves. There is no simulation or map mutation.

mod models;
mod sites;
#[cfg(test)]
mod tests;

use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::{
    AlphaMode, App, Assets, Color, Commands, Component, Handle, IntoScheduleConfigs, Local, Mesh,
    Mesh3d, MeshMaterial3d, Query, Res, ResMut, Resource, StandardMaterial, Time,
    Transform, Update, Vec2, Vec3, Visibility,
};
use crystal_render_api::{VisualActorId, VisualWorldClock, VisualWorldFrame, WorldRenderSet};

use self::sites::Site;
use crate::footing;
use crate::{
    ReducedMotion, TerrainCacheKey, TerrainRevisionCache, VOXEL_RENDER_LAYER, VoxelViewSettings,
    VoxelViewStatus,
};

const SLOTS: usize = 8;

#[derive(Resource)]
struct Gallery {
    pieces: Vec<[Handle<Mesh>; 3]>,
    bulbs: Handle<StandardMaterial>,
}

#[derive(Component)]
struct Part {
    slot: usize,
    moving: bool,
    lights: bool,
}

#[derive(Default)]
struct Street {
    key: Option<TerrainCacheKey>,
    sites: Vec<Site>,
}

pub(super) fn register(app: &mut App) {
    app.add_systems(Update, crate::scene_setup::on_demand(setup)).add_systems(
        Update,
        sync.after(crate::sync_voxel_view)
            .run_if(bevy::prelude::resource_exists::<Gallery>)
            .in_set(WorldRenderSet::RenderSync),
    );
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let pieces = sites::EXHIBITS
        .iter()
        .map(|item| {
            [
                meshes.add(item.design.form.pedestal().into_mesh()),
                meshes.add(item.design.moving().into_mesh()),
                meshes.add(item.design.lights().into_mesh()),
            ]
        })
        .collect();
    let enamel = materials.add(StandardMaterial {
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 0.68,
        ..Default::default()
    });
    let bulbs = materials.add(StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..Default::default()
    });
    for slot in 0..SLOTS {
        for (moving, lights) in [(false, false), (true, false), (true, true)] {
            commands.spawn((
                Part {
                    slot,
                    moving,
                    lights,
                },
                Mesh3d::default(),
                MeshMaterial3d(if lights {
                    bulbs.clone()
                } else {
                    enamel.clone()
                }),
                Transform::default(),
                Visibility::Hidden,
                RenderLayers::layer(VOXEL_RENDER_LAYER),
                NotShadowCaster,
                NotShadowReceiver,
            ));
        }
    }
    commands.insert_resource(Gallery { pieces, bulbs });
}

impl Site {
    fn pose(self, root: Vec3, unit: f32, moving: bool, time: f32) -> Transform {
        let form = sites::EXHIBITS[self.design].design.form;
        let mut pose = Transform::from_translation(root + self.base).with_scale(Vec3::splat(unit));
        if moving {
            pose.translation += form.pivot() * unit;
            pose.rotation = form.rotation(time, self.phase);
        }
        pose
    }
}

#[allow(clippy::too_many_arguments)]
fn sync(
    frame: Res<VisualWorldFrame>,
    settings: Res<VoxelViewSettings>,
    status: Res<VoxelViewStatus>,
    cache: Res<TerrainRevisionCache>,
    time: Res<Time>,
    reduced: Option<Res<ReducedMotion>>,
    clock: Option<Res<VisualWorldClock>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    gallery: Res<Gallery>,
    mut street: Local<Street>,
    mut parts: Query<(&Part, &mut Mesh3d, &mut Transform, &mut Visibility)>,
) {
    if status.scene_held {
        return;
    }
    let built = cache.built_frame.as_ref().filter(|source| {
        frame.active
            && settings.enabled
            && status.active
            && source.connected_source_shift(&frame).is_some()
    });
    let key = built.and(cache.key.as_ref());
    if key.is_none() && street.key.is_none() {
        return;
    }
    if street.key.as_ref() != key {
        street.key = key.cloned();
        street.sites.clear();
        if let Some(source) = built {
            sites::collect(source, &cache.built_footing_heights, &mut street.sites);
        }
    } else if street.sites.is_empty() {
        return;
    }

    let offset = crate::retained_terrain_transform(&frame, &cache)
        .unwrap_or_else(|| crate::terrain_transform(&frame))
        .translation;
    let unit = frame.tile_size.min_element();
    let center = Vec2::new(frame.view_center.x, -frame.view_center.y);
    let player = frame
        .actors
        .iter()
        .find(|a| a.id == VisualActorId::Player)
        .map(|actor| footing::actor_ground_point(&frame, actor));
    let camera = settings
        .camera
        .pose(frame.viewport_size)
        .transform()
        .rotation
        .inverse();
    let mut nearby = [None; SLOTS];
    let visible = street.sites.iter().filter(|site| {
        let position = site.base + offset;
        if Vec2::new(position.x, position.z).distance_squared(center) > (unit * 24.).powi(2) {
            return false;
        }
        // An opaque prop in front of a trainer must not hide their head.
        if let Some(point) = player {
            let player = footing::visual_point_to_voxel(point, position.y + unit * 1.6);
            let delta = camera * (position + Vec3::Y * unit * 3. - player) / unit;
            if delta.z > 0. && delta.x.abs() < 1.55 && delta.y.abs() < 2.55 {
                return false;
            }
        }
        true
    });
    for (slot, site) in nearby.iter_mut().zip(visible) {
        *slot = Some(*site);
    }
    let seconds = if reduced.as_deref().is_some_and(|r| r.0) {
        0.
    } else {
        time.elapsed_secs()
    };
    // The same dusk and dawn as the town windows. One steady additive
    // material serves the whole street, without flicker or per-bulb lights.
    let glow = clock
        .as_deref()
        .and_then(|clock| clock.seconds_of_day())
        .map_or(0., crate::city_lights::gain);
    let tint = Color::linear_rgba(2.2, 2.2, 2.2, glow);
    if glow > 0.
        && materials
            .get(&gallery.bulbs)
            .is_some_and(|m| m.base_color != tint)
        && let Some(mut m) = materials.get_mut(&gallery.bulbs)
    {
        m.base_color = tint;
    }
    for (part, mut mesh, mut transform, mut visibility) in &mut parts {
        let Some(site) = nearby[part.slot].filter(|_| !part.lights || glow > 0.) else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };
        let piece = usize::from(part.moving) + usize::from(part.lights);
        let handle = &gallery.pieces[site.design][piece];
        if mesh.0 != *handle {
            mesh.0 = handle.clone();
        }
        let pose = site.pose(offset, unit, part.moving, seconds);
        if *transform != pose {
            *transform = pose;
        }
        if *visibility != Visibility::Visible {
            *visibility = Visibility::Visible;
        }
    }
}
