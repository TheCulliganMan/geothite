//! The shaft, both hands and the seated rider share one sampled stroke.

use crate::human_idle::arm_reach;
use crate::open_people::PersonRig;
use bevy::prelude::{Quat, Transform, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug)]
pub(crate) struct PaddleStroke {
    paddle: Transform,
    shaft: Quat,
    grip_spacing: f32,
    torso: Quat,
    gaze: Quat,
    reach: f32,
    sway: Vec2,
    /// Equilibrium pitch and heel in radians, then the hull's actual
    /// angles after the paddler's changing load has been applied.
    pub(crate) trim: Vec2,
    lift: f32,
}

impl PaddleStroke {
    /// Height of the rider's seat above the water, in character units.
    pub(crate) const BENCH_HEIGHT: f32 = 0.235;
    /// Duration of a step into or out of the boat, in seconds.
    pub(crate) const TRANSFER_TIME: f32 = 0.226;
    pub(crate) const FLOOR_HEIGHT: f32 = 0.048;
    pub(crate) const LENGTH: f32 = 0.96;

    /// Sample a full turn in radians, blending from a quiet hold to a full stroke.
    pub(crate) fn sample(phase: f32, weight: f32) -> Self {
        Self::forward(phase, weight, 0., 0.)
    }

    /// Extra power comes from reaching farther with the shoulders and
    /// loading the blade deeper through the drive. Keep the same grips.
    pub(crate) fn forward(phase: f32, weight: f32, power: f32, turn: f32) -> Self {
        let weight = weight.clamp(0., 1.);
        // Move through the loaded part of the stroke more quickly. Ease out
        // of the water and take the extra time to turn the blade edge-on.
        let (sin, cos) = (phase + 0.17 * (1. - phase.cos())).sin_cos();
        let drive = weight * sin.max(0.).powi(2);
        let recover = weight * sin.min(0.).powi(2);
        let reach = weight * cos;
        let load = power * drive;
        let tilt = 1.03 - 0.24 * weight - 0.16 * drive + 0.23 * recover - 0.019 * load;
        // Trail the resting blade a little aft and present the broad face
        // to the high field camera. Unfeather before the loaded stroke.
        let pitch = 0.34 * (1. - weight) - (0.48 + 0.087 * power) * reach;
        let feather = 0.65 * (1. - weight) + 1.07 * recover;
        let shaft = Quat::from_rotation_z(tilt) * Quat::from_rotation_x(pitch);
        let paddle = Transform::from_xyz(
            0.018 + 0.087 * weight + 0.037 * drive - 0.047 * recover
                - 0.027 * reach.max(0.).powi(2) + 0.009 * load,
            0.58 + 0.124 * weight - 0.05 * drive - 0.093 * recover
                - 0.044 * reach.max(0.).powi(2) - 0.016 * load,
            0.215 + 0.036 * weight - 0.015 * reach,
        )
        .with_rotation(shaft * Quat::from_rotation_y(feather));
        // Wind the shaft-side shoulder forward for the catch. Transfer
        // pressure through the bench, keeping the eyes on the water ahead.
        let lean = 0.072 + 0.066 * weight + (0.113 + 0.042 * power) * reach + 0.078 * load;
        let torso = Quat::from_rotation_z(-0.052 - 0.068 * weight - 0.043 * drive - 0.039 * load)
            * Quat::from_rotation_y(-(0.35 + 0.062 * power) * reach + 0.085 * drive)
            * Quat::from_rotation_x(lean);
        let gaze = Quat::from_rotation_y(0.062 * weight + 0.047 * reach)
            * Quat::from_rotation_x(-0.113 + 0.022 * reach);
        let trim = Vec2::new(0.008 * reach, -0.023 * drive + 0.012 * recover - 0.013 * load);
        let mut stroke = Self {
            paddle,
            shaft,
            grip_spacing: 0.275,
            torso,
            gaze,
            reach,
            sway: Vec2::new(weight * (1. + 0.64 * sin) + 0.31 * reach, weight * sin - 0.34 * reach),
            trim,
            lift: 0.004 * recover - 0.005 * drive - 0.003 * load,
        };
        if drive > 0. && turn != 0. {
            stroke.steer_blade(turn, drive, cos);
        }
        stroke
    }

    /// A sweep turns away from the paddle. To turn toward it, rotate
    /// the working face out and pry at the hip late in the pull. The
    /// upper wrist follows the T-grip while the shaft rolls in the lower
    /// hand. Both strokes ease out before the airborne recovery.
    fn steer_blade(&mut self, turn: f32, drive: f32, reach: f32) {
        let sweep = (-turn).max(0.) * drive;
        let aft = ((0.12 - reach) / 0.58).clamp(0., 1.);
        let pry = turn.max(0.) * drive * aft * aft * (3. - 2. * aft);
        let open = 0.148 * sweep + 0.116 * pry;
        // Lower the grip as the shaft inclines so the blade stays loaded.
        // Rotate about the grip, leaving the shaft's fore-aft travel intact.
        self.paddle.translation += Vec3::new(0.012 * sweep, -0.32 * open, 0.);
        let lean = Quat::from_rotation_z(open);
        self.shaft = lean * self.shaft;
        self.paddle.rotation = lean * self.paddle.rotation * Quat::from_rotation_y(-1.29 * pry);
        self.grip_spacing -= 0.022 * sweep + 0.008 * pry;
        self.torso = Quat::from_rotation_z(-0.35 * open)
            * Quat::from_rotation_y(0.14 * pry - 0.12 * reach * sweep)
            * self.torso;
        self.trim.y -= 0.071 * open;
        self.sway.x += 0.52 * sweep + 0.35 * pry;
    }

    /// Rest the shaft across the near rail until the rider can take
    /// its weight. Both the hand targets and the prop use this frame.
    pub(crate) fn pickup(mut self, boarding: Option<f32>) -> Self {
        let Some(t) = boarding else { return self };
        let t = ((t - 0.28) / 0.59).clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        let grip = Vec3::new(-0.167, 0.544, 0.203);
        let start = Quat::from_rotation_z(1.155) * Quat::from_rotation_x(0.069);
        let spin = self.shaft.inverse() * self.paddle.rotation;
        self.paddle.translation = grip.lerp(self.paddle.translation, t);
        self.shaft = start.slerp(self.shaft, t);
        self.paddle.rotation = self.shaft * Quat::from_rotation_y(0.87).slerp(spin, t);
        self
    }

    /// Roll across the keel, pitch about the waterline below the bench.
    pub(crate) fn hull_rotation(self) -> Quat {
        Quat::from_rotation_z(self.trim.y) * Quat::from_rotation_x(self.trim.x)
    }

    /// Rock the rider and boat together about the waterline, below the bench.
    pub(crate) fn float_rider(self, root: &mut Transform, scale: f32) {
        let rock = self.hull_rotation();
        let offset = (rock * Vec3::Y - Vec3::Y) * Self::BENCH_HEIGHT;
        root.translation += root.rotation * (offset + Vec3::Y * self.lift) * scale;
        root.rotation *= rock;
    }

    /// Sweep a wider arc when pivoting from rest. Slide the lower hand
    /// toward the grip, wind the chest and let the shaft swing around the
    /// upper hand. Reversing the reach uses the back face of the blade.
    pub(crate) fn sweep(mut self, reach: f32, weight: f32) -> Self {
        let load = 1. - reach * reach;
        let shaft = Quat::from_rotation_z(0.90 - 0.038 * load)
            * Quat::from_rotation_x(-0.56 * reach);
        let grip = Vec3::new(0.112 + 0.018 * load, 0.55 - 0.018 * load, 0.191);
        self.paddle.translation = self.paddle.translation.lerp(grip, weight);
        // Feather around the blended shaft. Interpolating the full blade
        // rotation separately would pull the shaft out of the lower hand.
        let feather = self.shaft.inverse() * self.paddle.rotation;
        self.shaft = self.shaft.slerp(shaft, weight);
        self.paddle.rotation = self.shaft * feather.slerp(Quat::IDENTITY, weight);
        self.grip_spacing -= 0.058 * weight;
        let torso = Quat::from_rotation_z(-0.151)
            * Quat::from_rotation_y(0.12 - 0.36 * reach)
            * Quat::from_rotation_x(0.116 + 0.093 * reach);
        self.torso = self.torso.slerp(torso, weight);
        self.reach += (reach - self.reach) * weight;
        self.sway = self.sway.lerp(Vec2::new(0.74 + 0.52 * load, -reach), weight);
        self.trim = self.trim.lerp(Vec2::new(0., -0.026 * load), weight);
        self.lift += (-0.004 * load - self.lift) * weight;
        self
    }

    /// Look into a turn before the bow catches up. Bank the hull slightly
    /// with speed, without changing either hand's target on the paddle.
    pub(crate) fn steer(mut self, lead: f32, effort: f32) -> Self {
        self.gaze = Quat::from_rotation_y(lead * 0.81) * self.gaze;
        self.trim.y -= 0.037 * lead * effort;
        self.sway.y += lead;
        self
    }

    /// Lag the loose ends behind the shoulder turn. The pack hangs close
    /// to the coat while the loose hair has a longer arc.
    pub(crate) fn follow_through(self) -> (Vec2, Vec2) {
        (self.sway * Vec2::new(0.010, 0.019), self.sway * Vec2::new(0.044, 0.078))
    }

    /// Locate the T-grip above the water, with the blade along local negative Y.
    pub(crate) fn paddle_transform(self) -> Transform {
        self.paddle
    }

    /// Return the waterline along the blade and the tip's immersion.
    /// Include hull motion and the root's clearance above the level plane.
    pub(crate) fn immersion(self, clearance: f32) -> Option<(Vec3, f32)> {
        let rock = self.hull_rotation();
        let top = rock * self.paddle.translation + Vec3::Y * (self.lift + clearance);
        let tip = top + rock * (self.shaft * Vec3::NEG_Y) * Self::LENGTH;
        if tip.y >= 0. {
            return None;
        }
        Some((top.lerp(tip, top.y / (top.y - tip.y)), -tip.y))
    }

    fn wrists(self) -> [(Vec3, Quat); 2] {
        // In bind space X runs along the fingers, Y is the back of the
        // hand and Z points to the thumb. Roll the lower thumb up the
        // shaft while the opposite palm caps the T-grip from above.
        let grip = self.paddle.translation - Vec3::Y * Self::BENCH_HEIGHT;
        let lower = self.shaft * Quat::from_rotation_z(-FRAC_PI_2);
        let upper = self.paddle.rotation;
        [
            (
                grip - self.shaft * Vec3::Y * self.grip_spacing + lower * Vec3::new(0., 0.030, -0.021),
                lower * Quat::from_rotation_y(-FRAC_PI_2),
            ),
            (
                grip + upper * Vec3::new(0., 0.034, -0.027),
                upper * Quat::from_rotation_y(FRAC_PI_2),
            ),
        ]
    }

    /// Brace the leading foot against the next rib with the other foot
    /// under the knee. Fishing from the same seat uses the same stance.
    pub(crate) fn seat_rider(rig: &PersonRig, pose: &mut [Transform], scale: Vec3) {
        let height = Self::BENCH_HEIGHT - Self::FLOOR_HEIGHT;
        super::seat_legs(rig, pose, scale, height, [0.093, 0.038]);
    }

    /// Fit an idle skin to the bench and grips without changing bone lengths.
    ///
    /// # Panics
    ///
    /// Panics if the pose does not match the supplied trainer rig or the rig
    /// lacks the required arm, wrist or leg hierarchy.
    pub(crate) fn pose(self, rig: &PersonRig, pose: &mut [Transform], scale: Vec3) {
        Self::seat_rider(rig, pose, scale);
        // The hips ride the bench. Let the lower back absorb some of
        // the tilt and keep the eyes level before fitting the hands.
        let upright = self.hull_rotation().inverse();
        let torso = Quat::IDENTITY.slerp(upright, 0.36) * self.torso;
        super::bend_spine(rig, pose, torso, 0.29);
        super::rotate_world(
            rig,
            pose,
            rig.skin_nodes[rig.head_joint],
            Quat::IDENTITY.slerp(upright, 0.86) * self.gaze * torso.inverse(),
        );
        let poles = [Vec3::new(0.7, -0.32, -1.), Vec3::new(-1.15, -0.94, 1.07)];
        let chains = rig.arm_chains();
        let angles = [-0.12 * self.reach, 0.22 + 0.28 * self.reach];
        arm_reach::shoulders(rig, pose, chains, angles);
        let arms = chains.into_iter().zip(self.wrists()).zip(poles);
        for ((chain, (target, hand)), pole) in arms {
            arm_reach::place_wrist(rig, pose, chain, target / scale + Vec3::Y * rig.floor, pole);
            let wrist = chain[2];
            let rotation = |nodes: &[Transform]| {
                super::joint_world(rig, nodes, wrist).to_scale_rotation_translation().1
            };
            let delta = hand * rotation(&rig.nodes) * rotation(pose).inverse();
            super::rotate_world(rig, pose, wrist, delta);
        }
        super::steering_arm_roll::align(rig, pose, 1.);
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
    fn loaded_turns_have_different_blade_paths_and_a_shared_recovery() {
        let stroke = |phase, turn| PaddleStroke::forward(phase, 1., 0., turn);
        let tip = |p: PaddleStroke| {
            p.paddle_transform().transform_point(Vec3::NEG_Y * PaddleStroke::LENGTH)
        };
        let catch = stroke(1.2, 0.);
        let wide = stroke(1.2, -1.);
        assert!(tip(wide).x > tip(catch).x + 0.075);
        assert!(wide.immersion(0.).is_some());
        assert_eq!(tip(stroke(1.2, 1.)), tip(catch));
        let exit = stroke(1.82, 1.);
        let regular = stroke(1.82, 0.);
        assert!(exit.immersion(0.).is_some());
        assert!(tip(exit).x > tip(regular).x + 0.04);
        let blade = exit.shaft.inverse() * exit.paddle.rotation;
        assert!((blade * Vec3::NEG_Z).x > 0.6, "working face turns outward");
        for turn in [-1., 1.] {
            assert_eq!(tip(stroke(4.9, turn)), tip(stroke(4.9, 0.)));
        }
    }

    #[test]
    fn canoe_paddle_clears_the_rail_and_only_drives_aft_underwater() {
        let tip = |phase, weight| {
            PaddleStroke::sample(phase, weight)
                .paddle_transform()
                .transform_point(Vec3::NEG_Y * PaddleStroke::LENGTH)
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
