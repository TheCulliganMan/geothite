//! Shared meshes, with a separate set of moving transforms for each rider.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::{
    Assets, Commands, Entity, Handle, Mesh, Mesh3d, MeshMaterial3d, Quat, StandardMaterial,
    Transform, Vec3,
};

use super::{CRANK, FRONT_AXLE, HEADSET, REAR_AXLE, Ride, TIRE_RADIUS, WHEEL_HEIGHT, chassis};
use crate::new_bark_actors::ModeledActor;
use crate::new_bark_actors::mount_paint::MountPaint;

const REAR: Vec3 = Vec3::new(0., WHEEL_HEIGHT, REAR_AXLE);
const FRONT: Vec3 = Vec3::new(0., WHEEL_HEIGHT, FRONT_AXLE);

impl Ride {
    fn attitude(self) -> Quat {
        Quat::from_rotation_x(self.pitch()) * Quat::from_rotation_z(-self.bank)
    }

    /// Terrain normal relative to the leaning frame, before costume scaling.
    pub(crate) fn up(self) -> Vec3 {
        self.attitude().inverse() * Vec3::Y
    }

    /// Align both the frame and its rider before applying the seat, pedal
    /// and bar targets. The body's width must never change the wheelbase.
    pub(crate) fn align(
        self,
        root: &mut Transform,
        size: f32,
        grade: Option<crate::mesh::ridge_steps::Grade>,
    ) {
        let heading = root.rotation;
        root.rotation *= self.attitude();
        let Some(grade) = grade else { return };
        let frame = Transform::from_rotation(root.rotation).with_scale(Vec3::splat(size));
        let [back, front] = self.tires(&frame);
        let span = (front - back).dot(heading * Vec3::Z);
        let slope = grade.rise(back.z) - grade.rise(front.z) + front.y - back.y;
        let pitch = slope.atan2(span).clamp(-0.46, 0.46);
        let incline = Quat::from_axis_angle(heading * Vec3::X, pitch);
        root.rotation = incline * root.rotation;
        // A wheel can already be on the landing while its partner is
        // climbing. Use the higher constraint when the pitch is limited.
        let [rear, nose] = [back, front].map(|tire| {
            let contact = incline * tire;
            grade.rise(contact.z) - contact.y
        });
        root.translation.y += rear.max(nose).clamp(-0.18 * size, 0.22 * size);
    }

    /// Points on the tire tread closest to the road. The fork pivots
    /// under the bar and both wheels lean with the rider.
    pub(crate) fn tires(self, frame: &Transform) -> [Vec3; 2] {
        let steer = self.handlebar();
        let front = HEADSET + steer * (FRONT - HEADSET);
        // The contact plane follows the incline, independent of banking.
        let forward = frame.rotation * Vec3::Z;
        let normal = (Vec3::Y - forward * forward.y).normalize_or(Vec3::Y);
        let contact = |hub: Vec3, orientation: Quat| {
            let axle = orientation * Vec3::X;
            let down = (-normal + axle * axle.dot(normal)).normalize_or(-normal);
            let tread = down * (WHEEL_HEIGHT - TIRE_RADIUS) - normal * TIRE_RADIUS;
            frame.transform_point(hub) + frame.scale.x * tread
        };
        [contact(REAR, frame.rotation), contact(front, frame.rotation * steer)]
    }
}

pub(crate) struct BikeMeshes {
    crank: Handle<Mesh>,
    platform: Handle<Mesh>,
    fork: Handle<Mesh>,
    wheel: Handle<Mesh>,
}

impl BikeMeshes {
    pub(crate) fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            crank: meshes.add(chassis::crank().into_mesh()),
            platform: meshes.add(chassis::pedal().into_mesh()),
            fork: meshes.add(chassis::fork().into_mesh()),
            wheel: meshes.add(chassis::wheel().into_mesh()),
        }
    }

    pub(crate) fn spawn(
        &self,
        commands: &mut Commands,
        material: Handle<StandardMaterial>,
        root: Entity,
        ride: Ride,
    ) -> Mechanism {
        let mut part = |mesh: &Handle<Mesh>| {
            commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::default(),
                    ModeledActor,
                    RenderLayers::layer(crate::VOXEL_RENDER_LAYER),
                ))
                .id()
        };
        let crank = part(&self.crank);
        let platforms = std::array::from_fn(|_| part(&self.platform));
        let rear = part(&self.wheel);
        let fork = part(&self.fork);
        let front = part(&self.wheel);
        commands
            .entity(root)
            .add_children(&[crank, platforms[0], platforms[1], rear, fork]);
        commands.entity(fork).add_child(front);
        let mut parts = Mechanism {
            root,
            paint: MountPaint::new(material),
            crank,
            platforms,
            rear,
            fork,
            front,
            previous: None,
        };
        parts.apply(commands, ride);
        parts
    }
}

pub(crate) struct Mechanism {
    root: Entity,
    paint: MountPaint,
    pub(super) crank: Entity,
    pub(super) platforms: [Entity; 2],
    rear: Entity,
    fork: Entity,
    front: Entity,
    previous: Option<Ride>,
}

impl Mechanism {
    pub(crate) fn show(
        &mut self,
        commands: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
        opacity: f32,
    ) {
        let [left, right] = self.platforms;
        let pieces = [self.root, self.crank, left, right, self.fork, self.rear, self.front];
        self.paint.show(commands, materials, &pieces, opacity);
    }

    pub(crate) fn apply(&mut self, commands: &mut Commands, ride: Ride) {
        let previous = self.previous.replace(ride);
        if previous.is_none_or(|r| r.crank != ride.crank) {
            commands.entity(self.crank).insert(
                Transform::from_translation(CRANK).with_rotation(Quat::from_rotation_x(ride.crank)),
            );
        }
        if previous.is_none_or(|r| r.crank != ride.crank || r.effort != ride.effort) {
            for (side, platform) in self.platforms.into_iter().enumerate() {
                commands.entity(platform).insert(ride.platform(side));
            }
        }
        if previous.is_none_or(|r| r.wheel != ride.wheel) {
            commands.entity(self.rear).insert(
                Transform::from_translation(REAR).with_rotation(Quat::from_rotation_x(ride.wheel)),
            );
            // Stagger the two reflectors. The front axle inherits steering
            // from the fork while its spin stays local to that axle.
            commands.entity(self.front).insert(
                Transform::from_translation(FRONT - HEADSET)
                    .with_rotation(Quat::from_rotation_x(ride.wheel + 2.3)),
            );
        }
        if previous.is_none_or(|r| r.steer != ride.steer) {
            commands.entity(self.fork).insert(
                Transform::from_translation(HEADSET).with_rotation(ride.handlebar()),
            );
        }
    }
}
