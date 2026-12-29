//! The shaft, both hands and the seated rider share one sampled stroke.

use crate::open_people::PersonRig;
use bevy::prelude::{Quat, Transform, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, Debug)]
pub(crate) struct PaddleStroke {
    paddle: Transform,
    shaft: Quat,
    torso: Quat,
}

impl PaddleStroke {
    /// Height of the rider's seat above the water, in character units.
    pub(crate) const BENCH_HEIGHT: f32 = 0.235;

    /// Sample a full turn in radians, blending from a quiet hold to a full stroke.
    pub(crate) fn sample(phase: f32, weight: f32) -> Self {
        let weight = weight.clamp(0., 1.);
        let (sin, cos) = phase.sin_cos();
        let drive = weight * sin;
        let reach = weight * cos;
        // The blade sweeps aft while immersed. On recovery, bring it out
        // sideways and turn its narrow edge forward before the next catch.
        let tilt = 1.03 - 0.19 * weight - 0.10 * drive;
        let pitch = 0.16 * (1. - weight) - 0.46 * reach;
        let feather = 0.20 * (1. - weight) + 0.86 * drive.min(0.).powi(2);
        let shaft = Quat::from_rotation_z(tilt) * Quat::from_rotation_x(pitch);
        let paddle = Transform::from_xyz(
            0.020 + 0.056 * weight + 0.029 * drive,
            0.620 + 0.030 * weight - 0.024 * drive,
            0.198 - 0.026 * reach,
        )
        .with_rotation(shaft * Quat::from_rotation_y(feather));
        let torso = Quat::from_rotation_z(-0.12)
            * Quat::from_rotation_y(-0.32 * reach)
            * Quat::from_rotation_x(0.20 + 0.12 * reach);
        Self {
            paddle,
            shaft,
            torso,
        }
    }

    /// Locate the T-grip above the water, with the blade along local negative Y.
    pub(crate) fn paddle_transform(self) -> Transform {
        self.paddle
    }

    fn wrists(self) -> [(Vec3, Quat); 2] {
        // Fit the supplied hands' finger pads to the grip, as on the bike.
        // The shaft turns in the lower hand while the top hand feathers it.
        let wrist = Vec3::new(0., 0.0165, -0.0535);
        let grip = self.paddle.translation - Vec3::Y * Self::BENCH_HEIGHT;
        let lower = self.shaft * Quat::from_rotation_z(FRAC_PI_2);
        let upper = self.paddle.rotation;
        let curl = Quat::from_rotation_x(1.05);
        [
            (
                grip - self.shaft * Vec3::Y * 0.24 + lower * wrist,
                lower * curl,
            ),
            (
                grip + upper * wrist,
                upper * curl * Quat::from_rotation_y(PI),
            ),
        ]
    }

    /// Fit an idle skin to the bench and grips without changing bone lengths.
    ///
    /// # Panics
    ///
    /// Panics if the pose does not match the supplied trainer rig or the rig
    /// lacks the required arm, wrist or leg hierarchy.
    pub(crate) fn pose(self, rig: &PersonRig, pose: &mut [Transform], scale: Vec3) {
        super::seat_legs(rig, pose, scale, Self::BENCH_HEIGHT);
        super::rotate_world(rig, pose, rig.skin_nodes[rig.chest_joint], self.torso);
        super::rotate_world(
            rig,
            pose,
            rig.skin_nodes[rig.head_joint],
            self.torso.inverse(),
        );
        fit_grips(rig, pose, scale, self.wrists());
    }
}

/// Place both hands on a rigid prop without stretching either forearm.
/// Targets use the same actor units as the hull, paddle and fishing rod.
pub(crate) fn fit_grips(
    rig: &PersonRig,
    pose: &mut [Transform],
    scale: Vec3,
    contacts: [(Vec3, Quat); 2],
) {
    for (side, (target, rotation)) in contacts.into_iter().enumerate() {
        let wrist = super::wrist_node(rig, side);
        let lower = rig.parents[wrist].expect("gripping wrist requires a forearm");
        let upper = rig.parents[lower].expect("gripping forearm requires an upper arm");
        if side == 1 {
            // Lead the cross-body elbow forward so it clears the chest.
            super::rotate_world(rig, pose, upper, Quat::from_rotation_x(-1.62));
        }
        super::solve_limb(
            rig,
            pose,
            upper,
            lower,
            wrist,
            target / scale + Vec3::Y * rig.floor,
        );
        let current = super::joint_world(rig, pose, wrist)
            .to_scale_rotation_translation()
            .1;
        super::rotate_world(rig, pose, wrist, rotation * current.inverse());
    }
    for &finger in &rig.finger_nodes {
        pose[finger].rotation = rig.nodes[finger]
            .rotation
            .slerp(pose[finger].rotation, 0.55)
            .normalize();
    }
    super::steering_arm_roll::align(rig, pose, 1.);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bicycle;
    use std::f32::consts::TAU;

    #[test]
    fn canoe_paddle_clears_the_rail_and_only_drives_aft_underwater() {
        let tip = |phase, weight| {
            PaddleStroke::sample(phase, weight)
                .paddle_transform()
                .transform_point(Vec3::NEG_Y * 0.96)
        };
        assert!(tip(FRAC_PI_2, 1.).y < -0.07);
        assert!(tip(3. * FRAC_PI_2, 1.).y > 0.09);
        for i in 0..128 {
            let phase = TAU * i as f32 / 128.;
            assert_eq!(tip(phase, 0.), tip(0., 0.));
            for weight in [0., 0.25, 0.5, 0.75, 1.] {
                let grip = PaddleStroke::sample(phase, weight)
                    .paddle_transform()
                    .translation;
                let blade = tip(phase, weight);
                let rail = grip.lerp(blade, (grip.y - 0.30) / (grip.y - blade.y));
                assert!(rail.x > 0.38, "shaft hits the gunwale at {rail:?}");
                if blade.y < 0. {
                    assert!(tip(phase + 0.01, weight).z < blade.z);
                }
            }
        }
    }

    #[test]
    #[ignore = "requires supplied rider rigs in CRYSTAL_OPEN_MODEL_ROOT"]
    fn canoe_riders_keep_both_grips_and_their_feet_inside_the_hull() {
        for (name, width) in [("human-male", 1.), ("human-female", 0.94)] {
            let rig = crate::open_people::get(name).expect("supplied trainer rig");
            let scale = Vec3::new(width, 1., 1.) * (1.20 / rig.height);
            let mut pose = rig.nodes.clone();
            for i in 0..32 {
                let t = i as f32 / 32.;
                for weight in [0., 0.5, 1.] {
                    rig.sample("Idle", t * rig.duration("Idle"), &mut pose);
                    let stroke = PaddleStroke::sample(TAU * t, weight);
                    stroke.pose(rig, &mut pose, scale);
                    let point = |node| {
                        (bicycle::joint_world(rig, &pose, node).transform_point3(Vec3::ZERO)
                            - Vec3::Y * rig.floor)
                            * scale
                    };
                    for (side, (target, _)) in stroke.wrists().into_iter().enumerate() {
                        let wrist = point(bicycle::wrist_node(rig, side));
                        assert!(
                            wrist.distance(target) < 0.005,
                            "{name} lost grip at {t}: {wrist:?} vs {target:?}"
                        );
                        let ankle = point(bicycle::foot_node(rig, side));
                        assert!(ankle.x.abs() < 0.18 && ankle.z > 0.1 && ankle.y < 0.);
                    }
                }
            }
        }
    }
}
