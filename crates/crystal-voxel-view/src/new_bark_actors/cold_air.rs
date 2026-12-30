//! Condensation follows the fitted mouth until it leaves the lips. Store the
//! released wisps in map coordinates so a walk, turn or camera pan leaves
//! them in the air. Only the nearest few people need a visible plume.

use std::f32::consts::TAU;
use std::sync::Arc;

use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::{
    Commands, Entity, Local, Mesh3d, MeshMaterial3d, Quat, Query, Res, Time, Transform,
    Vec2, Vec3, Visibility, With,
};
use crystal_render_api::{
    VisualActorId, VisualBattleFrame, VisualOutdoorWeather, VisualSkyFront, VisualWorldFrame,
};

use super::{ModeledActor, ModeledActors};
use crate::environment_fx::Vapor;
use crate::footing::{actor_ground_point, tile_at_visual_point};
use crate::{
    GuideOverviewCapture, ReducedMotion, VOXEL_RENDER_LAYER, VoxelViewSettings, VoxelViewStatus,
    TerrainRevisionCache, VoxelWorldCamera, minnesota, retained_terrain_transform, visual_point_to_voxel,
};

const LIMIT: usize = 7;

struct Breath {
    person: Entity,
    age: f32,
    lips: Vec3,
    flow: Vec3,
    size: f32,
    strength: f32,
}

#[derive(Default)]
pub(crate) struct Air {
    map: Arc<str>,
    breaths: Vec<Breath>,
    planes: Vec<Entity>,
    shown: usize,
}

fn origin(frame: &VisualWorldFrame) -> Vec3 {
    let northwest = frame.center * Vec2::new(1., -1.)
        - (frame.grid_origin.as_vec2() + frame.grid_size.as_vec2() * 0.5) * frame.tile_size;
    Vec3::new(northwest.x, 0., northwest.y)
}

impl Air {
    fn hide_after(&mut self, count: usize, commands: &mut Commands) {
        for &plane in self.planes.iter().take(self.shown).skip(count) {
            commands.entity(plane).insert(Visibility::Hidden);
        }
        self.shown = count;
    }

    fn release(
        &mut self,
        frame: &VisualWorldFrame,
        people: &ModeledActors,
        bodies: &Query<&Transform, With<ModeledActor>>,
        seconds: f32,
        first_person: bool,
        weather: Option<&VisualOutdoorWeather>,
    ) {
        let ice = minnesota::ice_cave(&frame.map_id);
        let snow = weather.and_then(|w| w.intensity).unwrap_or_default().y;
        if !ice && frame.snow_ground == Some(false) && snow < 0.16
            && frame.map_id.as_ref() != "MnStillrootGrove"
        {
            return;
        }
        for actor in &frame.actors {
            if self.breaths.len() == LIMIT {
                break;
            }
            if matches!(actor.id, VisualActorId::RemotePlayer(_))
                || (actor.id == VisualActorId::Player && first_person)
            {
                continue;
            }
            let distance = ((actor.center - frame.view_center) / (frame.tile_size * 2.)).length();
            if distance > 8. {
                continue;
            }
            let Some(person) = people.instances.get(&actor.id) else { continue };
            if self.breaths.iter().any(|b| b.person == person.entity) {
                continue;
            }
            let Some(cell) = tile_at_visual_point(frame, actor_ground_point(frame, actor)) else {
                continue;
            };
            let map = frame.source_map_at(cell.x, cell.y);
            let point = frame.source_grid_origin_at(cell.x, cell.y) + cell.as_ivec2();
            let cold = if ice {
                1.
            } else {
                minnesota::frame_snow_cover(frame, map, point.as_vec2().to_array()).max(snow)
            };
            if cold < 0.16 {
                continue;
            }
            let Some((age, lips, outward)) = person.person.breath(seconds + person.idle_offset)
            else { continue };
            if age > 0.19 {
                continue;
            }
            let Ok(root) = bodies.get(person.entity) else { continue };
            let carry = (person.motion.speed * 0.132).min(0.72) * person.motion.walk_weight;
            self.breaths.push(Breath {
                person: person.entity,
                age,
                lips: root.transform_point(lips) - origin(frame),
                flow: root.rotation * (outward * 0.27 + Vec3::Z * carry),
                size: root.scale.y * person.person.rig.height,
                strength: cold * ((8. - distance) / 3.).clamp(0., 1.),
            });
        }
    }

    fn paint(
        &mut self,
        commands: &mut Commands,
        brush: &Vapor,
        offset: Vec3,
        camera: Quat,
        wind: Vec3,
        stoves: Option<Hearths<'_>>,
    ) {
        let mut count = 0;
        let mut stamp = |pose: Transform, density: f32| {
            let level = (density * 10.).round() as usize;
            if level == 0 {
                return;
            }
            let paint = MeshMaterial3d(brush.paint[level.min(10) - 1].clone());
            if let Some(&plane) = self.planes.get(count) {
                commands.entity(plane).insert((pose, paint, Visibility::Inherited));
            } else {
                self.planes.push(commands.spawn((
                    Mesh3d(brush.plane.clone()), paint, pose,
                    RenderLayers::layer(VOXEL_RENDER_LAYER),
                    NotShadowCaster, NotShadowReceiver,
                )).id());
            }
            count += 1;
        };
        for breath in &self.breaths {
            for (lag, side, weight) in [(0., 0.03, 0.79), (0.118, -0.037, 1.), (0.216, 0., 0.78)] {
                let t = (breath.age - lag) / 0.842;
                if !(0.0..1.).contains(&t) {
                    continue;
                }
                let density = (t * 9.).min(1.) * (1. - t * t) * weight * breath.strength;
                // A short outward jet loses speed, expands and rises. Wind
                // catches the outer plume first, out past the actor's face.
                let reach = t * (2. - t);
                let drift = breath.flow * reach * weight
                    + wind * (t * t)
                    + Vec3::new(side * t, 0.167 * t * t, 0.);
                let width = breath.size * (0.064 + 0.301 * reach) * weight;
                let pose = Transform {
                    translation: offset + breath.lips + drift * breath.size,
                    rotation: camera * Quat::from_rotation_z(side * 32. + t * 0.49),
                    scale: Vec3::new(width * 1.17, width, 1.),
                };
                stamp(pose, density);
            }
        }
        if let Some(stoves) = stoves {
            stoves.paint(camera, wind, offset, stamp);
        }
        self.hide_after(count, commands);
    }
}

pub(crate) fn update(
    mut commands: Commands,
    mut air: Local<Air>,
    frame: Res<VisualWorldFrame>,
    settings: Res<VoxelViewSettings>,
    status: Res<VoxelViewStatus>,
    people: Res<ModeledActors>,
    weather: Option<Res<VisualOutdoorWeather>>,
    battle: Option<Res<VisualBattleFrame>>,
    reduced: Option<Res<ReducedMotion>>,
    overview: Option<Res<GuideOverviewCapture>>,
    brush: Option<Res<Vapor>>,
    terrain: Res<TerrainRevisionCache>,
    time: Res<Time>,
    bodies: Query<&Transform, With<ModeledActor>>,
    cameras: Query<&Transform, With<VoxelWorldCamera>>,
) {
    let enabled = settings.enabled && frame.active && status.active && overview.is_none()
        && !battle.is_some_and(|b| b.active)
        && !reduced.is_some_and(|r| r.0)
        && (minnesota::outdoors(&frame.map_id) || minnesota::ice_cave(&frame.map_id));
    let Some(brush) = brush.filter(|_| enabled) else {
        air.breaths.clear();
        air.hide_after(0, &mut commands);
        return;
    };
    if status.scene_held {
        return;
    }
    if air.map != frame.map_id {
        air.breaths.clear();
        air.map = Arc::clone(&frame.map_id);
    }
    air.breaths.retain_mut(|breath| {
        breath.age += time.delta_secs();
        breath.age < 1.06
    });
    air.release(&frame, &people, &bodies, time.elapsed_secs(), settings.camera.first_person,
        weather.as_deref());
    let camera = cameras.single().map_or_else(
        |_| settings.camera.pose(frame.viewport_size).transform().rotation,
        |lens| lens.rotation,
    );
    let gust = match weather.as_deref().and_then(|w| w.front) {
        _ if minnesota::ice_cave(&frame.map_id) => 0.018,
        Some(VisualSkyFront::Wind | VisualSkyFront::Storm) => 0.314,
        Some(VisualSkyFront::Snow | VisualSkyFront::Flurries) => 0.182,
        _ => 0.074,
    };
    let stoves = if terrain.flues.is_empty() {
        None
    } else {
        retained_terrain_transform(&frame, &terrain).map(|root| Hearths {
            flues: &terrain.flues,
            offset: root.translation,
            focus: visual_point_to_voxel(frame.view_center, 0.),
            unit: frame.tile_size.y * 2.,
            seconds: time.elapsed_secs(),
        })
    };
    let wind = Vec3::new(gust, 0., gust * 0.26);
    air.paint(&mut commands, &brush, origin(&frame), camera, wind, stoves);
}

struct Hearths<'a> {
    flues: &'a [Vec3],
    offset: Vec3,
    focus: Vec3,
    unit: f32,
    seconds: f32,
}

impl Hearths<'_> {
    fn paint(
        self, camera: Quat, wind: Vec3, origin: Vec3,
        mut stamp: impl FnMut(Transform, f32),
    ) {
        // Attach to the rendered terrain window, including while an older
        // window still owns the view. Scatter the phase in map space so a
        // camera scroll never resets the flow out of a chimney.
        let mut remaining = 6;
        for &point in self.flues {
            let outlet = point + self.offset;
            let range = (outlet - self.focus) * Vec3::new(1., 0., 1.) / self.unit;
            let fade = ((13. - range.length()) * 0.32).clamp(0., 1.);
            if fade <= 0. {
                continue;
            }
            let p = (outlet - origin) / self.unit;
            let seed = (p.x * 1.943 + p.z * 0.836).rem_euclid(TAU);
            let current = self.seconds * (0.188 + seed * 0.0042);
            for i in 0..5 {
                let age = (current + seed + i as f32 * 0.2).fract();
                let swell = (seed + self.seconds * 1.613 - age * 6.61).sin();
                let height = 1.83 * age - 0.26 * age * age;
                let slip = (0.179 + age * 2.4) * age;
                let drift = wind * (slip * 3.16) + Vec3::new(
                    (0.127 + 0.052 * swell) * age, height, 0.096 * age * swell,
                );
                let width = self.unit * (0.276 + age * (1.35 + 0.19 * swell));
                let opacity = (age * 12.).min(1.) * (1. - age).sqrt() * fade * 0.786;
                stamp(Transform {
                    translation: outlet + drift * self.unit,
                    rotation: camera * Quat::from_rotation_z(0.47 * swell + age + seed),
                    scale: Vec3::new(width, width * 1.34, 1.),
                }, opacity);
            }
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}
