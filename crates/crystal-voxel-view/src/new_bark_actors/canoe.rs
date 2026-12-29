//! A canoe shares its rider's interpolated position, turn and visibility.
//! Only the paddle and wake move relative to that frame.
mod geometry;

use std::f32::consts::TAU;

use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::{
    Assets, Commands, DetectChangesMut, Entity, Handle, Mesh, Mesh3d, MeshMaterial3d, Query,
    Quat, StandardMaterial, Transform, Vec3, With,
};

use super::{ModeledActor, Motion};
use crate::VOXEL_RENDER_LAYER;
use crate::bicycle::PaddleStroke;

pub(super) struct BoatMeshes {
    hull: Handle<Mesh>,
    paddle: Handle<Mesh>,
    wake: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
    foam: Handle<StandardMaterial>,
}

pub(super) fn resting_stroke() -> PaddleStroke {
    PaddleStroke::sample(0., 0.)
}

impl BoatMeshes {
    pub(super) fn new(
        meshes: &mut Assets<Mesh>,
        paint: &Handle<StandardMaterial>,
        foam: &Handle<StandardMaterial>,
    ) -> Self {
        Self {
            hull: meshes.add(geometry::hull().into_mesh()),
            paddle: meshes.add(geometry::paddle().into_mesh()),
            wake: meshes.add(geometry::wake().into_mesh()),
            paint: paint.clone(),
            foam: foam.clone(),
        }
    }

    pub(super) fn spawn(
        &self,
        commands: &mut Commands,
        rider: Entity,
        model_scale: Vec3,
        casting: bool,
    ) -> Boat {
        let layer = RenderLayers::layer(VOXEL_RENDER_LAYER);
        // Remove the trainer rig's proportions. Everything below this point
        // uses the same unscaled water plane as the hand targets.
        let inverse = model_scale.recip();
        let hull = commands
            .spawn((
                Mesh3d(self.hull.clone()),
                MeshMaterial3d(self.paint.clone()),
                Transform::from_xyz(0., -PaddleStroke::BENCH_HEIGHT * inverse.y, 0.)
                    .with_scale(inverse),
                ModeledActor,
                layer.clone(),
            ))
            .id();
        let paddle = commands
            .spawn((
                Mesh3d(self.paddle.clone()),
                MeshMaterial3d(self.paint.clone()),
                paddle_pose(resting_stroke(), casting),
                ModeledActor,
                layer.clone(),
            ))
            .id();
        let wake = commands
            .spawn((
                Mesh3d(self.wake.clone()),
                MeshMaterial3d(self.foam.clone()),
                wake_transform(0., 0.),
                NotShadowCaster,
                NotShadowReceiver,
                ModeledActor,
                layer,
            ))
            .id();
        commands.entity(hull).add_children(&[paddle, wake]);
        commands.entity(rider).add_child(hull);
        Boat {
            hull,
            paddle,
            wake,
            phase: 0.,
        }
    }
}

pub(super) struct Boat {
    hull: Entity,
    paddle: Entity,
    wake: Entity,
    phase: f32,
}

impl Boat {
    pub(super) fn land(self, commands: &mut Commands) {
        commands.entity(self.hull).despawn();
    }

    pub(super) fn advance(
        &mut self,
        motion: &Motion,
        casting: bool,
        dt: f32,
        reduced: bool,
        transforms: &mut Query<&mut Transform, With<ModeledActor>>,
    ) -> PaddleStroke {
        let Ok(mut paddle) = transforms.get_mut(self.paddle) else {
            // The launch frame still has deferred children. Keep the hands
            // on the grip that will appear when those commands are applied.
            return resting_stroke();
        };
        let weight = if reduced { 0. } else { motion.walk_weight };
        // Smooth measured travel into strokes. The walking phase wraps on
        // every stride, and dividing it would snap the blade back mid-pull.
        let cadence = (0.63 + motion.speed * 0.14).min(1.85);
        self.phase = (self.phase + TAU * cadence * weight * dt.clamp(0., 0.1)).rem_euclid(TAU);
        let stroke = PaddleStroke::sample(self.phase, weight);
        paddle.set_if_neq(paddle_pose(stroke, casting));
        if let Ok(mut wake) = transforms.get_mut(self.wake) {
            wake.set_if_neq(wake_transform(weight, motion.speed));
        }
        stroke
    }
}

fn paddle_pose(stroke: PaddleStroke, casting: bool) -> Transform {
    if casting {
        // Lay the blade flat aft of the bench, away from the reel.
        Transform::from_xyz(-0.206, 0.318, 0.34)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
    } else {
        stroke.paddle_transform()
    }
}

fn wake_transform(weight: f32, speed: f32) -> Transform {
    if weight == 0. {
        // Park the foam below the water without a singular scale matrix.
        return Transform::from_xyz(0., -0.12, 0.);
    }
    let spread = weight * (0.93 + 0.025 * speed.min(7.));
    Transform::from_xyz(0., 0.017, 0.).with_scale(Vec3::new(spread, 1., weight))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::{Time, Transform, Vec2};
    use crystal_render_api::{VisualActorId, VisualWorldFrame};

    use super::super::{ModeledActors, character_meshes::CharacterKind, tests};
    use crate::ReducedMotion;

    #[test]
    #[ignore = "requires supplied character rigs"]
    fn canoe_riders_launch_turn_and_land_without_leaving_a_boat() {
        for (source, walking, kind) in [
            ("mn_canoe_chris", "chris", CharacterKind::Trainer),
            ("mn_canoe_kris", "kris", CharacterKind::TrainerFemale),
        ] {
            let mut app = tests::actor_test_app();
            {
                let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
                frame.map_id = "MnR03C00R00".into();
                frame.actors[0].source_id = source.into();
            }
            app.update();
            let rider = &app.world().resource::<ModeledActors>().instances[&VisualActorId::Player];
            assert_eq!(rider.kind, kind);
            assert!(rider.person.canoe.is_some());
            let boat = rider.canoe.as_ref().expect("start afloat");
            let (hull, paddle, wake) = (boat.hull, boat.paddle, boat.wake);
            let rest = *app.world().get::<Transform>(paddle).expect("paddle");
            let root = rider.entity;
            let facing = app.world().get::<Transform>(root).expect("rider").rotation;
            for _ in 0..20 {
                app.world_mut()
                    .resource_mut::<Time>()
                    .advance_by(Duration::from_secs_f32(1. / 60.));
                let actor = &mut app
                    .world_mut()
                    .resource_mut::<VisualWorldFrame>()
                    .into_inner()
                    .actors[0];
                actor.facing = Some(Vec2::Y);
                actor.center.y += 0.6;
                app.update();
            }
            assert_ne!(
                app.world()
                    .get::<Transform>(root)
                    .expect("turned rider")
                    .rotation,
                facing
            );
            assert_ne!(app.world().get::<Transform>(paddle), Some(&rest));
            assert!(
                app.world()
                    .get::<Transform>(wake)
                    .expect("wake")
                    .translation
                    .y
                    > 0.
            );
            app.insert_resource(ReducedMotion(true));
            app.update();
            assert_eq!(app.world().get::<Transform>(paddle), Some(&rest));
            app.world_mut().resource_mut::<VisualWorldFrame>().actors[0].source_id = walking.into();
            app.update();
            let rider = &app.world().resource::<ModeledActors>().instances[&VisualActorId::Player];
            assert!(!rider.person.surfing && rider.person.canoe.is_none());
            for part in [hull, paddle, wake] {
                assert!(app.world().get_entity(part).is_err());
            }
        }
    }
}
