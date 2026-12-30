//! Small, motion-driven rotations about the hair tie and pack yoke.
//! The actor owns this history. A shared outfit never carries a previous
//! wearer's momentum.

use bevy::math::Vec2;

use super::{Motion, angle};
use crate::new_bark_actors::oscillator::Oscillator;

#[derive(Default)]
pub(super) struct SecondaryMotion {
    velocity: Vec2,
    pack: Oscillator,
    hair: Oscillator,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Swing {
    pub(super) pack: Vec2,
    pub(super) hair: Vec2,
}

impl SecondaryMotion {
    pub(super) fn sample(
        &mut self,
        before: &Motion,
        now: &Motion,
        flight: Option<f32>,
        dt: f32,
    ) -> Swing {
        // The normalized derivative of the published parabolic arc
        // changes sign at the apex. The suspended load trails that change
        // and continues to move after the feet meet the ground.
        let fall = flight.map_or(0., |p| 2. * p - 1.);
        let speed = now.walk_weight * (0.60 + 0.40 * now.run_weight) + 0.85 * fall;
        if dt > 0.18 {
            *self = Self::default();
            self.velocity.x = speed;
        } else if dt >= 0.0001 {
            // The gait envelope discounts repeated publications of a tile.
            // Raw frame-to-frame position differences would kick the bag
            // every time a sparse controller repeated the same position.
            let yaw = (angle(now.yaw - before.yaw) / dt).clamp(-10., 10.);
            let velocity = Vec2::new(speed, yaw);
            let change = velocity - self.velocity;
            self.velocity = velocity;
            self.pack.step(change * Vec2::new(0.97, 0.091), 3.8, 12., dt);
            self.hair.step(change * Vec2::new(2.40, 0.34), 2.40, 6.8, dt);
        }
        Swing {
            pack: self.pack.angle.clamp_length_max(0.047),
            hair: self.hair.angle.clamp_length_max(0.175),
        }
    }
}
