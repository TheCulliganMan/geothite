//! Northstar opponents plant their feet in the stance from their battle art.
//! The existing challenge beat supplies all movement, including the single
//! command and the transition to a held pose. Nothing here advances time.
mod cast;
#[cfg(test)]
mod tests;

use bevy::math::{EulerRot, Quat, Vec3};
use bevy::prelude::Transform;

use crate::human_locomotion;
use crate::new_bark_actors::trainer_motion::Gesture;
use crate::open_people::PersonRig;

#[derive(Clone, Copy)]
pub(crate) struct BattlePortrait {
    hands: [Vec3; 2],
    half_stance: f32,
    stagger: f32,
    turn: f32,
    tilt: f32,
    pub(super) crouch: f32,
}

impl BattlePortrait {
    pub(super) fn plant(self, hips: Vec3, feet: &mut [(Vec3, Quat); 2]) {
        // Set both targets before the shared leg solver limits hip height.
        // The actor's floor and the bind rotation of either sole stay intact.
        let center = (feet[0].0.z + feet[1].0.z) * 0.5;
        for ((ankle, _), side) in feet.iter_mut().zip([1., -1.]) {
            ankle.x = hips.x + side * self.half_stance;
            ankle.z = center + side * self.stagger;
        }
    }

    pub(super) fn palms(
        self,
        rig: &PersonRig,
        rest: &[Transform],
        pose: &mut [Transform],
        gesture: &Gesture,
        breath: f32,
    ) -> [Vec3; 2] {
        // Follow the command's shoulder turn. Keep the face directed toward
        // the other trainer even when the torso leans over the lead leg.
        let chest = rig.skin_nodes[rig.chest_joint];
        human_locomotion::rotate_world(
            rig,
            pose,
            chest,
            Quat::from_euler(
                EulerRot::YXZ,
                self.turn * 0.44,
                self.crouch * 1.45,
                self.tilt * 0.5,
            ),
        );
        human_locomotion::rotate_world(
            rig,
            pose,
            rig.skin_nodes[rig.head_joint],
            Quat::from_euler(
                EulerRot::YXZ,
                self.turn * 0.56,
                -0.032 - self.crouch * 1.18,
                self.tilt * 0.5,
            ),
        );
        let frame = human_locomotion::world(rig, pose, chest)
            * human_locomotion::world(rig, rest, chest).inverse();
        let mut hands = self.hands;
        // Put the existing command on the extended arm. This leaves the
        // other hand close to a whistle, notebook, coat lapel or belt.
        let reach = |p: Vec3| p.x.abs() + p.y * 0.5 + p.z;
        let lead = usize::from(reach(hands[1]) > reach(hands[0]));
        hands[lead].y += 0.09 * gesture.signal[0];
        hands[lead].z += 0.22 * gesture.signal[0] - 0.065 * gesture.reach[0];
        hands.map(|target| frame.transform_point3(target + Vec3::Y * (0.009 * breath)))
    }
}

/// Solve the two arm segments without stretching the skin. Use a lower,
/// wider elbow for a hand resting on the hip than for crossed forearms.
pub(super) fn reach(
    rig: &PersonRig,
    pose: &mut [Transform],
    [upper, lower, wrist]: [usize; 3],
    side: usize,
    target: Vec3,
) {
    const PALM: f32 = 0.123;
    let shoulder = human_locomotion::world(rig, pose, upper).w_axis.truncate();
    let delta = target - shoulder;
    let axis = delta.normalize_or(Vec3::NEG_Y);
    let arm = pose[lower].translation.length();
    let forearm = pose[wrist].translation.length() + PALM;
    // Ease through the last tenth of the reach. A hard clamp makes the
    // elbow snap straight and reverse abruptly as the command peaks.
    let requested = delta.length().max((arm - forearm).abs() + 0.01);
    let limit = arm + forearm - 0.008;
    let window = 0.10 * limit;
    let overlap = (window - (requested - limit).abs()).max(0.);
    let distance = requested.min(limit) - overlap * overlap / (4. * window);
    let along = (arm * arm - forearm * forearm + distance * distance) / (2. * distance);
    let bend = (arm * arm - along * along).max(0.).sqrt();
    let sign = if side == 0 { 1. } else { -1. };
    let outward = 0.38 + 0.30 * (sign * target.x * 4. + 0.5).clamp(0., 1.);
    let back = -0.64 + 0.43 * ((target.y - 1.7) / 0.30).clamp(0., 1.);
    let pole = Vec3::new(sign * outward, -1., back);
    let radial = pole
        .reject_from_normalized(axis)
        .normalize_or(axis.any_orthonormal_vector());
    let elbow = axis * along + radial * bend;
    super::aim(rig, pose, upper, lower, elbow);
    super::aim(rig, pose, lower, wrist, axis * distance - elbow);
}
