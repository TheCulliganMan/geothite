//! Render a published stride smoothly between field position changes.
//! Humans and Minnesota species supply their own distance and cadence.

use std::f32::consts::TAU;

use super::Motion;

/// Distribute a published stride over the frames that would otherwise repeat
/// its final pose. Only completed travel is available for playback. At one
/// position per render the shoes use the exact distance-driven phase.
#[derive(Default)]
pub(super) struct StridePlayback {
    remaining: f32,
    seconds: f32,
    rate: f32,
    landing_rate: f32,
}

impl StridePlayback {
    pub(super) fn sample(&mut self, previous: &Motion, motion: &Motion, dt: f32) -> f32 {
        if motion.walk_weight == 0. || previous.walk_weight < 0.05 {
            *self = Self::default();
            return motion.phase;
        }
        let dt = dt.clamp(0., 0.25);
        if motion.phase_arc > 0. {
            // A wrap can hide a whole cycle from two normalized phases.
            // Replay only the latest bounded arc; a stalled publication
            // must not wind the body through several steps after arrival.
            self.remaining = (self.remaining + motion.phase_arc).min(1.75);
            // Limit how late a step can finish on a stalled host. If the
            // cadence changes, finish the outstanding arc with the new one.
            self.seconds = (previous.still_for + dt).min(0.125);
            let mean = self.remaining / self.seconds.max(1e-6);
            // Carry the velocity through an early publication. Bound the
            // incoming slope so the cubic never turns back or overshoots.
            self.rate = if self.rate > 0. {
                self.rate.clamp(0.25 * mean, 1.75 * mean)
            } else {
                mean
            };
            self.landing_rate = mean;
        }
        if self.seconds <= dt + 1e-6 {
            // Retain velocity for contiguous steps only. A held final pose
            // has no remaining travel to spend when motion resumes.
            self.rate = if self.seconds > 0. { self.landing_rate } else { 0. };
            self.remaining = 0.;
            self.seconds = 0.;
            return motion.phase;
        }
        // Sample the remaining cubic Hermite arc and its derivative. With
        // a steady cadence both slopes equal the mean and playback is linear.
        let t = dt / self.seconds;
        let u = 1. - t;
        let mean = self.remaining / self.seconds;
        let start = self.rate - mean;
        let end = self.landing_rate - mean;
        self.remaining = ((self.remaining + dt * (t * end - u * start)) * u)
            .clamp(0., self.remaining);
        self.rate = mean + start * u * (1. - 3. * t) + end * t * (3. * t - 2.);
        self.seconds -= dt;
        (motion.phase - self.remaining).rem_euclid(TAU)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use bevy::prelude::Vec2;

    use super::{Motion, StridePlayback};

    #[test]
    fn sparse_steps_fill_render_frames_without_predicting_travel() {
        for (hz, frames) in [(30, 1), (60, 3), (90, 10), (120, 2), (120, 12)] {
            let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
            let mut stride = StridePlayback::default();
            let mut phase = 0.;
            let dt = 1. / hz as f32;
            for frame in 1..=3 * hz {
                let position = Vec2::X * ((frame / frames * frames) as f32 * dt * 16.);
                let previous = motion;
                motion.advance(position, Some(Vec2::X), 16., dt);
                let next = stride.sample(&previous, &motion, dt);
                if frame > hz {
                    let arc = (next - phase).rem_euclid(TAU);
                    let expected = dt * TAU / crate::human_locomotion::WALK_DISTANCE;
                    assert!((arc - expected).abs() < 1e-4, "{hz}Hz frame {frame}: {arc}");
                }
                if frames == 1 || frame % frames == frames - 1 {
                    assert_eq!(next, motion.phase);
                }
                assert_eq!(position, motion.last_world_foot);
                phase = next;
            }
            let previous = motion;
            motion.advance(Vec2::ZERO, Some(Vec2::Y), 16., dt);
            assert_eq!(stride.sample(&previous, &motion, dt), 0.);
            assert_eq!(stride.remaining, 0.);
        }
    }

    #[test]
    fn changing_stride_speed_eases_without_passing_the_published_foot() {
        let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
        motion.walk_weight = 1.;
        motion.phase = TAU - 0.20;
        let mut playback = StridePlayback::default();
        let dt = 0.01;
        for arc in [0.48, 0.96, 0.56] {
            let mut previous = motion;
            previous.still_for = 7. * dt;
            motion.phase = (motion.phase + arc).rem_euclid(TAU);
            motion.phase_arc = arc;
            let mut last = previous.phase;
            let mut total = 0.;
            for frame in 0..8 {
                let next = playback.sample(&previous, &motion, dt);
                let advance = (next - last).rem_euclid(TAU);
                total += advance;
                assert!(advance > 0. && total <= arc + 1e-5);
                if frame == 0 && arc == 0.96 {
                    assert!(advance > 0.06 && advance < 0.12);
                }
                last = next;
                previous = motion;
                motion.phase_arc = 0.;
            }
            assert_eq!(last, motion.phase);
            assert!((total - arc).abs() < 1e-5);
        }
    }

    #[test]
    fn sparse_complete_cycle_retains_a_bounded_visual_arc() {
        let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
        motion.walk_weight = 1.;
        motion.phase = 0.75;
        let previous = motion;
        motion.phase_arc = TAU;
        motion.still_for = 0.;
        // A complete turn of phase returns to precisely the same wrapped value.
        let mut old = previous;
        old.still_for = 0.10;
        let mut playback = StridePlayback::default();
        let sample = playback.sample(&old, &motion, 1. / 60.);
        assert_ne!(sample, motion.phase);
        assert!(playback.remaining > 0. && playback.remaining <= 1.75);
    }
}
