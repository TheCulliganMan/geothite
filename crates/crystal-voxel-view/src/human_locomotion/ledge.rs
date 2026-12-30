//! Carry a running takeoff into the authored jump clip.

use bevy::prelude::{Quat, Transform};

use super::footwork::ease;
use super::{HumanLocomotion, rotate_world};
use crate::open_people::PersonRig;

impl HumanLocomotion {
    /// The field trajectory already supplies root travel and height. Blend
    /// the authored articulation into the continuing stride just once.
    pub(crate) fn blend_hop(
        &self,
        rig: &PersonRig,
        body: &mut [Transform],
        hop: &mut Vec<Transform>,
        (progress, arc): (f32, f32),
        lead: Option<usize>,
    ) {
        hop.resize(body.len(), Transform::IDENTITY);
        rig.sample("Jump", progress.clamp(0., 1.) * rig.duration("Jump"), hop);
        crate::hand_pose::relax(rig, hop);
        let weight = if let Some(lead) = lead {
            self.reach(rig, hop, lead, progress);
            ease(arc)
        } else {
            arc
        };
        for (joint, air) in body.iter_mut().zip(hop) {
            joint.rotation = joint.rotation.slerp(air.rotation, weight).normalize();
        }
    }

    /// Split the symmetric authored tuck into a running leap. The knee
    /// reaches first, then the opposite arm. Open the shin on descent.
    fn reach(&self, rig: &PersonRig, pose: &mut [Transform], lead: usize, progress: f32) {
        let reach = ease((progress - 0.46) / 0.38);
        let drive = ease(progress / 0.40) * ease((1. - progress) / 0.36);
        let other = 1 - lead;
        for (joint, pitch) in [
            (self.legs[lead].upper, -0.46 + 0.18 * reach),
            (self.legs[lead].lower, 0.09 - 0.49 * reach),
            (self.legs[lead].foot, -0.19 + 0.15 * reach),
            (self.legs[other].upper, 0.34),
            (self.legs[other].lower, -0.13),
            (self.arms[other][0], -0.43 - 0.69 * drive),
            (self.arms[other][1], -0.39 * drive),
            (self.arms[lead][0], 0.13 * drive),
            (rig.skin_nodes[rig.head_joint], -0.16 + 0.11 * reach),
        ] {
            rotate_world(rig, pose, joint, Quat::from_rotation_x(pitch));
        }
    }
}
