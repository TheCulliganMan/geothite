//! A canoe shares its rider's interpolated position, turn and visibility.
//! The same stroke drives the hands, paddle and waterline contact.
mod contact;
mod geometry;
mod landing;
mod shore;

pub(super) use landing::Bank;
#[cfg(feature = "people-review")]
pub(crate) use landing::Landing;

use std::f32::consts::TAU;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::{
    Assets, Commands, DetectChangesMut, Entity, Handle, Mesh, Mesh3d, MeshMaterial3d, Query,
    Quat, StandardMaterial, Transform, Vec2, Vec3, With,
};

use super::mount_paint::MountPaint;
use super::oscillator::Oscillator;
use super::{ModeledActor, Motion};
use crate::VOXEL_RENDER_LAYER;
use crate::bicycle::PaddleStroke;

pub(crate) struct BoatMeshes {
    hull: Handle<Mesh>,
    paddle: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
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
    pub(crate) fn new(meshes: &mut Assets<Mesh>, paint: &Handle<StandardMaterial>) -> Self {
        Self {
            hull: meshes.add(geometry::hull().into_mesh()),
            paddle: meshes.add(geometry::paddle().into_mesh()),
            paint: paint.clone(),
        }
    }

    #[cfg(feature = "people-review")]
    pub(crate) fn review(
        &self,
        commands: &mut Commands,
        root: Entity,
        rider: &mut crate::open_people_skin::Person,
        stroke: PaddleStroke,
        boarding: Option<f32>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        rider.start_field_action(Some(stroke), None, commands);
        let mut boat = self.spawn(commands, root, rider.model_scale, false, boarding);
        boat.show_launch(boarding, commands, materials);
        commands.entity(boat.paddle).insert(paddle_pose(stroke, false));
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
                layer,
            ))
            .id();
        commands.entity(hull).add_child(paddle);
        commands.entity(rider).add_child(hull);
        Boat {
            hull,
            paddle,
            glide: None,
            clearance: Vec2::ZERO,
            paint: MountPaint::new(self.paint.clone()),
            cycle: Cycle::default(),
            departure: None,
        }
    }
}

pub(super) struct Boat {
    hull: Entity,
    paddle: Entity,
    glide: Option<Vec2>,
    clearance: Vec2,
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
        travel: Vec2,
        scale: f32,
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
        let cut = !travel.is_finite() || travel.length_squared() > (1.5 * scale).powi(2);
        let still = reduced || casting || cut;
        if still || boarding.is_some() {
            self.glide = None;
        } else {
            self.follow(travel, scale, dt);
        }
        let stroke = self.cycle.advance(motion, dt, still, boarding);
        paddle.set_if_neq(paddle_pose(stroke, casting));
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

#[derive(Default)]
pub(super) struct Cycle {
    phase: f32,
    effort: f32,
    steering: f32,
    pulling: bool,
    sweep: Option<Sweep>,
    trim: Oscillator,
    speed: f32,
}

/// A sweep can change direction while the blade is loaded. Keep its
/// position, velocity and immersion independent of the intended heading.
#[derive(Clone, Copy)]
struct Sweep {
    side: f32,
    elapsed: f32,
    position: f32,
    velocity: f32,
    release: f32,
}

impl Sweep {
    const SPAN: f32 = 0.259;
    const LIFT: f32 = 0.156;

    fn new(side: f32) -> Self {
        Self {
            side,
            elapsed: 0.,
            position: if side > 0. { 0. } else { Self::SPAN },
            velocity: side,
            release: 0.,
        }
    }

    fn advance(&mut self, motion: &Motion, dt: f32) {
        let moving = motion.walk_weight > 0.1;
        // Keep a deliberate change of direction through the brief moment
        // when the gaze crosses the bow. Ignore small settling corrections.
        if !moving && self.side * motion.turn_lead < -0.10 {
            self.side = -self.side;
        }
        // A half-turn sustains pressure longer than a quarter-turn. Finish
        // promptly if travel resumes before the blade leaves the water.
        let rate = if moving {
            1.7
        } else if (0.1..0.25).contains(&self.elapsed) {
            1. - 0.48 * ((self.side * motion.turn_lead - 0.32) / 0.20).clamp(0., 1.)
        } else {
            1.
        };
        let previous = self.elapsed;
        self.elapsed += rate * dt;
        let drive = (self.elapsed - 0.055).max(0.) - (previous - 0.055).max(0.);
        // Exact integral of the damped change in velocity. The blade can
        // brake, hold its place and take pressure on its other face.
        let decay = (-32. * drive).exp();
        let carry = self.velocity - self.side;
        let travel = self.side * drive + carry * (1. - decay) / 32.;
        self.velocity = self.side + carry * decay;
        let remaining = if self.side > 0. {
            Self::SPAN - self.position
        } else {
            self.position
        };
        self.position = (self.position + travel).clamp(0., Self::SPAN);
        // Slice out near the end of the arc. If a new turn interrupts
        // recovery, lower the blade from its present height.
        let distance = (self.side * travel).max(0.);
        let until_lift = (remaining - 0.020).max(0.);
        if distance > until_lift {
            self.release += distance - until_lift;
        } else {
            self.release = (self.release - rate * dt).max(0.);
        }
    }

    fn pose(self, stroke: PaddleStroke) -> PaddleStroke {
        let catch = super::turn_steps::ease(self.elapsed / 0.102);
        let release = super::turn_steps::ease(self.release / Self::LIFT);
        // Positive yaw turns toward the +X paddle, stern to bow.
        let reach = 2. * super::turn_steps::ease(self.position / Self::SPAN) - 1.;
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
    ) -> PaddleStroke {
        let dt = dt.clamp(0., 0.1);
        if still {
            *self = Self::default();
            return resting_stroke();
        }
        if self.sweep.is_none() && motion.turn_lead.abs() > 0.08
            && motion.walk_weight == 0. && self.effort == 0.
        {
            self.sweep = Some(Sweep::new(motion.turn_lead.signum()));
        }
        if let Some(sweep) = &mut self.sweep {
            sweep.advance(motion, dt);
            if sweep.release >= Sweep::LIFT {
                self.sweep = None;
            }
        }
        let sweeping = self.sweep.is_some_and(|sweep| sweep.release == 0.);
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
        // The gaze can arrive at the new heading before the blade reaches
        // the hip. Carry that turn into the drive, but respond immediately
        // to a change of direction. A pivot from rest has its own sweep.
        if self.sweep.is_some() || self.effort == 0. {
            self.steering = 0.;
        } else {
            let goal = (motion.turn_lead / 0.41).clamp(-1., 1.);
            let loading = goal.abs() > self.steering.abs() || self.steering * goal < 0.;
            let response = if loading {
                22.
            } else if self.pulling {
                6.5
            } else {
                4.2
            };
            self.steering += (goal - self.steering) * (1. - (-response * dt).exp());
            if self.steering.abs() < 0.0001 {
                self.steering = 0.;
            }
        }
        let mut stroke = PaddleStroke::forward(self.phase, self.effort, power, self.steering);
        if let Some(sweep) = self.sweep {
            stroke = sweep.pose(stroke);
        }
        stroke = stroke.steer(motion.turn_lead, self.effort).pickup(boarding);
        // A loaded blade heels the hull a little after the shoulder
        // commits. A stop dips the bow, even as the last pull finishes.
        // Use filtered travel so a repeated field sample cannot rock it.
        if dt > 0. {
            let speed = motion.walk_weight * (motion.speed / 8.).min(1.);
            let impulse = Vec2::X * (0.54 * (self.speed - speed));
            self.speed = speed;
            self.trim.follow(stroke.trim, impulse, 1.46, 6.1, dt);
        }
        stroke.trim = self.trim.angle;
        self.pulling = stroke.immersion(0.).is_some();
        stroke
    }
}

// Measured travel is already filtered and divided by rider scale. An
// eight-tick paddle is just under six units/s, a power stroke nearly twelve.
fn paddle_power(speed: f32) -> f32 {
    let t = ((speed - 6.) / 5.5).clamp(0., 1.);
    t * t * (3. - 2. * t)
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
    fn coasting_tips_the_bow_before_it_settles_and_a_cut_clears_the_load() {
        let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
        let mut cycle = Cycle { speed: 1., ..Cycle::default() };
        let dt = 1. / 60.;
        let mut pitch = 0_f32;
        for _ in 0..10 {
            let stroke = cycle.advance(&motion, dt, false, None);
            pitch = pitch.max(stroke.trim.x);
            assert!(stroke.immersion(0.).is_none());
        }
        assert!(pitch > 0.01);
        for _ in 0..110 {
            cycle.advance(&motion, dt, false, None);
        }
        assert_eq!(cycle.trim.angle, Vec2::ZERO);
        motion.speed = 6.;
        motion.walk_weight = 1.;
        cycle.advance(&motion, dt, false, None);
        let cut = cycle.advance(&motion, dt, true, None);
        assert_eq!(cut.trim, Vec2::ZERO);
        assert_eq!(cycle.trim.angle, Vec2::ZERO);
    }

    #[test]
    fn stationary_turn_sweeps_the_blade_in_the_direction_of_the_turn() {
        for side in [-1., 1.] {
            let mut cycle = Cycle::default();
            let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
            let mut contacts = Vec::new();
            let dt = 1. / 60.;
            for _ in 0..50 {
                motion.advance(Vec2::ZERO, Some(Vec2::X * side), 1.25, dt);
                let stroke = cycle.advance(&motion, dt, false, None);
                if let Some((center, depth)) = stroke.immersion(0.) {
                    assert!(depth > 0. && center.x > 0.);
                    contacts.push(side * center.z);
                }
            }
            assert!(contacts.len() >= 5);
            assert!(contacts.last().expect("blade exit") - contacts[0] > 0.35);
            let end = cycle.advance(&motion, dt, false, None);
            assert_eq!(end.paddle_transform(), resting_stroke().paddle_transform());
            assert!(end.immersion(0.).is_none());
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
            let (hull, paddle) = (boat.hull, boat.paddle);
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
            let actors = app.world().resource::<ModeledActors>();
            let frame = app.world().resource::<VisualWorldFrame>();
            assert!(actors.canoe_contact(frame).is_some());
            app.insert_resource(ReducedMotion(true));
            app.update();
            assert_eq!(app.world().get::<Transform>(paddle), Some(&rest));
            app.world_mut().resource_mut::<VisualWorldFrame>().actors[0].source_id = walking.into();
            app.update();
            let rider = &app.world().resource::<ModeledActors>().instances[&VisualActorId::Player];
            assert!(!rider.person.surfing && rider.person.canoe.is_none());
            for part in [hull, paddle] {
                assert!(app.world().get_entity(part).is_err());
            }
        }
    }
}
