//! Residual swing of the tail and ears on a moving animal. The studio
//! take supplies the active wag, ear flicks and their individual timing.
//! The response here is only to changes in the actor's travel.

use bevy::prelude::{Quat, Transform, Vec2};
use crystal_render_api::VisualCompanionHop;

use super::oscillator::Oscillator;
use super::turn_steps::angle;
use super::Motion;
use crate::species_rig::SpeciesRig;

pub(super) struct FollowThrough {
    tail: Option<usize>,
    ears: Option<[usize; 2]>,
    motion: Swing,
}

#[derive(Default)]
struct Swing {
    velocity: Vec2,
    tail: Oscillator,
    ears: Oscillator,
}

impl FollowThrough {
    pub(super) fn new(rig: &SpeciesRig) -> Option<Self> {
        let (tail, ears) = rig.studio.as_ref()?.loose_controls(rig);
        (tail.is_some() || ears.is_some()).then_some(Self {
            tail,
            ears,
            motion: Swing::default(),
        })
    }

    pub(super) fn advance(
        &mut self,
        pose: &mut [Transform],
        previous: &Motion,
        now: &Motion,
        hop: Option<VisualCompanionHop>,
        dt: f32,
        active: bool,
    ) {
        if !active || dt > 0.18 {
            self.motion = Swing::default();
            return;
        }
        let swing = &mut self.motion;
        if dt >= 0.0001 {
            let pace = now.walk_weight * (0.5 + 0.5 * (now.speed / 12.).min(1.));
            let fall = hop.filter(|cue| cue.peak > 0. && (0.0..=1.0).contains(&cue.phase))
                .map_or(0., |cue| 2. * cue.phase - 1.);
            let turn = (angle(now.yaw - previous.yaw) / dt).clamp(-9., 9.);
            let velocity = Vec2::new(pace - 0.84 * fall, turn);
            let change = velocity - swing.velocity;
            swing.velocity = velocity;
            // The brush continues along the previous heading, then passes
            // through neutral. The shorter ears recover ahead of the tip.
            swing.tail.follow(
                Vec2::new(-0.045 * pace, -0.031 * turn),
                Vec2::new(-2.4, -0.22) * change,
                2.35,
                7.8,
                dt,
            );
            swing.ears.follow(
                Vec2::new(-0.082 * pace, 0.010 * turn),
                Vec2::new(-2.7, 0.135) * change,
                4.1,
                11.,
                dt,
            );
        }
        if let Some(tail) = self.tail {
            let tip = swing.tail.angle.clamp_length_max(0.32);
            let rotate = Quat::from_rotation_y(tip.y) * Quat::from_rotation_x(tip.x);
            pose[tail].rotation = (rotate * pose[tail].rotation).normalize();
        }
        if let Some(ears) = self.ears {
            let bend = swing.ears.angle.clamp_length_max(0.16);
            for (joint, side) in ears.into_iter().zip([-1., 1.]) {
                let fold = bend.x - 0.33 * side * bend.y;
                let rotate = Quat::from_rotation_z(bend.y) * Quat::from_rotation_x(fold);
                pose[joint].rotation = (rotate * pose[joint].rotation).normalize();
            }
        }
    }
}
