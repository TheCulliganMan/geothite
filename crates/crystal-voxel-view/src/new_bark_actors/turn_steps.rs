//! Alternating support on a stationary turn. Each actor owns its
//! interrupted step, independently of its forward travel phase.

use std::f32::consts::{PI, TAU};

use bevy::math::Vec2;

use super::travel::turn_arc;
use super::{Motion, facing_yaw};

pub(super) fn angle(yaw: f32) -> f32 {
    (yaw + PI).rem_euclid(TAU) - PI
}

pub(super) fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy)]
pub(super) enum Support {
    Shoes,
    Paws,
}

#[derive(Default)]
pub(super) struct TurnSteps {
    pivot: Option<Pivot>,
    /// Rotation against the actor's yaw, then lift in model units.
    pub(super) steps: [Vec2; 2],
}

impl TurnSteps {
    /// Return the size of a new turn only on the frame it starts.
    pub(super) fn advance(
        &mut self,
        previous: &Motion,
        motion: &Motion,
        facing: Option<Vec2>,
        support: Support,
    ) -> f32 {
        let mut started = 0.;
        let braking = motion.ground.is_some_and(|ground| ground.stopping);
        let threshold = match support {
            Support::Shoes => 0.05,
            Support::Paws => 0.25,
        };
        let planted = braking || motion.walk_weight < threshold;
        if motion.turn_lead == 0. || (motion.walk_weight > 0.98 && !braking) {
            self.pivot = None;
        } else if let Some(facing) = facing.filter(|v| v.is_finite() && v.length_squared() > 0.5) {
            let target = facing_yaw(facing);
            if self.pivot.is_none_or(|p| angle(target - p.target).abs() > 0.02) {
                let arc = turn_arc(angle(target - previous.yaw), previous.yaw_rate);
                started = arc.abs();
                self.pivot = (started > 0.12 && planted).then_some(Pivot {
                    target,
                    arc,
                    carry: self.steps,
                });
            }
        }
        self.steps = self.pivot.map_or([Vec2::ZERO; 2], |p| p.steps(motion.yaw, support));
        started
    }
}

// During an in-place turn, give each foot half the beat to move. The
// planted foot cancels the actor's yaw around the floor anchor.
#[derive(Clone, Copy)]
struct Pivot {
    target: f32,
    arc: f32,
    carry: [Vec2; 2],
}

impl Pivot {
    fn steps(self, yaw: f32, support: Support) -> [Vec2; 2] {
        // A shoe that was already turning the other way has further to
        // travel than the hips. Split its return before the knees cross.
        let long_turn =
            self.arc.abs() > 2. || self.carry.iter().any(|step| (self.arc - step.x).abs() > 2.);
        let beats = match support {
            Support::Shoes if long_turn => 2.,
            Support::Shoes => 1.,
            // A quadruped's paws are farther from the turn center.
            // Use shorter steps to avoid crossing the opposite foreleg.
            Support::Paws => (self.arc.abs() / 0.88).ceil().max(1.),
        };
        // Unwrap about the midpoint, so an arc just past 180 degrees
        // does not look complete at its first sample.
        let mut left = angle(self.target - yaw);
        if (left - self.arc * 0.5).abs() > PI {
            left -= TAU.copysign(left);
        }
        let progress = 1. - left / self.arc;
        if progress < 0. {
            // An interrupted pivot can coast a few degrees in the old
            // direction before the hips reverse. Keep the stance planted.
            return self.carry.map(|step| Vec2::new(step.x + left - self.arc, step.y));
        }
        if progress >= 1. {
            return [Vec2::ZERO; 2];
        }
        let beat = (progress * beats).fract();
        let arc = self.arc / beats;
        // Start with the outside foot, unless the other one is still
        // airborne from an interrupted pivot. Finish that step first.
        let carry = if progress * beats < 1. {
            self.carry
        } else {
            [Vec2::ZERO; 2]
        };
        let first = if carry[0].y != carry[1].y {
            usize::from(carry[1].y > carry[0].y)
        } else {
            usize::from(arc > 0.)
        };
        std::array::from_fn(|side| {
            let t = (beat * 2. - if side == first { 0. } else { 1. }).clamp(0., 1.);
            let from = carry[side];
            // Interpolate the world bearing only during this foot's swing.
            // Dropping the old offset earlier slides a planted foot as the
            // root turns, especially if the player changes direction twice.
            let landing = ease(t);
            let rotation = from.x * (1. - landing) + (landing - beat) * arc;
            let height = from.y * (1. - landing);
            let peak = (0.065 * (arc - from.x).abs().min(1.)).max(from.y);
            let lift = height + (peak - height) * (4. * t * (1. - t)).powi(2);
            Vec2::new(rotation, lift)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use bevy::math::{Vec2, Vec3};

    use super::{Pivot, Support};
    use crate::regional_species::{Gait, PawSteps};

    #[test]
    fn a_quarter_turn_moves_one_diagonal_at_a_time() {
        let turn = Pivot { target: FRAC_PI_2, arc: FRAC_PI_2, carry: [Vec2::ZERO; 2] };
        let feet = [
            Vec3::new(-0.15, 0., 0.2),
            Vec3::new(0.15, 0., 0.2),
            Vec3::new(-0.15, 0., -0.2),
            Vec3::new(0.15, 0., -0.2),
        ];
        for beat in 0..4 {
            let yaw = (beat as f32 + 0.5) * FRAC_PI_2 / 4.;
            let steps = PawSteps(turn.steps(yaw, Support::Paws));
            let raised = feet.map(|point| {
                let (turn, lift) = steps.foot(Gait::Bound, point);
                assert!((turn * point).x * point.x > 0.);
                lift.y > 0.01
            });
            let left = beat % 2 == 0;
            assert_eq!(raised, [left, !left, !left, left]);
        }
    }
}
