//! Hold a supporting paw in map space, up to the reach of the lower
//! leg. Match the feet to the same sub-tile displacement and yaw as the
//! displayed skin. Keep the controller and every other actor independent.

use std::f32::consts::PI;

use bevy::math::{Vec2, Vec3};

use super::turn_steps::ease;
use super::{CreatureScale, Motion};

#[derive(Clone, Copy, Default)]
struct Contact {
    point: Vec2,
    height: f32,
    descending: bool,
    planted: bool,
    offset: Vec2,
}

#[derive(Default)]
pub(super) struct Contacts([Contact; 4]);

/// The previous stance in the new local frame. Turns in place have
/// their own stepping sequence and must not get a second yaw correction.
pub(super) struct Step {
    translation: Vec2,
    turn: Vec2,
    weight: f32,
    reach_ahead: f32,
    dt: f32,
}

impl Step {
    pub(super) fn between(
        previous: &Motion,
        current: &Motion,
        scale: CreatureScale,
        dt: f32,
    ) -> Option<Self> {
        let travel = current.last_world_foot - previous.last_world_foot;
        if current.walk_weight < 0.04
            || current.phase_arc > PI * 0.55
            || travel.length() > 1.5 * scale.square
            || !(0.0..=0.12).contains(&dt)
            || scale.model <= 0.
        {
            return None;
        }
        let delta = Vec2::new(travel.x, -travel.y) / scale.model;
        let weight = ease(current.walk_weight / 0.7);
        // Let the shoulder take a sharp turn before reaching along its
        // new forward axis. A held map sample retains the filtered pace.
        let straight = 1. - ease(current.turn_lead.abs() / 0.38);
        let reach_ahead = weight * straight * ease((current.speed - 4.) / 5.);
        Some(Self {
            translation: Vec2::from_angle(current.yaw).rotate(delta),
            turn: Vec2::from_angle(current.yaw - previous.yaw),
            weight,
            reach_ahead,
            dt,
        })
    }
}

impl Contacts {
    pub(super) fn follow(
        &mut self,
        step: Option<Step>,
        pads: [Option<Vec3>; 4],
    ) -> [Vec3; 4] {
        let Some(step) = step else {
            *self = Self::default();
            return [Vec3::ZERO; 4];
        };
        std::array::from_fn(|i| {
            let contact = &mut self.0[i];
            let Some(p) = pads[i] else {
                *contact = Contact::default();
                return Vec3::ZERO;
            };
            let center = Vec2::new(p.x, p.z);
            let loaded = 1. - ease((p.y - 0.012) / 0.048);
            let support = loaded * step.weight;
            // A very small animal can cover several body lengths in
            // one cycle. Never stretch its ankle across the next pad.
            let reach = (0.34 * p.x.abs()).min(0.055);
            let descending = if (p.y - contact.height).abs() < 0.0005 {
                contact.descending
            } else {
                p.y < contact.height
            };
            let goal = if contact.planted && loaded > 0. {
                let fixed = step.turn.rotate(contact.point) - step.translation;
                (fixed - center).clamp_length_max(reach) * support
            } else if descending {
                // Take up the front half of the available reach on the
                // way down. The planted leg can then use the full sweep.
                let descend = ease((0.15 - p.y) / 0.09);
                Vec2::Y * (reach * step.reach_ahead * descend)
            } else {
                Vec2::ZERO
            };
            // Release across the lift. The time bound also prevents a
            // single large keyboard sample from kicking the paw backward.
            let rate = 1.65 + 0.55 * step.reach_ahead;
            let change = (goal - contact.offset).clamp_length_max(rate * step.dt);
            let offset = contact.offset + change;
            *contact = Contact {
                point: center + offset,
                height: p.y,
                descending,
                planted: support > 0.30,
                offset,
            };
            Vec3::new(offset.x, 0., offset.y)
        })
    }
}
