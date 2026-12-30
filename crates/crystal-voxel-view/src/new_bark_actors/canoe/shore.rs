//! Leave room for the two stems and the beam of a canoe turning near
//! shore. The actor and its interaction square stay on the published path.

use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::geometry::{HALF_BEAM, HALF_LENGTH};
use super::{Boat, Motion};
use crate::new_bark_actors::water_at;

impl Boat {
    /// Move the whole visual rig together. The same shift is used for the
    /// paddle and wake contacts, and retained at the start of a landing.
    pub(in crate::new_bark_actors) fn berth(
        &mut self,
        frame: &VisualWorldFrame,
        motion: &Motion,
        scale: f32,
        boarding: Option<f32>,
    ) -> Vec3 {
        let travel = motion.last_world_foot + self.glide.unwrap_or_default();
        let grid = frame.grid_size.as_vec2() * 0.5 - frame.grid_origin.as_vec2();
        let center = grid + Vec2::new(travel.x, -travel.y) / frame.tile_size;
        let (sin, cos) = motion.yaw.sin_cos();
        let reach = |along: f32, across: f32| {
            let radius = (HALF_LENGTH * along).hypot(HALF_BEAM * across);
            // A paddle needs extra space at the broad side of the boat.
            scale * radius + frame.tile_size.y * (0.24 + 0.34 * across.abs())
        };
        let ends = Vec2::new(reach(sin, cos), reach(cos, sin)) / frame.tile_size;
        let delta = clearance(frame, center, ends) * frame.tile_size;
        let t = boarding.unwrap_or(1.).clamp(0., 1.);
        self.clearance = Vec2::new(delta.x, -delta.y).clamp_length_max(scale * HALF_LENGTH)
            * (t * t * (3. - 2. * t));
        let offset = self.offset();
        Vec3::new(offset.x, 0., -offset.y)
    }
}

// Project onto the water between the first two dry edges. Start easing
// before a stem reaches land so the last paddle stroke still advances.
// A narrow passage must never push the boat across its opposite shore.
fn clearance(frame: &VisualWorldFrame, center: Vec2, reach: Vec2) -> Vec2 {
    let size = frame.grid_size.as_ivec2();
    let inside = |p: IVec2| p.min_element() >= 0 && p.cmplt(size).all();
    let room = |p: IVec2, axis: IVec2, radius: f32| {
        let bank = |side: i32| {
            let dir = axis * side;
            for step in 1..=6 {
                let q = p + dir * step;
                if !inside(q) {
                    break;
                }
                if !water_at(frame, q.as_uvec2()) {
                    let edge = q.as_vec2() + Vec2::splat(0.5) - dir.as_vec2() * 0.5;
                    return (edge - center).dot(dir.as_vec2()).max(0.);
                }
            }
            // A cropped edge is not a bank.
            10.
        };
        let a = bank(-1);
        let b = bank(1);
        let toward_middle = 0.36 * (b - a).abs();
        let push = |gap: f32| (radius - gap * 0.68).max(0.);
        (push(a) - push(b)).clamp(-toward_middle, toward_middle)
    };

    // The rider usually straddles four source cells. Blend the wet
    // samples as each one enters or leaves the footprint at a bend.
    let anchor = (center - Vec2::splat(0.5)).floor().as_ivec2();
    let mut offset = Vec2::ZERO;
    let mut weight = 0.;
    for p in [anchor, anchor + IVec2::X, anchor + IVec2::Y, anchor + IVec2::ONE] {
        if !inside(p) || !water_at(frame, p.as_uvec2()) {
            continue;
        }
        let d = (p.as_vec2() + Vec2::splat(0.5) - center).abs();
        let w = (1. - d.x) * (1. - d.y);
        offset += Vec2::new(room(p, IVec2::X, reach.x), room(p, IVec2::Y, reach.y)) * w;
        weight += w;
    }
    offset / weight.max(0.08)
}
