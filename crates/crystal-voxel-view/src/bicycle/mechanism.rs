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
    /// Points on the tire tread closest to the road. The fork pivots
    /// under the bar and both wheels lean with the rider.
    pub(crate) fn tires(self, frame: &Transform) -> [Vec3; 2] {
        let steer = self.handlebar();
        let front = HEADSET + steer * (FRONT - HEADSET);
        let contact = |hub: Vec3, orientation: Quat| {
            let axle = orientation * Vec3::X;
            let down = (Vec3::NEG_Y + axle * axle.y).normalize_or(Vec3::NEG_Y);
            let tread = down * (WHEEL_HEIGHT - TIRE_RADIUS) - Vec3::Y * TIRE_RADIUS;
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
