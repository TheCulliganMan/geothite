//! Wings and fins keep beating as the actor coasts to a stop. The
//! published position and the cadence of a planted foot stay independent.

use std::f32::consts::TAU;

use bevy::prelude::{Quat, Transform, Vec2};

use super::oscillator::Oscillator;
use super::{CreatureScale, Motion};
use crate::regional_species::Gait;
use crate::species_rig::SpeciesRig;

#[derive(Default)]
pub(super) struct Glide {
    phase: f32,
    balance: Oscillator,
}

impl Glide {
    /// Sample across repeated field positions using filtered travel speed.
    /// A studio strip contains two beats and a compact strip contains one.
    pub(super) fn sample(
        &mut self,
        gait: Gait,
        rig: &SpeciesRig,
        scale: CreatureScale,
        previous: &Motion,
        now: &Motion,
        dt: f32,
    ) -> Option<f32> {
        let (beats, pitch, roll) = match gait {
            Gait::Wing => (1.85, 3.4, 0.155),
            Gait::Hover => (0.86, 1.9, 0.077),
            Gait::Swim => (1.08, 1.1, 0.043),
            Gait::Step | Gait::Bound | Gait::Hop | Gait::Slide => {
                *self = Self::default();
                return None;
            }
        };
        let dt = dt.min(0.25);
        let pace = |m: &Motion| m.speed * m.walk_weight;
        if now.walk_weight > 0. {
            let minimum = if rig.studio.is_some() { beats * 0.5 } else { beats };
            let distance = 0.5 * (pace(previous) + pace(now)) * scale.square / scale.model * dt;
            let arc = rig.locomotion_phase_delta(distance, dt, 0.).max(TAU * minimum * dt);
            self.phase = (self.phase + arc).rem_euclid(TAU);
        }
        // A change in forward speed pitches the chest. Bank with the
        // actual turn, letting the head look ahead of it and the chest
        // finish rolling level as the heading straightens out.
        let load = |m: &Motion| m.walk_weight * (0.48 + 0.52 * (m.speed / 6.).min(1.));
        let change = load(now) - load(previous);
        let turn = (now.yaw_rate / 6.5).clamp(-1., 1.);
        let goal = Vec2::new(0., -roll * turn * load(now));
        self.balance.follow(goal, Vec2::X * (pitch * change), 1.97, 10.6, dt);
        Some(self.phase)
    }

    pub(super) fn tilt(&self) -> Vec2 {
        self.balance.angle
    }
}

/// Rotate the entire suspended body, including its folded feet. Let the
/// neck absorb most of the bank so the gaze can stay near the horizon.
pub(super) fn bank(rig: &SpeciesRig, pose: &mut [Transform], tilt: Vec2, swimming: bool) {
    let chest = Quat::from_rotation_z(tilt.y) * Quat::from_rotation_x(tilt.x);
    let level = Quat::from_rotation_x(-0.66 * tilt.x) * Quat::from_rotation_z(-0.87 * tilt.y);
    if let Some(studio) = &rig.studio {
        studio.focus.bank(pose, chest, level);
    } else {
        crate::regional_species::bank_in_turn(pose, chest, level);
    }
    if !swimming {
        // A broad wing needs a little clearance on the inside of a
        // turn. The lift has zero slope as the wings return to level.
        pose[0].translation.y += 2.4 * tilt.y * tilt.y + 0.9 * tilt.x * tilt.x;
    }
}
