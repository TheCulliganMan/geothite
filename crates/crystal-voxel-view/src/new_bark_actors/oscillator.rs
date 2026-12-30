//! Local pitch and roll for the loaded hull, pack and hair.

use std::f32::consts::TAU;

use bevy::math::Vec2;

#[derive(Default)]
pub(super) struct Oscillator {
    pub(super) angle: Vec2,
    rate: Vec2,
}

impl Oscillator {
    // Integrate the damped response to the measured change of speed over
    // this publication. A closed-form step avoids a fixed frame rate or a
    // per-frame simulation loop. X is pitch, Y is lateral swing.
    pub(super) fn step(&mut self, impulse: Vec2, hz: f32, decay: f32, dt: f32) {
        self.follow(Vec2::ZERO, impulse, hz, decay, dt);
    }

    /// Respond to a moving equilibrium and an angular impulse in radians/s.
    pub(super) fn follow(&mut self, goal: Vec2, impulse: Vec2, hz: f32, decay: f32, dt: f32) {
        if dt <= 0. || (impulse == Vec2::ZERO && self.angle == goal && self.rate == Vec2::ZERO) {
            return;
        }
        let omega = hz * TAU;
        let stiffness = omega * omega + decay * decay;
        let target = goal + impulse / (dt * stiffness);
        let start = self.angle - target;
        let (sin, cos) = (omega * dt).sin_cos();
        let sweep = sin / omega;
        let envelope = (-decay * dt).exp();
        self.angle = target + envelope * ((cos + decay * sweep) * start + sweep * self.rate);
        self.rate = envelope * ((cos - decay * sweep) * self.rate - stiffness * sweep * start);
        if self.angle.distance_squared(goal) + self.rate.length_squared() / stiffness < 4e-8 {
            self.angle = goal;
            self.rate = Vec2::ZERO;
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
