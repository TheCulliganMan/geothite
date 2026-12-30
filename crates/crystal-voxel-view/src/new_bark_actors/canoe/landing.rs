//! Keep the seat under the rider through the push off. Start from the last
//! water position, then let the hull recoil away from the stepping leg.

use bevy::prelude::{
    AlphaMode, Assets, Color, Commands, Handle, MeshMaterial3d, Quat, StandardMaterial, Transform,
    Vec2, Vec3, Visibility,
};

use super::{Boat, Motion, PaddleStroke};

#[derive(Clone, Copy)]
pub(in crate::new_bark_actors) struct Bank {
    origin: Vec2,
    yaw: f32,
    level: f32,
    paddle: Transform,
}

#[derive(Clone, Copy)]
pub(crate) struct Landing {
    hull: Transform,
    paddle: Transform,
    alpha: f32,
}

pub(super) struct Departure {
    bank: Bank,
    paint: Handle<StandardMaterial>,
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
        let hull = Transform::from_translation(Quat::from_rotation_y(-motion.yaw) * offset + push)
            .with_rotation(heading * Quat::from_rotation_y(0.155 * recoil));
        // Turn the blade up out of the water and lay the paddle across
        // the rails. Keep the blade away from the stepping leg.
        let t = ease(progress / 0.76);
        let stowed = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
            * Quat::from_rotation_y(1.26);
        let mut paddle = self.paddle;
        paddle.translation = paddle.translation.lerp(Vec3::new(-0.333, 0.334, 0.401), t);
        paddle.translation.y += 0.078 * 4. * t * (1. - t);
        paddle.rotation = paddle.rotation.slerp(stowed, t);
        Landing {
            hull,
            paddle,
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
        let boat = self.spawn(commands, root, scale, false, None);
        boat.show_landing(landing, scale, commands, materials);
    }
}

impl Boat {
    pub(in crate::new_bark_actors) fn leaving(&self) -> bool {
        self.departure.is_some()
    }

    fn release(
        &self,
        commands: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        // Only this departing boat fades. Active paddlers and their
        // shared paint are unaffected, even when boarding again at once.
        let paint = materials.add(StandardMaterial {
            perceptual_roughness: 0.88,
            reflectance: 0.14,
            ..Default::default()
        });
        for entity in [self.hull, self.paddle] {
            commands.entity(entity).insert(MeshMaterial3d(paint.clone()));
        }
        for entity in [self.wake, self.eddy] {
            commands.entity(entity).insert(Visibility::Hidden);
        }
        paint
    }

    pub(in crate::new_bark_actors) fn leave(
        &mut self,
        bank: Bank,
        commands: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let paint = self.release(commands, materials);
        self.departure = Some(Box::new(Departure { bank, paint }));
    }

    pub(in crate::new_bark_actors) fn landing(
        &self,
        motion: &Motion,
        height: f32,
        scale: f32,
        progress: f32,
    ) -> Landing {
        let departure = self.departure.as_ref().expect("a landing starts at the bank");
        departure.bank.sample(motion, height, scale, progress)
    }

    pub(crate) fn show_landing(
        &self,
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
        let paint = match &self.departure {
            Some(departure) => departure.paint.clone(),
            // A fixed camera cell has no live boat history.
            None => self.release(commands, materials),
        };
        if landing.alpha < 1.
            && let Some(mut material) = materials.get_mut(&paint)
        {
            material.alpha_mode = AlphaMode::Blend;
            material.base_color = Color::srgba(1., 1., 1., landing.alpha);
        }
    }
}
