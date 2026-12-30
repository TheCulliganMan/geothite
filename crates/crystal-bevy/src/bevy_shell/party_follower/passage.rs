//! Make room when the trainer doubles back through the partner. The
//! trail, occupied square, classic sprite and gameplay facing stay put.

use bevy::prelude::Vec2;

use super::{OBJECT_CLEARANCE, Pose, position, tile_at};

// At a right angle the two centers remain at least sqrt(0.5) apart.
const RANGE: f32 = 0.70;
const WIDTH: f32 = 0.46;


#[derive(Default)]
pub(super) struct Passage {
    side: Option<Vec2>,
}

impl Passage {
    /// Return the model offset in squares and its heading along the arc.
    /// A pause anywhere on the arc holds that position until travel resumes.
    pub(super) fn step(
        &mut self,
        pose: Pose,
        trainer: Vec2,
        actors: impl Iterator<Item = Vec2>,
    ) -> (Vec2, Vec2) {
        let ahead = trainer - pose.point;
        let weight = 1. - ahead.length_squared() / (RANGE * RANGE);
        if weight <= 0. {
            self.side = None;
            return (Vec2::ZERO, pose.facing);
        }

        // Stay inside the exact square that passed the terrain check.
        // On a diagonal this can leave more room on one side than the other.
        let right = self.side.unwrap_or(Vec2::new(pose.facing.y, -pose.facing.x));
        let local = pose.point - position(tile_at(pose.point));
        let mut space = [room(local, right), room(local, -right)];
        for offset in actors {
            let along = offset.dot(right);
            let across = offset.perp_dot(right);
            let chord = OBJECT_CLEARANCE * OBJECT_CLEARANCE - across * across;
            if chord > 0. {
                let limit = (along.abs() - chord.sqrt()).max(0.);
                let slot = &mut space[usize::from(along < 0.)];
                *slot = (*slot).min(limit);
            }
        }
        // Hold the chosen side through closest approach, even when the
        // trainer turns to face the partner or stops shoulder to shoulder.
        let use_left = self.side.is_none() && space[1] > space[0] + 0.01;
        let side = if use_left { -right } else { right };
        self.side = Some(side);
        let reach = space[usize::from(use_left)];
        let bend = ahead.dot(pose.facing) / RANGE;
        let facing = (pose.facing + side * (2.2 * reach * weight * bend)).normalize_or_zero();
        (side * (reach * weight * weight), facing)
    }
}

fn room(local: Vec2, side: Vec2) -> f32 {
    let mut reach = WIDTH;
    for (at, step) in [(local.x, side.x), (local.y, side.y)] {
        if step.abs() > 0.0001 {
            reach = reach.min((0.48 - at * step.signum()) / step.abs());
        }
    }
    reach.max(0.)
}
