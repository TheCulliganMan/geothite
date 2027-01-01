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

    /// Derive the stance speed from the same distance and phase increment.
    /// Filtering distance a second time makes the sole lag a speed change.
    pub(super) fn advance(
        &mut self,
        distance: f32,
        interval: f32,
        run: f32,
        natural_arc: f32,
    ) -> f32 {
        let cycle = cycle_distance(run) * self.stride;
        // Spend more of a brisk walk on the ground by taking quicker
        // steps. Keep the slow analog cadence and the full running rate.
        let brisk = ease((distance / (interval * cycle) - 1.62) / 2.);
        let walk_cadence = 1.62 + 0.68 * brisk;
        let cadence = walk_cadence + (2.50 - walk_cadence) * run;
        let arc = natural_arc.min(interval * TAU * cadence);
        self.compression = (distance * TAU / (cycle * arc)).max(1.);
        arc
    }
}

#[cfg(test)]
mod tests {
    use super::{TAU, Vec2, VisualGroundGait, cycle_distance};
    use crate::human_locomotion::REFERENCE_HEIGHT;
    use crate::new_bark_actors::{Motion, PLAYER_PRESENTATION_SCALE, Travel};
    use crystal_core::timing::GB_FRAME_RATE;

    #[test]
    fn walk_contact_follows_the_published_distance_on_speed_changes() {
        let scale = PLAYER_PRESENTATION_SCALE * 1.19 / REFERENCE_HEIGHT;
        let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
        for hz in [60., 30., 120.] {
            let dt = 1. / hz;
            for input in [0.35, 1., 0.45, 0.85] {
                let distance = input * 0.125 * GB_FRAME_RATE as f32 * dt;
                let foot = motion.last_world_foot + distance * Vec2::X;
                let pace = Travel::Foot { gait: Some(VisualGroundGait::Walking), width: 0.99 };
                motion.advance_with_stride(foot, Some(Vec2::X), scale, dt, 1., pace);
                let ground = motion.ground.expect("on-foot movement retains the measured stride");
                let sweep = cycle_distance(motion.run_weight) * ground.compression;
                let retreat = sweep * (motion.phase_arc / TAU) * scale;
                assert!((distance - retreat).abs() < 1e-5, "{hz} Hz, input {input}");
            }
        }
    }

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
