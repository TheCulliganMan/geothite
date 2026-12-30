//! Follow a completed ledge step without placing a walking partner on
//! the blocked tile. This history belongs only to the field presentation.

use bevy::math::Vec2;
use crystal_assets::minnesota_small_sprite::FieldPose;
use crystal_core::world::map::TilePosition;

use super::super::VisibleLedgeJump;
use super::{Pose, STEP, State, position};
#[cfg(feature = "voxel-view")]
use super::VisualCompanionHop;

pub(super) struct Crossing {
    from: Vec2,
    to: Vec2,
    arrived: bool,
    phase: Option<f32>,
    extra: Option<f32>,
}

impl Crossing {
    fn pose(&self, t: f32) -> Pose {
        Pose {
            point: self.from.lerp(self.to, t),
            facing: (self.to - self.from).normalize_or(Vec2::NEG_Y),
            frame: FieldPose::Rest,
        }
    }

    pub(super) fn landing(&self) -> Option<Vec2> {
        self.phase.filter(|p| (0.0..=1.0).contains(p)).map(|_| self.to)
    }

    // A free-moving trainer can stop short of a full square beyond the
    // landing. The partner can rest there while the trail is still short.
    pub(super) fn settled(&self) -> bool {
        self.phase.is_some_and(|p| p >= 1.25)
    }

    #[cfg(feature = "voxel-view")]
    pub(super) fn cue(&self) -> Option<VisualCompanionHop> {
        let phase = self.phase.filter(|&p| p < 1.25)?;
        Some(VisualCompanionHop {
            phase,
            peak: 0.43 * STEP,
            ledge_span: Some((self.to - self.from) * STEP),
        })
    }
}

impl State {
    pub(super) fn follow(
        &mut self,
        here: Vec2,
        from: Option<TilePosition>,
        jump: Option<VisibleLedgeJump>,
        dt: f32,
    ) -> Option<Pose> {
        if let Some(jump) = jump {
            let start = position(jump.from) + jump.departure / STEP;
            let end = position(jump.to);
            if self.crossing.as_ref().is_none_or(|c| c.from != start || c.to != end || c.arrived) {
                self.trail.record(start);
                self.crossing = Some(Crossing {
                    from: start,
                    to: end,
                    arrived: false,
                    phase: None,
                    extra: None,
                });
            }
            // Approach along the trainer's actual path, including a turn
            // on the last square. Wait on the lip until the landing clears.
            let behind = 1. - here.distance(start);
            if behind > 0. {
                return self.trail.behind(behind, true);
            }
            return self.crossing.as_ref().map(|crossing| crossing.pose(0.));
        }

        let Some(crossing) = &mut self.crossing else {
            return self.trail.follow(here, from);
        };
        if !crossing.arrived {
            self.trail.reset();
            self.trail.record(crossing.to);
            crossing.arrived = true;
        }
        // Discontinuous travel is a warp. Never draw a jump to another room.
        if self.trail.points.back().is_none_or(|last| last.distance(here) > 1.01) {
            self.crossing = None;
            self.trail.reset();
            return self.trail.follow(here, from);
        }
        let moving = self.trail.extend(here, from);
        if crossing.phase.is_none() && here.distance(crossing.to) < 0.62 {
            return Some(crossing.pose(0.));
        }
        // One short preparation, then complete the leap even if the
        // trainer stops. The existing cue also articulates the paws.
        let phase = (crossing.phase.unwrap_or(-0.22) + dt.max(0.) / 0.22).min(1.25);
        crossing.phase = Some(phase);
        if phase < 1. {
            return Some(crossing.pose(phase.max(0.)));
        }

        // The trainer can already be around the next corner. Pay off the
        // remaining distance along those recorded segments, never a chord.
        let length: f32 = self
            .trail
            .points
            .iter()
            .zip(self.trail.points.iter().skip(1))
            .map(|(a, b)| a.distance(*b))
            .sum();
        if length < 1. {
            return Some(crossing.pose(1.));
        }
        let extra = crossing.extra.get_or_insert(length - 1.);
        let behind = 1. + *extra;
        *extra = (*extra - 6. * dt).max(0.);
        if behind == 1. && phase >= 1.25 {
            self.crossing = None;
        }
        self.trail.behind(behind, moving || behind > 1.)
    }
}
