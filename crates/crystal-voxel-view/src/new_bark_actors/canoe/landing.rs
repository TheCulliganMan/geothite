//! Keep the seat under the rider through the push off. Start from the last
//! water position, then let the hull recoil away from the stepping leg.

use bevy::prelude::{Assets, Commands, Quat, StandardMaterial, Transform, Vec2, Vec3};

use super::{Boat, Motion, PaddleStroke};

#[derive(Clone, Copy)]
pub(in crate::new_bark_actors) struct Bank {
    origin: Vec2,
    yaw: f32,
    level: f32,
    rotation: Quat,
    paddle: Transform,
}

#[derive(Clone, Copy)]
pub(crate) struct Landing {
    hull: Transform,
    paddle: Transform,
    /// Carries the last on-water grip into the stepping trainer's frame.
    pub(crate) paddle_motion: Transform,
    alpha: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Bank {
    pub(in crate::new_bark_actors) fn new(motion: &Motion, level: f32, stroke: PaddleStroke) -> Self {
        Self {
            origin: motion.last_world_foot,
            yaw: motion.yaw,
            level,
            rotation: stroke.hull_rotation(),
            paddle: stroke.paddle_transform(),
        }
    }

    pub(in crate::new_bark_actors) fn sample(
        self,
        motion: &Motion,
        height: f32,
        scale: f32,
        progress: f32,
    ) -> Landing {
        let offset = self.origin - motion.last_world_foot;
        let offset = Vec3::new(offset.x, self.level - height, -offset.y) / scale;
        let heading = Quat::from_rotation_y(self.yaw - motion.yaw);
        // The trainer leaves over the port gunwale. Keep the bench still
        // until the first boot lifts, then turn the bow away from shore.
        let recoil = ease((progress - 0.13) / 0.65);
        let push = heading * Vec3::new(0.36, 0., -0.105) * recoil;
        // Carry the last pitch and heel through the handoff. Press the
        // near rail down with the stepping leg, then let the empty hull
        // rise as the rider's weight transfers to shore.
        let released = ease((progress - 0.29) / 0.48);
        let pressure = ease(progress / 0.30) * (1. - released);
        let tilt = self.rotation.slerp(Quat::IDENTITY, ease(progress / 0.69));
        let hull = Transform::from_translation(
            Quat::from_rotation_y(-motion.yaw) * offset + push + Vec3::Y * (0.023 * released),
        )
        .with_rotation(
            heading * Quat::from_rotation_y(0.155 * recoil)
                * Quat::from_rotation_z(0.049 * pressure) * tilt,
        );
        // Turn the blade up out of the water and lay the paddle across
        // the rails. Keep the blade away from the stepping leg.
        let t = ease(progress / 0.60);
        let stowed = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
            * Quat::from_rotation_y(1.26);
        let mut paddle = self.paddle;
        paddle.translation = paddle.translation.lerp(Vec3::new(-0.333, 0.334, 0.401), t);
        paddle.translation.y += 0.078 * 4. * t * (1. - t);
        paddle.rotation = paddle.rotation.slerp(stowed, t);
        // Include the hull sliding away under the hand. The outgoing
        // wrists already contain their individual offsets on the shaft.
        let next = hull.mul_transform(paddle);
        let rotation = next.rotation * self.paddle.rotation.inverse();
        let paddle_motion = Transform::from_translation(
            next.translation - rotation * self.paddle.translation,
        )
        .with_rotation(rotation);
        Landing {
            hull,
            paddle,
            paddle_motion,
            alpha: 1. - ease((progress - 0.46) / 0.41),
        }
    }
}

#[cfg(feature = "people-review")]
impl super::BoatMeshes {
    pub(crate) fn review_landing(
        &self,
        commands: &mut Commands,
        root: bevy::prelude::Entity,
        scale: Vec3,
        landing: Landing,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let mut boat = self.spawn(commands, root, scale, false, None);
        boat.show_landing(landing, scale, commands, materials);
    }
}

impl Boat {
    pub(in crate::new_bark_actors) fn leaving(&self) -> bool {
        self.departure.is_some()
    }

    pub(in crate::new_bark_actors) fn show_launch(
        &mut self,
        boarding: Option<f32>,
        commands: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let opacity = boarding.map_or(1., |t| ease(t / 0.31));
        self.paint.show(commands, materials, &[self.hull, self.paddle], opacity);
    }

    pub(in crate::new_bark_actors) fn leave(&mut self, mut bank: Bank) {
        bank.origin += self.offset();
        self.departure = Some(Box::new(bank));
    }

    pub(in crate::new_bark_actors) fn landing(
        &self,
        motion: &Motion,
        height: f32,
        scale: f32,
        progress: f32,
    ) -> (Landing, Vec3) {
        let mut departure = *self.departure.as_deref().expect("a landing starts at the bank");
        // Begin at the actual seat, then transfer the root to the path
        // as the boots take the weight. Subtract that shift in the
        // rider's frame so the hull stays put under the stepping leg.
        let seat = self.offset() * (1. - ease(progress / 0.83));
        departure.origin -= seat;
        let exit = departure.sample(motion, height, scale, progress);
        (exit, Vec3::new(seat.x, 0., -seat.y))
    }

    pub(crate) fn show_landing(
        &mut self,
        landing: Landing,
        model_scale: Vec3,
        commands: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let mut hull = landing.hull;
        hull.translation /= model_scale;
        hull.scale = model_scale.recip();
        commands.entity(self.hull).insert(hull);
        commands.entity(self.paddle).insert(landing.paddle);
        self.paint.show(commands, materials, &[self.hull, self.paddle], landing.alpha);
    }
}
