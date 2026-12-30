//! Northstar opponents plant their feet in the stance from their battle art.
//! The existing challenge beat supplies all movement, including the single
//! command and the transition to a held pose. Nothing here advances time.
mod cast;
#[cfg(test)]
mod tests;

use bevy::math::{EulerRot, Quat, Vec3};
use bevy::prelude::Transform;

use crate::human_locomotion;
use crate::new_bark_actors::trainer_motion::{Challenge, Gesture};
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
    /// Both hands rest against the opposite sleeve. A prop held with
    /// both hands in front of the chest needs a different elbow plane.
    pub(super) fn folded(self) -> bool {
        self.hands[0].x < -0.18 && self.hands[1].x > 0.18
    }

    /// Keep a crossed guard, a camera or a two-handed prop together.
    /// Otherwise choose the active arm from this trainer's authored pose.
    pub(super) fn lead(self) -> Option<usize> {
        if self.hands.iter().all(|p| p.x.abs() < 0.4) {
            return None;
        }
        let reach = |p: Vec3| p.x.abs() + p.y * 0.5 + p.z;
        Some(usize::from(reach(self.hands[1]) > reach(self.hands[0])))
    }

    pub(super) fn direct(self, gesture: &mut Gesture) {
        // The stock command turns the left shoulder toward the opponent.
        // Mirror its weight transfer and gaze for right-handed trainers.
        let turn = match self.lead() {
            Some(1) => -1.,
            Some(_) => 1.,
            None => 0.58,
        };
        gesture.shoulder *= turn;
        gesture.look *= turn;
        gesture.shift *= turn;
    }

    fn targets(self, timing: Challenge) -> [Vec3; 2] {
        let mut hands = self.hands;
        if self.folded() {
            // Carry the guard with the chest as it turns. Pushing the
            // palms forward independently breaks contact with the sleeves.
            return hands;
        }
        let Some(lead) = self.lead() else {
            let lift = 0.065 * timing.draw + 0.043 * timing.extend - 0.032 * timing.recover;
            let push = 0.079 * timing.drive - 0.037 * timing.draw;
            return hands.map(|p| p + Vec3::new(0., lift, push));
        };
        let side = if lead == 0 { 1. } else { -1. };
        let palm = &mut hands[lead];
        // Leave a raised fist clear of the cheek. A lower hand can draw
        // in against the ribs, then open in a rising, forward arc.
        let raised = ((palm.y - 2.20) / 0.51).clamp(0., 1.);
        let gather = (0.25 * palm.x.abs()).min((palm.x.abs() - 0.60 * raised).max(0.));
        palm.x += side * (0.085 * timing.recover - gather * timing.draw);
        palm.y += (0.225 - 0.34 * raised) * timing.extend
            - 0.136 * timing.draw - 0.098 * timing.recover;
        palm.z += (0.375 - 0.10 * raised) * timing.extend
            - 0.18 * (1. - raised) * timing.draw + 0.073 * timing.open;
        hands
    }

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
        let timing = gesture.challenge;
        let lean = 0.085 * timing.drive - 0.046 * timing.draw + 0.018 * timing.recover;
        human_locomotion::rotate_world(
            rig,
            pose,
            chest,
            Quat::from_euler(
                EulerRot::YXZ,
                self.turn * 0.44,
                self.crouch * 1.45 + lean,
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
                -0.032 - self.crouch * 1.18 - 0.88 * lean,
                self.tilt * 0.5,
            ),
        );
        let frame = human_locomotion::world(rig, pose, chest)
            * human_locomotion::world(rig, rest, chest).inverse();
        self.targets(timing)
            .map(|target| frame.transform_point3(target + Vec3::Y * (0.009 * breath)))
    }
}
