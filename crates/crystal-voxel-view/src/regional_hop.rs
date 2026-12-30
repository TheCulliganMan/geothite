//! A short weight shift around a partner's idle hop. The field owns the
//! trajectory. This layer only changes the joints relative to that path.

use bevy::prelude::{Quat, Transform, Vec3};

use super::{
    BODY, CREST, Gait, HEAD, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP, RIGHT, RIGHT_CREST, RIGHT_FOOT,
    RIGHT_HIND, RIGHT_TIP, nod, smooth, turn_chest,
};

#[derive(Clone, Copy)]
pub(crate) struct HopPose {
    pub(crate) dip: f32,
    pub(crate) pitch: f32,
    pub(crate) nod: f32,
    lead: f32,
    trail: f32,
}

impl HopPose {
    pub(crate) fn sample(phase: f32, gait: Gait, walking: f32) -> Self {
        let pulse = |start: f32, peak: f32, end: f32| {
            smooth((phase - start) / (peak - start)) * smooth((end - phase) / (end - peak))
        };
        let weight = 1. - 0.82 * walking;
        // Offset the head from the chest. It comes up first as the body
        // uncoils and dips after the feet have reached the ground.
        let gather = pulse(-0.25, -0.105, 0.015);
        let spring = pulse(-0.11, 0.19, 0.63);
        let reach = pulse(0.47, 0.89, 1.13);
        let land = pulse(0.965, 1.075, 1.25);
        let bend = match gait {
            Gait::Step | Gait::Bound | Gait::Hop => weight,
            Gait::Wing | Gait::Hover | Gait::Swim | Gait::Slide => 0.42 * weight,
        };
        let pitch = (0.086 * gather - 0.118 * spring + 0.091 * reach + 0.068 * land) * bend;
        let nod = -0.71 * pitch + bend * (
            0.059 * pulse(-0.25, -0.15, -0.04)
                - 0.098 * pulse(-0.14, 0.06, 0.56)
                + 0.088 * pulse(0.9, 1.125, 1.25)
        );
        Self {
            dip: (0.039 * gather + 0.049 * land) * bend,
            pitch,
            nod,
            lead: pulse(0., 0.34, 0.86) * weight,
            trail: pulse(0.095, 0.52, 1.) * weight,
        }
    }

    /// A four-legged animal brings its front paws up and down first.
    /// A two-footed jumper keeps the pair together, with a slight offset
    /// for alternating walkers. In stance both contacts return to rest.
    pub(crate) fn tuck(self, gait: Gait, left: bool, front: bool) -> f32 {
        match gait {
            Gait::Bound if front => self.lead,
            Gait::Bound => self.trail,
            Gait::Step if left => self.lead * 0.74 + self.trail * 0.26,
            Gait::Step | Gait::Hop => 0.5 * (self.lead + self.trail),
            _ => 0.,
        }
    }

    /// Compact figures carry the two ends of a hinge as separate joints.
    /// Leave the foot anchors on the floor during the two compressions.
    pub(crate) fn compact(self, gait: Gait, pose: &mut [Transform]) {
        turn_chest(pose, Quat::from_rotation_x(self.pitch));
        nod(pose, self.nod, 0., -self.pitch * 0.52);
        for joint in [BODY, HEAD, LEFT, RIGHT, LEFT_TIP, RIGHT_TIP, CREST, RIGHT_CREST] {
            pose[joint].translation.y -= self.dip;
        }
        for foot in [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND] {
            let left = matches!(foot, LEFT_FOOT | LEFT_HIND);
            let front = matches!(foot, LEFT_FOOT | RIGHT_FOOT);
            let tuck = self.tuck(gait, left, front);
            pose[foot].translation += Vec3::new(0., 0.043, -0.028) * tuck;
            pose[foot].rotation = Quat::from_rotation_x(0.18 * tuck) * pose[foot].rotation;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Gait, HopPose};

    #[test]
    fn compression_and_airborne_paws_follow_the_sprite_beats() {
        let sample = |phase| HopPose::sample(phase, Gait::Bound, 0.);
        for t in [-0.25, -0.10, 0., 1., 1.075, 1.25] {
            for front in [false, true] {
                assert_eq!(sample(t).tuck(Gait::Bound, true, front), 0.);
            }
        }
        for t in [-0.25, 1.25] {
            let pose = sample(t);
            assert_eq!((pose.dip, pose.pitch, pose.nod), (0., 0., 0.));
        }
        assert!(sample(-0.1).dip > 0.03 && sample(1.08).dip > 0.04);
        assert!(sample(0.26).lead > sample(0.26).trail);
        assert!(sample(0.72).lead < sample(0.72).trail);
        assert_eq!(sample(0.4).tuck(Gait::Wing, true, true), 0.);
    }
}
