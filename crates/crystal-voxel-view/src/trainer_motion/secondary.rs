//! Small, motion-driven rotations about the hair tie and pack yoke.
//! The actor owns this history. A shared outfit never carries a previous
//! wearer's momentum.

use std::f32::consts::TAU;

use bevy::math::Vec2;

use super::{Motion, angle};

#[derive(Default)]
struct Oscillator {
    angle: Vec2,
    rate: Vec2,
}

impl Oscillator {
    // Integrate the damped response to the measured change of speed over
    // this publication. A closed-form step avoids a fixed frame rate or a
    // per-frame simulation loop. X is pitch, Y is lateral swing.
    fn step(&mut self, impulse: Vec2, hz: f32, decay: f32, dt: f32) {
        if impulse == Vec2::ZERO && self.angle == Vec2::ZERO && self.rate == Vec2::ZERO {
            return;
        }
        let omega = hz * TAU;
        let stiffness = omega * omega + decay * decay;
        let target = impulse / (dt * stiffness);
        let start = self.angle - target;
        let (sin, cos) = (omega * dt).sin_cos();
        let sweep = sin / omega;
        let envelope = (-decay * dt).exp();
        self.angle = target + envelope * ((cos + decay * sweep) * start + sweep * self.rate);
        self.rate = envelope * ((cos - decay * sweep) * self.rate - stiffness * sweep * start);
        if self.angle.length_squared() + self.rate.length_squared() / stiffness < 4e-8 {
            *self = Self::default();
        }
    }
}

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
    pub(super) fn sample(&mut self, before: &Motion, now: &Motion, dt: f32) -> Swing {
        if dt > 0.18 {
            *self = Self::default();
            self.velocity.x = now.walk_weight * (0.60 + 0.40 * now.run_weight);
        } else if dt >= 0.0001 {
            // The gait envelope discounts repeated publications of a tile.
            // Raw frame-to-frame position differences would kick the bag
            // every time a sparse controller repeated the same position.
            let speed = now.walk_weight * (0.60 + 0.40 * now.run_weight);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impulses_settle_independently_and_do_not_depend_on_render_rate() {
        let sample = |hz: usize| {
            let mut swing = Oscillator::default();
            for i in 0..hz / 4 {
                let impulse = if i < hz / 8 {
                    Vec2::X * (8. / hz as f32)
                } else {
                    Vec2::ZERO
                };
                swing.step(impulse, 2.4, 6.8, 1. / hz as f32);
            }
            assert_eq!(swing.angle.y, 0.);
            let peak = swing.angle;
            for _ in 0..2 * hz {
                swing.step(Vec2::ZERO, 2.4, 6.8, 1. / hz as f32);
            }
            assert_eq!(swing.angle, Vec2::ZERO);
            peak
        };
        let reference = sample(120);
        assert!(reference.x > 0.001);
        for hz in [24, 48, 80] {
            assert!(sample(hz).abs_diff_eq(reference, 1e-5));
        }
    }
}
