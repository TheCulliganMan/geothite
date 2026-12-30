//! Keep the hull and the marks it leaves on the same map-space trajectory.
use bevy::prelude::Vec2;
use crystal_render_api::{VisualActorId, VisualWorldFrame};

use super::Boat;
use crate::new_bark_actors::{self, MODEL_CLEARANCE, ModeledActors};
use crate::water_ripples::CanoeContact;

impl Boat {
    /// Lag only behind travel already published. Integrate a first-order
    /// follower along the segment so the last fraction coasts into place
    /// without predicting a destination or moving the collision point.
    pub(super) fn follow(&mut self, travel: Vec2, scale: f32, dt: f32) {
        if dt <= 0. {
            return;
        }
        let elapsed = 14. * dt;
        let gain = -(-elapsed).exp_m1();
        // Follow only the published travel. The shore adjustment belongs
        // to the current pose and must never accumulate into the glide.
        let offset = self.glide.unwrap_or_default() * (1. - gain) - travel * (gain / elapsed);
        self.glide = Some(if offset.length_squared() < (scale * 0.0005).powi(2) {
            Vec2::ZERO
        } else {
            offset.clamp_length_max(scale * 0.15)
        });
    }

    /// Offset in the same Y-up pixels as the published actor foot.
    pub(in crate::new_bark_actors) fn offset(&self) -> Vec2 {
        self.glide.unwrap_or_default() + self.clearance
    }
}

impl ModeledActors {
    /// Also covers a transfer, when a center-only swimmer impulse would
    /// produce a false splash at the bank.
    pub(crate) fn has_player_canoe(&self) -> bool {
        self.instances
            .get(&VisualActorId::Player)
            .is_some_and(|rider| rider.canoe.is_some())
    }

    /// Return the rendered waterline in source cells. The wet stencil
    /// decides independently whether each point actually touches water.
    pub(crate) fn canoe_contact(&self, frame: &VisualWorldFrame) -> Option<CanoeContact> {
        if self.map_id != frame.map_id.as_ref()
            || !frame.tile_size.is_finite()
            || frame.tile_size.min_element() <= 0.
        {
            return None;
        }
        let rider = self.instances.get(&VisualActorId::Player)?;
        let boat = rider.canoe.as_ref()?;
        let offset = boat.glide? + boat.clearance;
        let stroke = rider.person.canoe?;
        let actor = frame
            .actors
            .iter()
            .find(|actor| actor.id == VisualActorId::Player && new_bark_actors::is_canoe(actor))?;
        let size = new_bark_actors::character_scale(actor, frame.tile_size.y);
        let scale = size / frame.tile_size.x;
        // world_foot already subtracts the scrolling center and includes
        // grid_origin. Convert from centered Y-up pixels to map X/Z cells.
        let foot = rider.motion.last_world_foot + offset;
        let center = (Vec2::new(foot.x, -foot.y)
            + frame.grid_size.as_vec2() * frame.tile_size * 0.5)
            / frame.tile_size.x;
        let (sin, cos) = rider.motion.yaw.sin_cos();
        let forward = Vec2::new(sin, cos);
        let shaft_side = Vec2::new(cos, -sin);
        // Immersion includes heel and lift. Applying the full rider
        // rotation again would pull the waterline sideways on a turn.
        let blade = stroke
            .immersion(MODEL_CLEARANCE / size)
            .map(|(point, depth)| {
                let at = center + (shaft_side * point.x + forward * point.z) * scale;
                at.extend(depth)
            });
        Some(CanoeContact {
            center,
            forward,
            scale,
            blade,
        })
    }
}
