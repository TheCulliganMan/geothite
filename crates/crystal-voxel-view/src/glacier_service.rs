//! A reversible three-car streamliner on the actual Glacier Line alignment.
//! This is scenery, independent of the player's travel, collision and clock.

mod car;
mod schedule;
#[cfg(test)]
mod tests;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::{
    App, Assets, Commands, Component, Entity, Handle, Resource, IntoScheduleConfigs, Local, Mat3, Mesh, Mesh3d,
    MeshMaterial3d, Quat, Query, Res, ResMut, StandardMaterial, Time, Transform, Update,
    Vec2, Vec3, Visibility,
};
use crystal_render_api::{VisualWorldFrame, WorldRenderSet, glacier_line};

use self::schedule::Service;
use crate::{ReducedMotion, TerrainRevisionCache, VOXEL_RENDER_LAYER, VoxelViewStatus, mesh};

const PITCH: f32 = 5.25;
const TRUCK: f32 = 1.52;

// Rail samples are in 32px metatiles, geometry in 8px source cells.
fn rail(terrain: &mesh::RailHeights, distance: f32) -> Vec3 {
    let [east, south, height] = glacier_line::sample(distance);
    let ground = terrain.deck(distance, Vec2::new(east, south) * 4.);
    Vec3::new(4. * east, ground + 4. * height + 0.14, 4. * south)
}

fn between(a: Vec3, b: Vec3) -> Transform {
    let forward = (b - a).normalize();
    let across = forward.cross(Vec3::Y).normalize();
    let up = across.cross(forward);
    Transform {
        translation: (a + b) * 0.5,
        rotation: Quat::from_mat3(&Mat3::from_cols(forward, up, across)),
        ..Default::default()
    }
}

fn car_pose(terrain: &mesh::RailHeights, distance: f32, reverse: bool) -> [Transform; 3] {
    let trucks = [-TRUCK, TRUCK].map(|offset| {
        let pivot = distance + offset * 0.25;
        // Align each truck with its own pair of axles. The rigid coach
        // bridges the two pivots rather than twisting around a bend.
        between(rail(terrain, pivot - 0.09), rail(terrain, pivot + 0.09))
    });
    let mut body = between(trucks[0].translation, trucks[1].translation);
    // The overhanging corners swing outside the wheel path on the river bend.
    body.scale.z = 0.96;
    if reverse {
        body.rotate_local_y(std::f32::consts::PI);
    }
    [body, trucks[0], trucks[1]]
}

// A grade change brings the tops of the two vestibules closer together.
// Project their bounds on the line between pivots to find the extra reach
// needed to prevent the roofs or gangways from passing through each other.
fn projection(body: Transform, direction: Vec3) -> f32 {
    let axis = body.rotation.inverse() * direction;
    let (x, y, z) = (axis.x.abs(), axis.y.max(0.), axis.z.abs());
    (2.46 * x + 2.36 * y + 0.52 * z).max(2.31 * x + 2.8 * y + 1.13 * z)
}

fn motor_car(
    terrain: &mesh::RailHeights,
    distance: f32,
    coach: Transform,
    side: f32,
) -> (f32, [Transform; 3], Transform) {
    let mut pitch = PITCH;
    let at = |p| car_pose(terrain, distance + side * p * 0.25, side < 0.);
    let mut cab = at(pitch);
    for _ in 0..3 {
        let delta = cab[0].translation - coach.translation;
        let axis = delta.normalize();
        let slack = delta.length() - projection(coach, axis) - projection(cab[0], -axis);
        if slack >= 0.05 {
            break;
        }
        pitch += 0.05 - slack;
        cab = at(pitch);
    }
    let a = coach.transform_point(Vec3::new(2.15 * side, 0.67, 0.));
    let b = cab[0].transform_point(Vec3::new(-2.15, 0.67, 0.));
    let mut link = between(a, b);
    link.scale.x = a.distance(b);
    (pitch, cab, link)
}

struct Train {
    cars: [[Transform; 3]; 3],
    links: [Transform; 2],
}

#[derive(Component)]
enum Part {
    Car(usize, usize),
    Link(usize),
}

pub(super) fn register(app: &mut App) {
    app.add_systems(Update, crate::scene_setup::on_demand(setup)).add_systems(
        Update,
        sync.after(crate::sync_voxel_view)
            .run_if(bevy::prelude::resource_exists::<SeasonalShells>)
            .in_set(WorldRenderSet::RenderSync),
    );
}

#[derive(Resource)]
struct SeasonalShells { clear:[Handle<Mesh>;2], snow:[Handle<Mesh>;2] }

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cab = meshes.add(car::shell(true).into_compact_mesh());
    let coach = meshes.add(car::shell(false).into_compact_mesh());
    commands.insert_resource(SeasonalShells {
        clear:[cab.clone(),coach.clone()],
        snow:[meshes.add(car::winter_shell(true).into_compact_mesh()),meshes.add(car::winter_shell(false).into_compact_mesh())],
    });
    let bogie = meshes.add(car::bogie().into_compact_mesh());
    let link = meshes.add(car::coupling().into_compact_mesh());
    let paint = materials.add(StandardMaterial {
        perceptual_roughness: 0.58,
        metallic: 0.12,
        ..Default::default()
    });
    let mut spawn = |part: Part, mesh| {
        commands.spawn((
            part,
            Mesh3d(mesh),
            MeshMaterial3d(paint.clone()),
            Transform::default(),
            Visibility::Hidden,
            RenderLayers::layer(VOXEL_RENDER_LAYER),
        ));
    };
    for (car, shell) in [cab.clone(), coach, cab].into_iter().enumerate() {
        for (piece, mesh) in [shell, bogie.clone(), bogie.clone()]
            .into_iter()
            .enumerate()
        {
            spawn(Part::Car(car, piece), mesh);
        }
    }
    spawn(Part::Link(0), link.clone());
    spawn(Part::Link(1), link);
}

#[derive(Default)]
struct Railway {
    root: Option<Entity>,
    terrain: mesh::RailHeights,
    stretches: Vec<[f32; 2]>,
    center: Vec2,
    train: Option<Service>,
}

impl Railway {
    // Do this only when a new terrain mesh is published. Split at absent
    // platform drawings so no car can run over a gap in an older pack.
    fn collect(&mut self, frame: &VisualWorldFrame, eye: Vec2) {
        self.stretches.clear();
        let Some(start) = mesh::rail_origin(frame) else {
            self.train = None;
            self.terrain = mesh::RailHeights::default();
            return;
        };
        self.center = start.as_vec2() + frame.grid_size.as_vec2() * 0.5;
        let observer = self.center + eye / frame.tile_size;
        let mut nearest = f32::INFINITY;
        let mut near = 0.;
        let mut open = false;
        let lengths = glacier_line::distances();
        for (i, &[a, b]) in glacier_line::path().array_windows().enumerate() {
            let mid = std::array::from_fn(|k| (a[k] + b[k]) * 0.5);
            let p = Vec2::new(mid[0], mid[1]) * 4.;
            let local = p.floor().as_ivec2() - start;
            if !mesh::has_track(frame, local, mid) {
                open = false;
                continue;
            }
            if let Some(range) = self.stretches.last_mut().filter(|_| open) {
                range[1] = lengths[i + 1];
            } else {
                self.stretches.push([lengths[i], lengths[i + 1]]);
            }
            open = true;
            let d = p.distance_squared(observer);
            if d < nearest {
                nearest = d;
                near = lengths[i];
            }
        }
        if self.stretches.is_empty() {
            self.train = None;
            self.terrain = mesh::RailHeights::default();
        } else {
            self.terrain = mesh::RailHeights::new(frame, start);
            self.train.get_or_insert_with(|| Service::arriving(near));
        }
    }

    fn pose(&mut self, delta: f32, origin: Vec3, unit: f32) -> Option<Train> {
        let distance = self.train.as_mut()?.advance(delta);
        let &[a, b] = self
            .stretches
            .iter()
            .find(|&&[a, b]| a <= distance && distance <= b)?;
        let coach = car_pose(&self.terrain, distance, false);
        let (back, west, first) = motor_car(&self.terrain, distance, coach[0], -1.);
        let (front, east, last) = motor_car(&self.terrain, distance, coach[0], 1.);
        if distance - (back + 2.46) * 0.25 < a || distance + (front + 2.46) * 0.25 > b {
            return None;
        }
        let offset = origin - Vec3::new(self.center.x, 0., self.center.y) * unit;
        let world = |mut part: Transform| {
            part.translation = offset + unit * part.translation;
            part.scale *= unit;
            part
        };
        Some(Train {
            cars: [west, coach, east].map(|car| car.map(world)),
            links: [first, last].map(world),
        })
    }
}

fn sync(
    frame: Res<VisualWorldFrame>,
    status: Res<VoxelViewStatus>,
    cache: Res<TerrainRevisionCache>,
    time: Res<Time>,
    reduced: Option<Res<ReducedMotion>>,
    mut railway: Local<Railway>,
    shells: Res<SeasonalShells>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility, &mut Mesh3d)>,
) {
    if status.scene_held {
        return;
    }
    let poses = cache.built_frame.as_ref().and_then(|source| {
        if !frame.active || !status.active || source.connected_source_shift(&frame).is_none() {
            return None;
        }
        let shift = crate::retained_terrain_transform(&frame, &cache)?.translation;
        // Retained scrolling and animated textures change the live cache
        // key. Only publication of a new mesh replaces the instance root.
        let root = cache.instances_root?;
        if railway.root != Some(root) {
            let eye = Vec2::new(
                frame.view_center.x - shift.x,
                -frame.view_center.y - shift.z,
            );
            railway.collect(source, eye);
            railway.root = Some(root);
        }
        let delta = if reduced.is_some_and(|r| r.0) {
            0.
        } else {
            time.delta_secs().min(0.1)
        };
        railway.pose(delta, shift, source.tile_size.y)
    });
    let winter=crate::minnesota::frame_snow_cover(&frame,&frame.map_id,[frame.grid_origin.x as f32,frame.grid_origin.y as f32])>=0.5;
    for (part, mut pose, mut visibility, mut model) in &mut parts {
        if let Some(train) = &poses {
            if let Part::Car(car,0)=*part {
                let handle=if winter{&shells.snow[usize::from(car==1)]}else{&shells.clear[usize::from(car==1)]};
                if model.0!=*handle {model.0=handle.clone();}
            }
            let next = match *part {
                Part::Car(car, piece) => train.cars[car][piece],
                Part::Link(i) => train.links[i],
            };
            if *pose != next {
                *pose = next;
            }
            if *visibility != Visibility::Visible {
                *visibility = Visibility::Visible;
            }
        } else if *visibility != Visibility::Hidden {
            *visibility = Visibility::Hidden;
        }
    }
}
