//! Presentation timing for a human on foot. The controller can cross a
//! tile in four ticks. Repeating a whole anatomical stride for every short
//! distance at that speed makes the feet flicker between opposite poses.

use std::f32::consts::TAU;

use bevy::math::Vec2;
use crystal_render_api::VisualGroundGait;

use super::cycle_distance;
use super::travel::approach;
use super::turn_steps::ease;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Ground {
    walk_rate: f32,
    run_rate: f32,
    speed: f32,
    pub(super) travel: Vec2,
    pub(super) width: f32,
    pub(super) stride: f32,
    pub(super) compression: f32,
    pub(super) stopping: bool,
}

impl Ground {
    pub(super) fn blend(
        &mut self,
        walk: &mut f32,
        run: &mut f32,
        moving: bool,
        gait: Option<VisualGroundGait>,
        speed: f32,
        dt: f32,
    ) {
        self.stopping = !moving;
        let (goal, frequency) = if moving { (1., 32.) } else { (0., 24.) };
        *walk = approach(*walk, &mut self.walk_rate, goal, frequency, dt).clamp(0., 1.);
        if (*walk - goal).abs() < 0.0005 && self.walk_rate.abs() < 0.012 {
            *walk = goal;
            self.walk_rate = 0.;
        }
        if !moving {
            // Keep the departing gait underneath the stop. Switching to a
            // walk here would extend a running stance underneath both feet.
            self.run_rate = 0.;
            if *walk == 0. {
                *run = 0.;
                self.speed = 0.;
            }
            return;
        }
        let target = match gait {
            Some(VisualGroundGait::Running) => 1.,
            Some(VisualGroundGait::Walking) => 0.,
            Some(VisualGroundGait::Standing) => *run,
            None => ((speed - 1.6) / 2.).clamp(0., 1.),
        };
        *run = approach(*run, &mut self.run_rate, target, 20., dt).clamp(0., 1.);
    }

    /// Distance still owns the cycle. For fast travel, spend less of it
    /// on the floor and leave enough frames to see the knee and arm swing.
    pub(super) fn advance(
        &mut self,
        distance: f32,
        interval: f32,
        run: f32,
        natural_arc: f32,
    ) -> f32 {
        let speed = distance / interval;
        if self.speed == 0. {
            self.speed = speed;
        } else {
            self.speed += (speed - self.speed) * (1. - (-21. * interval).exp());
        }
        // A full left/right cycle, not a single footfall. The cap ramps
        // with the arms even when the game changes speed in one tick.
        let cycle = cycle_distance(run) * self.stride;
        // At keyboard walking speed, take quicker steps before sacrificing
        // support time. Keep the ordinary analog walk and full run intact.
        let brisk = ease((speed / cycle - 1.62) / 2.);
        let cadence = 1.62 + 0.88 * run + 0.32 * brisk * (1. - ease(run));
        self.compression = (self.speed / (cycle * cadence)).clamp(1., 6.);
        natural_arc.min(interval * TAU * cadence)
    }
}

#[cfg(test)]
mod tests {
    use super::{TAU, Vec2, VisualGroundGait};
    use crate::new_bark_actors::{Motion, Travel};

    #[test]
    fn full_speed_walk_does_not_turn_into_a_run() {
        let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
        let mut foot = Vec2::ZERO;
        for (gait, speed, target) in [
            (VisualGroundGait::Walking, 0.125, 0.),
            (VisualGroundGait::Running, 0.25, 1.),
            (VisualGroundGait::Walking, 0.125, 0.),
        ] {
            for _ in 0..60 {
                let pace = Travel::Foot { gait: Some(gait), width: 1. };
                foot.x += speed;
                let before = motion;
                motion.advance_with_stride(foot, Some(Vec2::X), 1.25, 1. / 60., 1., pace);
                assert_eq!(motion.last_world_foot, foot);
                assert!((motion.run_weight - before.run_weight).abs() < 0.13);
                assert!((0.15..0.27).contains(&motion.phase_arc));
                assert_eq!(motion.phase, (before.phase + motion.phase_arc).rem_euclid(TAU));
            }
            assert!((motion.run_weight - target).abs() < 0.001);
        }
        let phase = motion.phase;
        let pace = Travel::Foot { gait: Some(VisualGroundGait::Standing), width: 1. };
        motion.advance_with_stride(foot, Some(Vec2::X), 1.25, 1. / 60., 1., pace);
        assert!(motion.walk_weight < 1.);
        assert_eq!(motion.phase, phase);
    }
}
