//! A canoe shares its rider's interpolated position, turn and visibility.
//! The paddle follows the hands. Foam stays on the water as the boat rocks.
mod geometry;
mod landing;

pub(super) use landing::Bank;
#[cfg(feature = "people-review")]
pub(crate) use landing::Landing;

use std::f32::consts::TAU;

use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::{
    Assets, Commands, DetectChangesMut, Entity, Handle, Mesh, Mesh3d, MeshMaterial3d, Query,
    Quat, StandardMaterial, Transform, Vec3, With,
};

use super::mount_paint::MountPaint;
use super::{ModeledActor, Motion};
use crate::VOXEL_RENDER_LAYER;
use crate::bicycle::PaddleStroke;

pub(crate) struct BoatMeshes {
    hull: Handle<Mesh>,
    paddle: Handle<Mesh>,
    wake: Handle<Mesh>,
    eddy: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
    foam: Handle<StandardMaterial>,
}

/// The same solo canoe as the rider's, empty with a paddle laid across
/// the rails. Moorings measure in source pixels, bow towards positive X.
pub(crate) fn moored() -> crate::mesh::SurfaceMeshData {
    let mut hull = geometry::hull();
    let paddle = geometry::paddle();
    let base = hull.positions.len() as u32;
    let shaft = Quat::from_rotation_y(-0.61)
        * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let grip = Vec3::new(0.251, 0.331, -0.403);
    hull.positions.extend(paddle.positions.into_iter().map(|p| {
        (grip + shaft * Vec3::from_array(p)).to_array()
    }));
    hull.normals.extend(paddle.normals.into_iter().map(|n| {
        (shaft * Vec3::from_array(n)).to_array()
    }));
    hull.colors.extend(paddle.colors);
    hull.uvs.extend(paddle.uvs);
    hull.indices.extend(paddle.indices.into_iter().map(|i| base + i));

    // At this scale the gunwales sit inside the pier's 48px clear patch,
    // including movement at the full extent of the mooring.
    for [x, y, z] in &mut hull.positions {
        (*x, *y, *z) = (*z * 16.8, *y * 16.8, -*x * 16.8);
    }
    for [x, _, z] in &mut hull.normals {
        (*x, *z) = (*z, -*x);
    }
    hull
}

pub(super) fn resting_stroke() -> PaddleStroke {
    PaddleStroke::sample(0., 0.)
}

impl BoatMeshes {
    pub(crate) fn new(
        meshes: &mut Assets<Mesh>,
        paint: &Handle<StandardMaterial>,
        foam: &Handle<StandardMaterial>,
    ) -> Self {
        Self {
            hull: meshes.add(geometry::hull().into_mesh()),
            paddle: meshes.add(geometry::paddle().into_mesh()),
            wake: meshes.add(geometry::wake().into_mesh()),
            eddy: meshes.add(geometry::eddy().into_mesh()),
            paint: paint.clone(),
            foam: foam.clone(),
        }
    }

    #[cfg(feature = "people-review")]
    pub(crate) fn review(
        &self,
        commands: &mut Commands,
        root: Entity,
        rider: &mut crate::open_people_skin::Person,
        frame: WaterPose,
        boarding: Option<f32>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        rider.start_field_action(Some(frame.stroke), None, commands);
        let mut boat = self.spawn(commands, root, rider.model_scale, false, boarding);
        boat.show_launch(boarding, commands, materials);
        commands.entity(boat.paddle).insert(paddle_pose(frame.stroke, false));
        commands.entity(boat.wake).insert(frame.wake);
        commands.entity(boat.eddy).insert(frame.eddy);
    }

    pub(super) fn spawn(
        &self,
        commands: &mut Commands,
        rider: Entity,
        model_scale: Vec3,
        casting: bool,
        boarding: Option<f32>,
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
                paddle_pose(resting_stroke().pickup(boarding), casting),
                ModeledActor,
                layer.clone(),
            ))
            .id();
        let mut foam = |mesh: &Handle<Mesh>| {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(self.foam.clone()),
                submerged(),
                NotShadowCaster,
                NotShadowReceiver,
                ModeledActor,
                layer.clone(),
            ))
            .id()
        };
        let wake = foam(&self.wake);
        let eddy = foam(&self.eddy);
        commands.entity(hull).add_children(&[paddle, wake, eddy]);
        commands.entity(rider).add_child(hull);
        Boat {
            hull,
            paddle,
            wake,
            eddy,
            paint: MountPaint::new(self.paint.clone()),
            cycle: Cycle::default(),
            departure: None,
        }
    }
}

pub(super) struct Boat {
    hull: Entity,
    paddle: Entity,
    wake: Entity,
    eddy: Entity,
    paint: MountPaint,
    cycle: Cycle,
    departure: Option<Box<Bank>>,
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
        boarding: Option<f32>,
        transforms: &mut Query<&mut Transform, With<ModeledActor>>,
    ) -> PaddleStroke {
        let Ok(mut paddle) = transforms.get_mut(self.paddle) else {
            // The launch frame still has deferred children. Keep the hands
            // on the grip that will appear when those commands are applied.
            return resting_stroke().pickup(boarding);
        };
        let frame = self.cycle.advance(motion, dt, reduced || casting, boarding);
        paddle.set_if_neq(paddle_pose(frame.stroke, casting));
        if let Ok(mut eddy) = transforms.get_mut(self.eddy) {
            eddy.set_if_neq(frame.eddy);
        }
        if let Ok(mut wake) = transforms.get_mut(self.wake) {
            wake.set_if_neq(frame.wake);
        }
        frame.stroke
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

/// One instant of the seated pose and its water contact in hull space.
#[derive(Clone, Copy)]
pub(crate) struct WaterPose {
    pub(crate) stroke: PaddleStroke,
    wake: Transform,
    eddy: Transform,
}

impl WaterPose {
    #[cfg(feature = "people-review")]
    pub(crate) fn at_phase(phase: f32, effort: f32) -> Self {
        // Reconstruct the brief wake behind a lifted blade for a single
        // pose as well as for a continuous history.
        let mut cycle = Cycle::default();
        for i in (1..=12).rev() {
            let past = PaddleStroke::sample(phase - i as f32 * TAU / 60., effort);
            cycle.wash.advance(past.immersion(), 1. / 60.);
        }
        let stroke = PaddleStroke::sample(phase, effort);
        cycle.water_pose(stroke, effort, 4., 1. / 60.)
    }
}

#[derive(Default)]
pub(super) struct Cycle {
    phase: f32,
    effort: f32,
    pulling: bool,
    sweep: Option<Sweep>,
    wash: Eddy,
}

/// A pivot starts from the quiet hold. The ordinary forward stroke can
/// take over the instant the turning blade clears the water.
#[derive(Clone, Copy)]
struct Sweep {
    side: f32,
    elapsed: f32,
}

impl Sweep {
    const RELEASE: f32 = 0.294;
    const FINISH: f32 = 0.45;

    fn advance(&mut self, motion: &Motion, dt: f32) {
        // A half-turn sustains its pressure longer than a quarter-turn.
        // If travel resumes, finish this pull promptly before the catch.
        let rate = if motion.walk_weight > 0. {
            1.7
        } else if (0.1..0.25).contains(&self.elapsed) {
            1. - 0.48 * ((self.side * motion.turn_lead - 0.32) / 0.20).clamp(0., 1.)
        } else {
            1.
        };
        self.elapsed += rate * dt;
    }

    fn pose(self, stroke: PaddleStroke) -> PaddleStroke {
        let ease = |t: f32| {
            let t = t.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let catch = ease(self.elapsed / 0.102);
        let release = ease((self.elapsed - Self::RELEASE) / (Self::FINISH - Self::RELEASE));
        // Positive yaw turns toward the +X paddle, stern to bow.
        let reach = self.side * (2. * ease((self.elapsed - 0.055) / 0.259) - 1.);
        stroke.sweep(reach, catch * (1. - release))
    }
}

impl Cycle {
    pub(super) fn advance(
        &mut self,
        motion: &Motion,
        dt: f32,
        still: bool,
        boarding: Option<f32>,
    ) -> WaterPose {
        let dt = dt.clamp(0., 0.1);
        if still {
            *self = Self::default();
            return self.water_pose(resting_stroke(), 0., 0., dt);
        }
        if self.sweep.is_none() && motion.turn_lead.abs() > 0.08
            && motion.walk_weight == 0. && self.effort == 0.
        {
            self.sweep = Some(Sweep { side: motion.turn_lead.signum(), elapsed: 0. });
        }
        if let Some(sweep) = &mut self.sweep {
            sweep.advance(motion, dt);
            if sweep.elapsed >= Sweep::FINISH {
                self.sweep = None;
            }
        }
        let sweeping = self.sweep.is_some_and(|sweep| sweep.elapsed < Sweep::RELEASE);
        let goal = if sweeping { 0. } else { motion.walk_weight };
        // A launch can inherit a full-speed walk from shore. Ease out of
        // the quiet hold before committing to the first catch.
        if goal >= self.effort {
            self.effort = goal.min(self.effort + 7.2 * dt);
        } else if !self.pulling {
            // Finish an immersed pull before returning to the resting
            // hold so the blade never sweeps forward through the water.
            self.effort += (goal - self.effort) * (1. - (-14. * dt).exp());
        }
        if self.effort < 0.001 {
            self.effort = 0.;
            self.phase = 0.;
        }
        let power = paddle_power(motion.speed);
        let cadence = 0.67 + 0.084 * motion.speed.min(6.) + 0.146 * power;
        self.phase = (self.phase + TAU * cadence * self.effort * dt).rem_euclid(TAU);
        let mut stroke = PaddleStroke::forward(self.phase, self.effort, power);
        if let Some(sweep) = self.sweep {
            stroke = sweep.pose(stroke);
        }
        let stroke = stroke.steer(motion.turn_lead, self.effort).pickup(boarding);
        let push = boarding.map_or(1., |t| {
            let t = ((t - 0.35) / 0.46).clamp(0., 1.);
            t * t * (3. - 2. * t)
        });
        self.water_pose(stroke, push * motion.walk_weight, motion.speed, dt)
    }

    fn water_pose(&mut self, stroke: PaddleStroke, weight: f32, speed: f32, dt: f32) -> WaterPose {
        let contact = stroke.immersion();
        self.pulling = contact.is_some();
        let eddy = self.wash.advance(contact, dt);
        let wake = wake_transform(weight, speed, self.wash.strength);
        WaterPose {
            stroke,
            wake: stroke.water_plane(wake),
            eddy: stroke.water_plane(eddy),
        }
    }
}

#[derive(Default)]
struct Eddy {
    center: Vec3,
    strength: f32,
}

impl Eddy {
    fn advance(&mut self, contact: Option<(Vec3, f32)>, dt: f32) -> Transform {
        if let Some((center, depth)) = contact {
            self.center = center;
            self.strength = self.strength.max((depth / 0.112).min(1.).sqrt());
        } else if self.strength > 0. {
            // Leave a short curl behind the blade when it clears the water.
            self.center.z -= dt * 0.84;
            self.strength = (self.strength - dt * 5.4).max(0.);
        }
        if self.strength < 0.005 {
            return submerged();
        }
        let radius = self.strength;
        Transform::from_translation(self.center + Vec3::Y * 0.019)
            .with_scale(Vec3::new(radius, 1., radius))
    }
}

fn submerged() -> Transform {
    // Park the foam below the water without a singular scale matrix.
    Transform::from_xyz(0., -0.12, 0.)
}

// Measured travel is already filtered and divided by rider scale. An
// eight-tick paddle is just under six units/s, a power stroke nearly twelve.
fn paddle_power(speed: f32) -> f32 {
    let t = ((speed - 6.) / 5.5).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn wake_transform(weight: f32, speed: f32, pressure: f32) -> Transform {
    if weight < 0.005 {
        return submerged();
    }
    // Linear shrinkage hides most of the curved ribbons under the hull in
    // one tick. Let them taper in more slowly, especially aft of the seat.
    let decay = weight.sqrt().sqrt();
    let power = paddle_power(speed);
    let spread = decay * (0.935 + 0.013 * speed.min(7.) + 0.052 * pressure + 0.086 * power);
    let trail = decay * (0.98 + 0.035 * pressure + 0.068 * power);
    Transform::from_xyz(0., 0.017, -0.072 * power * decay)
        .with_scale(Vec3::new(spread, 1., trail))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::{Time, Transform, Vec2};
    use crystal_render_api::{VisualActorId, VisualWorldFrame};

    use super::super::{ModeledActors, character_meshes::CharacterKind, tests};
    use super::{Cycle, Motion, resting_stroke};
    use crate::ReducedMotion;

    #[test]
    fn stationary_turn_sweeps_the_blade_in_the_direction_of_the_turn() {
        for side in [-1., 1.] {
            let mut cycle = Cycle::default();
            let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
            let mut contacts = Vec::new();
            let dt = 1. / 60.;
            for _ in 0..50 {
                motion.advance(Vec2::ZERO, Some(Vec2::X * side), 1.25, dt);
                let frame = cycle.advance(&motion, dt, false, None);
                // Only the paddle makes ripples during a stationary turn.
                assert!(frame.wake.translation.y < 0.);
                if let Some((center, _)) = frame.stroke.immersion() {
                    assert!(frame.eddy.translation.y > 0.);
                    contacts.push(side * center.z);
                }
            }
            assert!(contacts.len() >= 5);
            assert!(contacts.last().expect("blade exit") - contacts[0] > 0.35);
            let end = cycle.advance(&motion, dt, false, None);
            assert_eq!(end.stroke.paddle_transform(), resting_stroke().paddle_transform());
            assert!(end.eddy.translation.y < 0.);
        }
    }

    #[test]
    #[ignore = "requires supplied character rigs"]
    fn canoe_riders_launch_turn_and_land_without_leaving_a_boat() {
        for (source, walking) in [
            ("mn_player_m_canoe", "mn_player_m"),
            ("mn_player_f_canoe", "mn_player_f"),
        ] {
            let model = crate::northstar_people::Model::find(walking).expect("North Star player");
            let kind = CharacterKind::Northstar(model);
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
            let (hull, paddle, wake, eddy) = (boat.hull, boat.paddle, boat.wake, boat.eddy);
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
            for part in [hull, paddle, wake, eddy] {
                assert!(app.world().get_entity(part).is_err());
            }
        }
    }
}
