//! Occasional overflights of public squares and waterfronts. Each aircraft
//! follows a town-local route, independent of camera motion and map scrolling.

mod aircraft;
#[cfg(test)]
mod tests;

use bevy::camera::Projection;
use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::{
    AlphaMode, App, Assets, Color, Commands, Component, Handle, IntoScheduleConfigs, Local, Mesh,
    Mesh3d, MeshMaterial3d, Quat, Query, Res, ResMut, Resource, StandardMaterial, Time,
    Transform, Update, Vec2, Vec3, Visibility, With, Without,
};
use crystal_render_api::{VisualActorId, VisualOutdoorWeather, VisualSkyFront, VisualWorldFrame, WorldRenderSet};

use self::aircraft::Aircraft::{Airship, Balloon, Sailplane};
use self::aircraft::{Aircraft, BLUE, CORAL, GOLD, LAGOON, PLUM};
use crate::profile::{self, CellShape};
use crate::{
    ReducedMotion, TerrainRevisionCache, VOXEL_RENDER_LAYER, VoxelViewSettings, VoxelViewStatus,
    VoxelWorldCamera, footing,
};

struct Flight {
    town: &'static str,
    craft: Aircraft,
    colors: [[f32; 4]; 2],
    // Midpoint in local 16px walking squares, signed horizontal half-span.
    route: [i32; 3],
}

const fn flight(
    town: &'static str,
    craft: Aircraft,
    colors: [[f32; 4]; 2],
    route: [i32; 3],
) -> Flight {
    Flight {
        town,
        craft,
        colors,
        route,
    }
}

// Keep these crossings over wide public spaces and open water. In particular,
// leave the northern survey sites, portage and League skies undisturbed.
const FLIGHTS: &[Flight] = &[
    flight("MnWinona", Sailplane, [CORAL, GOLD], [11, 10, 8]),
    flight("MnRochester", Sailplane, [LAGOON, CORAL], [23, 13, -11]),
    flight("MnMankato", Balloon, [PLUM, GOLD], [16, 16, 9]),
    flight("MnMoorhead", Balloon, [GOLD, LAGOON], [19, 14, -9]),
    flight("MnStCloud", Sailplane, [BLUE, GOLD], [24, 15, 16]),
    flight("MnMinneapolis", Airship, [PLUM, GOLD], [22, 13, -13]),
    flight("MnStPaul", Airship, [LAGOON, GOLD], [40, 14, 11]),
    flight("MnStateFairgrounds", Balloon, [CORAL, BLUE], [18, 22, -12]),
    flight("MnBrainerd", Balloon, [BLUE, LAGOON], [18, 25, -11]),
    flight("MnDetroitLakes", Balloon, [CORAL, GOLD], [18, 19, 12]),
    flight("MnDuluth", Airship, [BLUE, CORAL], [61, 62, 14]),
    flight("MnGrandMarais", Sailplane, [GOLD, BLUE], [23, 29, -9]),
];

#[derive(Default)]
struct Schedule {
    index: Option<usize>,
    // Preserve a town's quiet interval through doorways and return visits.
    elapsed: [f32; FLIGHTS.len()],
}

#[derive(Resource)]
struct Hangar(Vec<Handle<Mesh>>);

#[derive(Component)]
enum Part {
    Aircraft,
    Shadow,
}

pub(super) fn register(app: &mut App) {
    app.add_systems(Update, crate::scene_setup::on_demand(setup)).add_systems(
        Update,
        sync.after(crate::sync_voxel_view)
            .run_if(bevy::prelude::resource_exists::<Hangar>)
            .in_set(WorldRenderSet::RenderSync),
    );
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let models = FLIGHTS
        .iter()
        .map(|f| meshes.add(f.craft.model(f.colors).into_mesh()))
        .collect();
    commands.insert_resource(Hangar(models));
    for (part, mesh) in [
        (Part::Aircraft, Handle::default()),
        (Part::Shadow, meshes.add(aircraft::shadow().into_mesh())),
    ] {
        let shadow = matches!(part, Part::Shadow);
        let material = materials.add(StandardMaterial {
            double_sided: true,
            cull_mode: None,
            unlit: shadow,
            alpha_mode: if shadow {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            perceptual_roughness: 0.71,
            ..Default::default()
        });
        commands.spawn((
            part,
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
            RenderLayers::layer(VOXEL_RENDER_LAYER),
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

struct Pass {
    craft: Transform,
    shadow: Option<Transform>,
    opacity: f32,
}

fn smooth(value: f32) -> f32 {
    let x = value.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

impl Flight {
    // The existing leisure parade is a summer activity, not a year-round
    // source prop. Working airships can cross a clear winter sky, but no
    // aircraft should pass during precipitation, reduced visibility or wind.
    // Legacy callers without an outdoor forecast retain their old clear
    // schedule; actual controller weather remains authoritative.
    fn weather_open(&self,frame:&VisualWorldFrame,weather:Option<&VisualOutdoorWeather>)->bool {
        if matches!(self.craft,Balloon|Sailplane)
            && crate::minnesota::frame_snow_cover(frame,self.town,[self.route[0]as f32*2.,self.route[1]as f32*2.])>0.45
        {return false;}
        !weather.is_some_and(|weather|
            matches!(weather.front,Some(VisualSkyFront::Rain|VisualSkyFront::Storm|VisualSkyFront::Snow
                |VisualSkyFront::Mist|VisualSkyFront::Wind|VisualSkyFront::Flurries))
            || weather.intensity.is_some_and(|amount|amount.max_element()>0.05))
    }
    // Seconds to fly one half of the route, then a quiet interval between
    // passes. Airships cruise, sailplanes bank, balloons drift on the wind.
    fn timing(&self) -> (f32, f32) {
        let (speed, quiet) = match self.craft {
            Sailplane => (1.51, 29.),
            Airship => (0.93, 36.),
            Balloon => (0.64, 42.),
        };
        let half = (self.route[2] as f32).abs() / speed;
        (half, half * 2. + quiet)
    }

    fn at(&self, frame: &VisualWorldFrame, heights: &[f32], elapsed: f32) -> Option<Pass> {
        let (half, period) = self.timing();
        let progress = (elapsed + half - 3.).rem_euclid(period) / half - 1.;
        if progress.abs() >= 1. {
            return None;
        }
        let [x, y, span] = self.route;
        let t = progress * half;
        let (altitude, lift, sway, roll) = match self.craft {
            Sailplane => (77., 1.87, 0.43, 0.37),
            Airship => (80., 1.23, 0.17, 0.054),
            Balloon => (76., 2.6, 0.32, 0.082),
        };
        let bend = progress * 3.7 + 0.38;
        let local = Vec2::new(
            x as f32 + span as f32 * progress,
            y as f32 + sway * bend.sin(),
        );
        let cells = local * 2. + Vec2::ONE;
        let size = frame.source_map_size_core_tiles?.as_vec2() * 2.;
        if cells.min_element() < 0. || cells.cmpge(size).any() {
            return None;
        }
        let grid = cells - frame.grid_origin.as_vec2();
        if grid.min_element() < 0. || grid.cmpge(frame.grid_size.as_vec2()).any() {
            return None;
        }
        let p = (grid - frame.grid_size.as_vec2() * 0.5) * frame.tile_size;
        let unit = frame.tile_size.min_element() / 8.;
        let base = crate::terrain_transform(frame).translation + Vec3::new(p.x, 0., p.y);
        let direction = (-3.7 * sway * bend.cos()).atan2(span as f32);
        let heading = Quat::from_rotation_y(direction);
        let pitch = 0.047 * (t * 0.41).cos();
        let craft = Transform {
            translation: base + Vec3::Y * (altitude + lift * (t * 0.49).sin()) * unit,
            rotation: heading
                * Quat::from_rotation_x(roll * bend.sin())
                * Quat::from_rotation_z(pitch),
            scale: Vec3::splat(unit),
        };
        let shadow = shadow_height(frame, grid, heights).map(|height| {
            let width = match self.craft {
                Airship => Vec3::new(12., 1., 6.),
                Balloon => Vec3::new(8., 1., 8.),
                Sailplane => Vec3::new(6., 1., 10.),
            };
            Transform {
                translation: base + Vec3::Y * (height + 0.19 * unit),
                rotation: heading,
                scale: width * unit,
            }
        });
        Some(Pass {
            craft,
            shadow,
            opacity: smooth((1. - progress.abs()) / 0.16),
        })
    }
}

fn shadow_height(frame: &VisualWorldFrame, grid: Vec2, heights: &[f32]) -> Option<f32> {
    let cell = grid.as_uvec2();
    let i = cell.y as usize * frame.grid_size.x as usize + cell.x as usize;
    let tile = frame.tiles.get(i)?;
    let height = *heights.get(i)?;
    (height.is_finite()
        && tile.column == cell.x
        && tile.row == cell.y
        && !tile.priority
        && profile::shape_for_source_on_map(&frame.map_id, &tile.source) == CellShape::Flat)
        .then_some(height)
}

// Project using the actual orbit, pitch and zoom. Fade before a close pass
// fills the lens, or a foreground wing crosses an actor on the ground.
fn clearance(
    camera: &Transform,
    fov: f32,
    frame: &VisualWorldFrame,
    heights: &[f32],
    craft: &Transform,
) -> f32 {
    let inverse = camera.rotation.inverse();
    let view = inverse * (craft.translation - camera.translation);
    let depth = -view.z;
    let unit = craft.scale.x;
    let aperture = depth * (fov * 0.5).tan();
    if aperture <= 23. * unit || view.y < 0. || view.y > aperture + 10. * unit {
        return 0.;
    }
    let mut alpha = smooth((aperture / unit - 23.) / 9.) * smooth(view.y / (11. * unit));
    for actor in &frame.actors {
        let foot = footing::actor_ground_point(frame, actor);
        let point = footing::tile_at_visual_point(frame, foot);
        let floor = point
            .and_then(|p| heights.get((p.y * frame.grid_size.x + p.x) as usize))
            .copied()
            .filter(|h| h.is_finite())
            .unwrap_or(0.);
        let body = footing::visual_point_to_voxel(foot, floor + 10. * unit);
        let person = inverse * (body - camera.translation);
        if person.z >= view.z {
            continue;
        }
        let ratio = depth / -person.z;
        let distance = (view - person * ratio).truncate().length() / unit;
        let radius = if actor.id == VisualActorId::Player {
            15.
        } else {
            11.
        };
        alpha = alpha.min(smooth((distance - 9. - radius * ratio) / 4.));
    }
    alpha
}

type FlightPart<'a> = (
    &'a Part,
    &'a mut Mesh3d,
    &'a MeshMaterial3d<StandardMaterial>,
    &'a mut Transform,
    &'a mut Visibility,
);

#[allow(clippy::too_many_arguments)]
fn sync(
    frame: Res<VisualWorldFrame>,
    settings: Res<VoxelViewSettings>,
    status: Res<VoxelViewStatus>,
    cache: Res<TerrainRevisionCache>,
    time: Res<Time>,
    reduced: Option<Res<ReducedMotion>>,
    weather: Option<Res<VisualOutdoorWeather>>,
    hangar: Res<Hangar>,
    mut schedule: Local<Schedule>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera: Query<(&Transform, &Projection), With<VoxelWorldCamera>>,
    mut parts: Query<FlightPart<'_>, Without<VoxelWorldCamera>>,
) {
    let enabled =
        frame.active && status.active && settings.enabled && !reduced.is_some_and(|r| r.0);
    if enabled && status.scene_held {
        return;
    }
    let index = FLIGHTS
        .iter()
        .position(|flight| flight.town == frame.map_id.as_ref());
    if schedule.index.is_none() && index.is_none() {
        return;
    }
    schedule.index = index;
    let pass = index.and_then(|i| {
        if !enabled || cache.key.is_none() || !FLIGHTS[i].weather_open(&frame,weather.as_deref()) {
            return None;
        }
        cache.built_frame.as_ref()?.connected_source_shift(&frame)?;
        let (camera, Projection::Perspective(projection)) = camera.single().ok()? else {
            return None;
        };
        schedule.elapsed[i] += time.delta_secs().min(0.1);
        let mut pass = FLIGHTS[i].at(&frame, &cache.footing_heights, schedule.elapsed[i])?;
        pass.opacity *= clearance(
            camera,
            projection.fov,
            &frame,
            &cache.footing_heights,
            &pass.craft,
        );
        (pass.opacity > 0.001).then_some((i, pass))
    });
    for (part, mut mesh, handle, mut transform, mut visibility) in &mut parts {
        let pose = pass.as_ref().and_then(|(i, pass)| {
            let pose = match part {
                Part::Aircraft => {
                    if mesh.0 != hangar.0[*i] {
                        mesh.0 = hangar.0[*i].clone();
                    }
                    pass.craft
                }
                Part::Shadow => pass.shadow?,
            };
            let tint = Color::srgba(1., 1., 1., pass.opacity);
            if materials
                .get(&handle.0)
                .is_some_and(|m| m.base_color != tint)
                && let Some(mut material) = materials.get_mut(&handle.0)
            {
                material.base_color = tint;
                material.alpha_mode = if pass.opacity < 1. || matches!(part, Part::Shadow) {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                };
            }
            Some(pose)
        });
        let expected = if let Some(next) = pose {
            *transform = next;
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *visibility != expected {
            *visibility = expected;
        }
    }
}
