//! Minnesota field motion layers over the baked idle. Distance drives the
//! contacts and strokes. Airborne lift follows the sampled wingbeat.

use std::f32::consts::{PI, TAU};

#[path = "regional_hop.rs"]
mod hop;

pub(crate) use hop::HopPose;

use bevy::prelude::{Quat, Transform, Vec2, Vec3};

use super::{
    BODY, BRUSH, CREST, Gait, HEAD, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP, RIGHT, RIGHT_CREST,
    RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP, smooth,
};

/// Alternating supports under a turning trunk. The front and opposite
/// hind paw lift together. Left and right stay on their own sides even
/// on a long, narrow animal with both feet close to the center line.
#[derive(Clone, Copy, Default)]
pub(crate) struct PawSteps(pub(crate) [Vec2; 2]);

impl PawSteps {
    pub(crate) fn foot(self, gait: Gait, bind: Vec3) -> (Quat, Vec3) {
        let hind = gait == Gait::Bound && bind.z < 0.;
        let step = self.0[usize::from((bind.x < 0.) ^ hind)];
        if step == Vec2::ZERO {
            return (Quat::IDENTITY, Vec3::ZERO);
        }
        let limit = (0.8 * bind.x.abs()).atan2(bind.z.abs()).min(0.52);
        let yaw = Quat::from_rotation_y(step.x.clamp(-limit, limit));
        (yaw, Vec3::Y * step.y)
    }

    pub(crate) fn compact(
        self,
        gait: Gait,
        rig: &crate::species_rig::SpeciesRig,
        pose: &mut [Transform],
    ) {
        if self.0 == [Vec2::ZERO; 2] {
            return;
        }
        for joint in [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND] {
            let (yaw, lift) = self.foot(gait, rig.joints[joint].bind.translation);
            let foot = &mut pose[joint];
            foot.translation = yaw * foot.translation + lift;
            foot.rotation = yaw * foot.rotation;
        }
    }
}

/// Let the gaze reach a corner first. Preserve all four foot contacts.
pub(crate) fn look_into_turn(pose: &mut [Transform], lead: f32, stride: f32) {
    super::expression::look_into_turn(pose, lead);
    let bank = -lead * stride * 0.13;
    let turn = Quat::from_rotation_y(lead * 0.17) * Quat::from_rotation_z(bank);
    turn_chest(pose, turn);
    // Pivot the gaze at the neck. Turning a long muzzle around the world
    // origin would pull it off the shoulder on a sharp corner.
    turn_head(
        pose,
        Quat::from_rotation_y(lead * 0.67) * turn.conjugate(),
        Quat::from_rotation_y(-lead * 0.13) * Quat::from_rotation_z(-bank * 0.33),
    );
}

/// Rotate the downstream point around the moving joint. The final bend is
/// local to the tip, so a turn or a stroke never detaches it at the wrist.
fn carry(pose: &mut [Transform], parent: usize, child: usize, rotation: Quat, bend: Quat) {
    let pivot = pose[parent].translation;
    let tip = &mut pose[child];
    tip.translation = pivot + rotation * (tip.translation - pivot);
    tip.rotation = rotation * tip.rotation * bend;
}

fn swing(pose: &mut [Transform], arm: usize, tip: usize, rotation: Quat, bend: Quat) {
    carry(pose, arm, tip, rotation, bend);
    pose[arm].rotation = rotation * pose[arm].rotation;
}

/// The rendered palette is flat. Carry both ends of every hinge through
/// the chest rotation before adding the local neck and wrist movements.
/// Leave ground contacts independent of the spine.
fn turn_chest(pose: &mut [Transform], rotation: Quat) {
    for joint in [HEAD, CREST, RIGHT_CREST, LEFT, LEFT_TIP, RIGHT, RIGHT_TIP] {
        carry(pose, BODY, joint, rotation, Quat::IDENTITY);
    }
    pose[BODY].rotation = rotation * pose[BODY].rotation;
}

pub(crate) fn turn_head(pose: &mut [Transform], rotation: Quat, follow: Quat) {
    for tuft in [CREST, RIGHT_CREST] {
        carry(pose, HEAD, tuft, rotation, follow);
    }
    pose[HEAD].rotation = rotation * pose[HEAD].rotation;
}

fn nod(pose: &mut [Transform], pitch: f32, yaw: f32, follow: f32) {
    turn_head(
        pose,
        Quat::from_rotation_x(pitch) * Quat::from_rotation_y(yaw),
        Quat::from_rotation_x(follow),
    );
}

// With the feet clear of the ground, the same bank carries both ends of
// every joint, including the tucked legs. Keep the support root steady.
fn bank(pose: &mut [Transform], rotation: Quat, shift: Vec3) {
    turn_chest(pose, rotation);
    for joint in [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND] {
        carry(pose, BODY, joint, rotation, Quat::IDENTITY);
    }
    for joint in &mut pose[BODY..=RIGHT_HIND] {
        joint.translation += shift;
    }
}

/// Keep both ends of each wing together as the body banks under the head.
pub(crate) fn bank_in_turn(pose: &mut [Transform], chest: Quat, level: Quat) {
    bank(pose, chest, Vec3::ZERO);
    turn_head(pose, level, Quat::IDENTITY);
}

/// Contact runs backwards at ground speed. A cycloid recovers the foot with
/// matching velocity at both ends and zero vertical speed at touchdown.
fn step(foot: &mut Transform, t: f32, contact: f32, cycle: f32, height: f32) -> Vec3 {
    let swing = ((t - contact) / (1. - contact)).max(0.);
    let roll = (TAU * swing).sin();
    let recover = swing - roll / TAU;
    let offset = Vec3::new(
        0.,
        height * (PI * swing).sin().powi(2),
        cycle * (0.5 * contact - t + recover),
    );
    // Lead with the heel as the paw leaves the floor, then raise the toes
    // on the way down. Both angular speed and pitch vanish during stance.
    foot.rotation *= Quat::from_rotation_x(0.85 * offset.y * roll);
    foot.translation += offset;
    offset
}

fn stride(mode: Gait, cycle: f32, phase: f32, weight: f32, pose: &mut [Transform]) {
    let (contact, lift, offset) = match mode {
        Gait::Bound => (0.40, 0.128, 0.5),
        Gait::Hop => (0.33, 0.175, 0.),
        _ => (0.56, 0.103, 0.5),
    };
    let t = (phase / TAU).rem_euclid(1.);
    let mut plant = |index: usize, delay: f32| {
        step(
            &mut pose[index],
            (t + delay).fract(),
            contact,
            cycle * weight,
            lift * weight,
        )
    };
    let left = plant(LEFT_FOOT, 0.);
    let right = plant(RIGHT_FOOT, offset);
    // A trot pushes off from diagonal pairs with the rear paw just ahead
    // of the opposite forepaw. Slower walkers use four distinct footfalls.
    // The rear pair carries no vertex weight on two-legged models.
    let hind = match mode {
        Gait::Bound => 0.54,
        Gait::Hop => 0.,
        _ => 0.25,
    };
    plant(LEFT_HIND, hind);
    plant(RIGHT_HIND, (hind + offset).fract());
    let (wave, lead) = phase.sin_cos();
    let (balance, bounce, pitch, yaw, reach) = match mode {
        Gait::Hop => {
            // Land with both feet together. Fold over the toes, then unfold
            // into a single arc with the petal tips trailing the ascent.
            let load = (PI * (t / contact).min(1.)).sin().powi(2) * weight;
            // Weight the pitch by airborne height. The tips then settle
            // with zero angular speed at takeoff and at ground contact.
            let air = ((t - contact) / (1. - contact)).max(0.);
            let spring = 1.54 * (TAU * air).sin() * (left.y / lift);
            (
                0.,
                left.y - 0.065 * load,
                0.15 * (load - spring),
                0.,
                0.28 * spring,
            )
        }
        Gait::Bound => {
            // Compression peaks over the planted diagonal. Both pairs
            // briefly clear the ground between contacts at t=.43 and .93.
            let (flex, suspension) = (2. * phase + TAU * 0.14).sin_cos();
            (
                -0.021 * wave * weight,
                (0.021 + 0.044 * suspension) * weight,
                0.076 * flex * weight,
                0.075 * lead * weight,
                -0.056 * flex * weight,
            )
        }
        _ => (
            -0.054 * wave * weight,
            0.50 * (left.y + right.y),
            0.041 * (2. * phase).sin() * weight,
            // The advancing foot brings the opposite shoulder forward.
            // Match the actual contact and swing arcs, including double support.
            0.30 * (right.z - left.z) / cycle,
            0.,
        ),
    };
    for joint in [
        BODY,
        HEAD,
        LEFT,
        RIGHT,
        CREST,
        RIGHT_CREST,
        LEFT_TIP,
        RIGHT_TIP,
    ] {
        pose[joint].translation += Vec3::new(balance, bounce, 0.);
    }
    if mode == Gait::Hop {
        pose[BODY].rotation *= Quat::from_rotation_x(pitch);
        nod(pose, -0.54 * pitch, 0., 0.13 * wave * weight);
    } else {
        let height = pose[HEAD].translation.y;
        turn_chest(
            pose,
            Quat::from_rotation_y(yaw)
                * Quat::from_rotation_z(0.72 * balance)
                * Quat::from_rotation_x(pitch),
        );
        // Absorb part of the vertical impulse in the neck. The head follows
        // the shoulders a little later, with a smaller arc and a level gaze.
        let follow = if mode == Gait::Bound {
            (0.021 + 0.027 * (2. * phase + 0.35).cos()) * weight
        } else {
            (0.022 - 0.016 * (2. * phase - 0.84).cos()) * weight
        };
        let correction = follow - bounce + 0.65 * (height - pose[HEAD].translation.y);
        for joint in [HEAD, CREST, RIGHT_CREST] {
            pose[joint].translation.y += correction;
        }
        nod(pose, -0.83 * pitch, -0.76 * yaw, 0.11 * wave * weight);
    }
    for (arm, tip, side, foot) in [(LEFT, LEFT_TIP, -1., left), (RIGHT, RIGHT_TIP, 1., right)] {
        let (stroke, bend) = if mode == Gait::Step {
            // A hanging arm swings back as the same-side foot reaches
            // forward. The wrist keeps moving as the shoulder reverses.
            // Ease a lowered idle paddle back to neutral as travel takes
            // over, so an independent backswing cannot drive it underground.
            let dip = -(pose[arm].rotation * Vec3::Z).y;
            let recover = dip * smooth(dip / 0.23) * weight;
            (
                0.92 * foot.z / cycle - recover,
                Quat::from_rotation_x(-side * 0.10 * wave * weight),
            )
        } else {
            (reach, Quat::from_rotation_z(-side * pitch))
        };
        swing(pose, arm, tip, Quat::from_rotation_x(stroke), bend);
    }
}

/// Time the extra lift and wrist flexion to the real shoulder motion.
/// Birds, bats and insects keep their individual cadence and glide rests
/// even as their horizontal speed changes.
fn fly(pose: &mut [Transform], phase: f32, speed: f32) {
    let shoulder = pose[RIGHT].rotation * Vec3::X;
    let wrist = pose[RIGHT].rotation.conjugate() * pose[RIGHT_TIP].rotation;
    let raised = shoulder.y * speed;
    let folded = -(wrist * Vec3::X).y * speed;
    // On the power stroke the wings open, push down and sweep back.
    // The body rises just after the wings pass through horizontal.
    // Long tails move the model origin behind the thorax. Scale the lean
    // to keep the leading feet clear on short-bodied, long-tailed flies.
    let neck = (pose[HEAD].translation.z - pose[BODY].translation.z).max(0.);
    let pitch = (0.155 * speed + 0.055 * raised) / (1. + 1.65 * neck);
    let roll = 0.038 * phase.sin() * speed - 0.95 * pose[BODY].translation.x * speed;
    let sweep = 0.19 * speed + 0.16 * raised - 0.24 * folded;
    for (arm, tip, sign) in [(LEFT, LEFT_TIP, -1.), (RIGHT, RIGHT_TIP, 1.)] {
        swing(
            pose,
            arm,
            tip,
            Quat::from_rotation_y(sign * sweep) * Quat::from_rotation_z(-0.42 * roll),
            Quat::from_rotation_z(sign * 0.23 * raised)
                * Quat::from_rotation_y(-sign * 0.28 * folded),
        );
    }
    // Draw the toes up on an arc, keeping the root of each leg in the body.
    let tuck = Quat::from_rotation_x(0.096 * speed + 0.042 * folded);
    let hip = Vec3::Z * (0.76 * neck);
    let draw = hip - tuck * hip + Vec3::Y * (0.032 * speed);
    for foot in [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND] {
        carry(pose, BODY, foot, tuck, Quat::IDENTITY);
        pose[foot].translation += draw;
    }
    let lift = 0.043 * folded - 0.051 * raised;
    let thrust = 0.062 * folded - 0.036 * raised;
    bank(
        pose,
        Quat::from_rotation_z(roll) * Quat::from_rotation_x(pitch),
        Vec3::new(-0.18 * roll, lift, thrust),
    );
    turn_head(
        pose,
        Quat::from_rotation_x(-0.86 * pitch) * Quat::from_rotation_z(-0.80 * roll),
        Quat::from_rotation_x(-0.093 * speed + 0.16 * folded),
    );
}

fn hover(pose: &mut [Transform], phase: f32, speed: f32) {
    // Roll with the alternating reach of the floating arms. Their tips
    // drift behind the bend, then catch up as the other side reaches.
    let reach = (pose[RIGHT].translation.z - pose[LEFT].translation.z) * speed;
    let sway = (pose[RIGHT].translation.y - pose[LEFT].translation.y) * speed;
    let roll = -0.52 * sway + 0.024 * phase.sin() * speed;
    let pitch = 0.095 * speed + 0.14 * reach;
    for (arm, tip, sign) in [(LEFT, LEFT_TIP, -1.), (RIGHT, RIGHT_TIP, 1.)] {
        swing(
            pose,
            arm,
            tip,
            Quat::from_rotation_y(sign * 0.13 * speed - 0.40 * reach),
            Quat::from_rotation_z(0.69 * sway - sign * 0.37 * reach),
        );
    }
    bank(
        pose,
        Quat::from_rotation_z(roll) * Quat::from_rotation_x(pitch),
        Vec3::new(0.23 * sway, 0.068 * reach, -0.12 * reach),
    );
    turn_head(
        pose,
        Quat::from_rotation_x(-0.78 * pitch) * Quat::from_rotation_z(-0.76 * roll),
        Quat::from_rotation_z(-0.55 * sway),
    );
}

/// Slow at the ends of a sweep, then accelerate through the water.
/// Each half-cycle still covers the same distance on the field.
fn stroke(phase: f32, speed: f32) -> (f32, f32) {
    let angle = phase + 0.13 * (2. * phase).sin();
    let (wave, lift) = angle.sin_cos();
    (wave * speed, lift * speed)
}

/// A stroke travels down the spine in quarter-cycle delays. The tail hinge
/// rides the turning body and the fork follows the hinge.
fn fish_stroke(pose: &mut [Transform], wave: f32, lift: f32) {
    swing(
        pose,
        RIGHT,
        RIGHT_TIP,
        Quat::from_rotation_y(-0.29 * lift),
        Quat::from_rotation_y(-0.40 * wave),
    );
    // Both sweeps of the tail drive the trunk. The small counter-roll
    // avoids pitching a rider as the pectoral fins turn edge-on.
    let roll = -0.025 * lift;
    bank(
        pose,
        Quat::from_rotation_y(0.15 * wave) * Quat::from_rotation_z(roll),
        Vec3::new(-0.024 * lift, 0., 0.041 * wave * lift),
    );
    turn_head(
        pose,
        Quat::from_rotation_z(-roll)
            * Quat::from_rotation_y(-0.16 * wave)
            * Quat::from_rotation_x(-0.038 * lift),
        Quat::from_rotation_x(0.11 * lift),
    );
    for (joint, side) in [(LEFT_FOOT, -1.), (RIGHT_FOOT, 1.)] {
        let fin = &mut pose[joint];
        fin.rotation *= Quat::from_rotation_y(0.28 * wave)
            * Quat::from_rotation_z(side * 0.17 * lift)
            * Quat::from_rotation_x(0.21 * side * lift);
        fin.translation.z -= side * 0.056 * wave;
        fin.translation.y += 0.030 * lift;
    }
}

fn slide(pose: &mut [Transform], wave: f32, lag: f32) {
    // The jaw seeks the next bend ahead of the trunk. The opposite
    // curvature reaches the tail last. Leave the belly on the ground.
    turn_chest(pose, Quat::from_rotation_y(0.17 * wave));
    nod(pose, 0.035 * wave, 0.16 * lag - 0.13 * wave, -0.087 * wave);
    swing(
        pose,
        RIGHT,
        RIGHT_TIP,
        Quat::from_rotation_y(-0.28 * lag),
        Quat::from_rotation_y(-0.33 * wave),
    );
    let shift = Vec3::new(-0.036 * lag, 0., 0.052 * lag * wave);
    for joint in [
        BODY,
        HEAD,
        CREST,
        RIGHT_CREST,
        LEFT,
        RIGHT,
        LEFT_TIP,
        RIGHT_TIP,
    ] {
        pose[joint].translation += shift;
    }
}

/// Field phase is distance driven. Keep breathing on its independent clock.
pub(crate) fn travel(mode: Gait, cycle: f32, phase: f32, weight: f32, pose: &mut [Transform]) {
    if matches!(mode, Gait::Wing | Gait::Hover | Gait::Swim) {
        pose[0].translation.y += 0.16;
    }
    let weight = weight.clamp(0., 1.);
    if weight == 0. {
        return;
    }
    match mode {
        Gait::Wing => fly(pose, phase, smooth(weight)),
        Gait::Hover => hover(pose, phase, smooth(weight)),
        Gait::Swim => {
            let (wave, lift) = stroke(phase, smooth(weight));
            fish_stroke(pose, wave, lift);
        }
        Gait::Slide => {
            let (wave, lag) = stroke(phase, smooth(weight));
            slide(pose, wave, lag);
        }
        Gait::Step | Gait::Bound | Gait::Hop => {
            let wave = phase.sin() * weight;
            let lag = phase.cos() * weight;
            stride(mode, cycle, phase, weight, pose);
            // A stride carries the tail past the pelvis, then lifts it clear
            // of the planted rear foot. Retain the underlying idle flick.
            pose[BRUSH].rotation *=
                Quat::from_rotation_y(-0.16 * lag) * Quat::from_rotation_x(0.074 * (weight - wave));
        }
    }
}

/// A swimmer's spine is the rider's support. Limit root pitch and roll while
/// the shoulders, fins and feet describe the larger recovery and power arcs.
pub(crate) fn swim(
    name: &str,
    mode: Gait,
    breath: f32,
    phase: f32,
    weight: f32,
    pose: &mut [Transform],
) {
    let weight = smooth(weight);
    pose[0].translation.y += 0.016 * (breath * TAU * 3.).sin();
    if weight == 0. {
        return;
    }
    let (wave, lift) = stroke(phase, weight);
    if mode == Gait::Swim {
        pose[0].rotation =
            Quat::from_rotation_y(0.055 * wave) * Quat::from_rotation_z(0.043 * lift);
        fish_stroke(pose, wave, lift);
        return;
    }
    let together = matches!(
        name,
        "chorip" | "choirbog" | "hissip" | "crosspout" | "contrakett" | "mudnip" | "bankmaw"
    );
    let paddle = matches!(name, "birchit" | "portabeau" | "voyagear");
    if paddle {
        pose[BRUSH].rotation *=
            Quat::from_rotation_x(0.26 * lift) * Quat::from_rotation_y(-0.13 * wave);
    }
    for (arm, tip, foot, hind, sign) in [
        (LEFT, LEFT_TIP, LEFT_FOOT, LEFT_HIND, 1.),
        (RIGHT, RIGHT_TIP, RIGHT_FOOT, RIGHT_HIND, -1.),
    ] {
        let side = if together { 1. } else { sign };
        let pull = side * wave;
        let recover = side * lift;
        let reach = if paddle { 0.132 } else { 0.110 };
        let sweep = if together { 0.30 } else { 0.17 };
        let rotation =
            Quat::from_rotation_x(0.38 * pull) * Quat::from_rotation_z(-sign * sweep * recover);
        swing(
            pose,
            arm,
            tip,
            rotation,
            Quat::from_rotation_y(sign * 0.22 * pull) * Quat::from_rotation_x(-0.23 * recover),
        );
        for joint in [arm, tip] {
            pose[joint].translation +=
                Vec3::new(-sign * 0.038 * pull, 0.056 * pull, reach * recover);
        }
        pose[foot].translation.z -= 0.122 * pull;
        pose[foot].translation.x += sign * 0.064 * recover;
        pose[foot].rotation *= Quat::from_rotation_x(-0.17 * recover);
        // Oppose the rear kick to the shoulder pull. The feet turn edge-on
        // during recovery without pitching the rider's support surface.
        pose[hind].translation += Vec3::new(
            -sign * 0.08 * recover,
            -0.046 * recover,
            0.14 * pull - 0.038 * recover,
        );
        pose[hind].rotation *=
            Quat::from_rotation_y(sign * 0.30 * recover) * Quat::from_rotation_x(0.14 * pull);
    }
    // Extend both shoulders together for a breaststroke. Alternating
    // swimmers rotate into each reach and advance twice per full cycle.
    let (yaw, roll, pitch, thrust) = if together {
        (0., 0., 0.052 * lift, -0.014 * lift)
    } else {
        let yaw = if paddle { 0.17 } else { 0.095 };
        (yaw * lift, -0.043 * wave, 0.027 * lift, 0.036 * wave * lift)
    };
    bank(
        pose,
        Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll) * Quat::from_rotation_x(pitch),
        Vec3::new(0.11 * yaw, 0.006 * wave, thrust),
    );
    turn_head(
        pose,
        Quat::from_rotation_x(-0.86 * pitch)
            * Quat::from_rotation_z(-0.82 * roll)
            * Quat::from_rotation_y(-0.79 * yaw),
        Quat::from_rotation_x(0.11 * lift),
    );
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use bevy::prelude::{Mat4, Transform, Vec3};

    use super::super::tests as fixtures;
    use super::super::{
        BODY, HEAD, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP, RIGHT, RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP,
    };
    use crate::species_rig::{Clip, SpeciesRig};

    fn assert_hinges(rig: &SpeciesRig, matrices: &[Mat4], pairs: &[(usize, usize)]) {
        for &(parent, child) in pairs {
            let pivot = rig.joints[child].bind.translation;
            let base = matrices[parent].transform_point3(pivot);
            let tip = matrices[child].transform_point3(pivot);
            assert!(
                base.distance(tip) < 0.0001,
                "detached joint {}",
                rig.joints[child].name
            );
        }
    }

    #[test]
    fn flight_lift_follows_the_authored_downstroke_at_fixed_field_phase() {
        for name in ["silohawk", "hushbat", "rustlebee"] {
            let rig = fixtures::fixture(name);
            let mut idle = vec![Transform::IDENTITY; rig.joints.len()];
            let mut moving = idle.clone();
            let mut low = 0.0_f32;
            let mut high = 0.0_f32;
            for tick in 0..128 {
                let time = rig.clip(Clip::Idle).duration * tick as f32 / 128.;
                rig.sample_locomotion(time, 0.3, 0., &mut idle);
                rig.sample_locomotion(time, 0.3, 1., &mut moving);
                let wing = (idle[RIGHT].rotation * Vec3::X).y;
                let lift = moving[BODY].translation.y - idle[BODY].translation.y;
                if wing > 0.24 {
                    low = low.min(lift);
                } else if wing < -0.24 {
                    high = high.max(lift);
                }
            }
            assert!(low < -0.003 && high > 0.024, "{name} lift {low}..{high}");
        }
    }

    #[test]
    fn long_tailed_fliers_keep_their_forward_feet_above_ground() {
        for name in ["mayquip", "hatchrush", "rimefoil"] {
            let rig = fixtures::fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut matrices = vec![Mat4::IDENTITY; pose.len()];
            let toes: Vec<_> = rig
                .neutral
                .positions
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let joint = usize::from(rig.joint_indices[i][0]);
                    (p[1] < 0.07 && matches!(joint, LEFT_FOOT | RIGHT_FOOT)).then_some(i)
                })
                .collect();
            assert!(!toes.is_empty());
            for tick in 0..128 {
                let t = tick as f32 / 128.;
                rig.sample_locomotion(
                    t * rig.clip(Clip::Idle).duration,
                    TAU * (t + 0.22),
                    1.,
                    &mut pose,
                );
                rig.skin_matrices_into(&pose, &mut matrices)
                    .expect("flight pose");
                for &i in &toes {
                    assert!(
                        rig.skin_point(i, &matrices).y > 0.,
                        "{name} dragged a toe at {t}"
                    );
                }
            }
        }
    }

    #[test]
    fn banks_and_cornering_carry_the_neck_shoulders_and_tail() {
        for name in ["silohawk", "kettlurk", "castanake", "musketunge"] {
            let rig = fixtures::fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut matrices = vec![Mat4::IDENTITY; pose.len()];
            for tick in 0..32 {
                let phase = TAU * tick as f32 / 32.;
                rig.sample_locomotion(0., phase, 1., &mut pose);
                super::look_into_turn(&mut pose, 0.5 * phase.sin(), 1.);
                rig.skin_matrices_into(&pose, &mut matrices)
                    .expect("banked pose");
                assert_hinges(
                    &rig,
                    &matrices,
                    &[
                        (BODY, HEAD),
                        (BODY, LEFT),
                        (BODY, RIGHT),
                        (LEFT, LEFT_TIP),
                        (RIGHT, RIGHT_TIP),
                    ],
                );
            }
        }
    }

    #[test]
    fn sliding_bend_reaches_the_head_trunk_and_tail_in_sequence() {
        let rig = fixtures::fixture("castanake");
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for (tick, (parent, joint)) in [(BODY, HEAD), (0, BODY), (BODY, RIGHT), (RIGHT, RIGHT_TIP)]
            .into_iter()
            .enumerate()
        {
            rig.sample_locomotion(0., 0.25 * TAU * tick as f32, 1., &mut pose);
            let bend = pose[parent].rotation.conjugate() * pose[joint].rotation;
            assert!((bend * Vec3::Z).x > 0.14, "missing bend at joint {joint}");
            assert_eq!(
                pose[BODY].translation.y,
                rig.joints[BODY].bind.translation.y
            );
        }
    }

    #[test]
    fn swim_support_stays_level_while_each_pull_drives_the_chest() {
        for (name, pulls) in [("contrakett", 1), ("voyagear", 2), ("musketunge", 2)] {
            let rig = fixtures::fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut count = 0;
            let mut forward = false;
            for tick in 0..64 {
                rig.sample_swimming(0., TAU * tick as f32 / 64., 1., &mut pose);
                let z = pose[BODY].translation.z - rig.joints[BODY].bind.translation.z;
                if z > 0.01 && !forward {
                    forward = true;
                    count += 1;
                } else if z < -0.01 {
                    forward = false;
                }
                assert!((pose[0].rotation * Vec3::Y).y > 0.999);
                assert!(
                    (pose[BODY].translation.y - rig.joints[BODY].bind.translation.y).abs() < 0.01
                );
            }
            assert_eq!(count, pulls, "{name} power strokes");
        }
    }

    #[test]
    fn strokes_ease_in_and_out_at_both_speed_limits() {
        for name in [
            "silohawk",
            "kettlurk",
            "castanake",
            "musketunge",
            "voyagear",
        ] {
            let rig = fixtures::fixture(name);
            let mut edge = vec![Transform::IDENTITY; rig.joints.len()];
            let mut near = edge.clone();
            for (limit, weight) in [(0., 0.001), (1., 0.999)] {
                let sample = if matches!(name, "voyagear" | "musketunge") {
                    SpeciesRig::sample_swimming
                } else {
                    SpeciesRig::sample_locomotion
                };
                sample(&rig, 0.57, 1.09, limit, &mut edge);
                sample(&rig, 0.57, 1.09, weight, &mut near);
                for (a, b) in edge.iter().zip(&near) {
                    assert!(a.translation.abs_diff_eq(b.translation, 0.00001), "{name}");
                    assert!(a.rotation.abs_diff_eq(b.rotation, 0.00001), "{name}");
                }
            }
        }
    }

    #[test]
    fn a_low_paddle_clears_the_ground_at_independent_stride_and_idle_phases() {
        let rig = fixtures::fixture("riffbit");
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut matrices = vec![Mat4::IDENTITY; pose.len()];
        let paddle: Vec<_> = rig
            .joint_indices
            .iter()
            .enumerate()
            .filter_map(|(i, joints)| (usize::from(joints[0]) == LEFT).then_some(i))
            .collect();
        assert!(!paddle.is_empty());
        for phase in [0.31, 0.35, 0.38, 0.42] {
            let time = phase * rig.clip(crate::species_rig::Clip::Idle).duration;
            for step in 0..32 {
                let angle = TAU * step as f32 / 32.;
                for speed in [0.25, 0.5, 0.75, 1.] {
                    rig.sample_locomotion(time, angle, speed, &mut pose);
                    rig.skin_matrices_into(&pose, &mut matrices)
                        .expect("walking pose");
                    for &v in &paddle {
                        assert!(
                            rig.skin_point(v, &matrices).y >= -0.00001,
                            "{phase} {step} {speed}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn walking_shoulders_counter_the_feet_and_wrists_lag_the_swing() {
        let rig = fixtures::fixture("birchit");
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for (t, side) in [(0., 1.), (0.5, -1.)] {
            rig.sample_locomotion(0., t * TAU, 1., &mut pose);
            let advance = |i: usize| pose[i].translation.z - rig.joints[i].bind.translation.z;
            assert!(side * advance(LEFT_FOOT) > 0.1);
            assert!(side * advance(LEFT) < -0.01);
            assert!(side * advance(RIGHT) > 0.01);
            rig.sample_locomotion(0., (t + 0.25) * TAU, 1., &mut pose);
            let wrist = pose[LEFT].rotation.conjugate() * pose[LEFT_TIP].rotation;
            assert!(side * (wrist * Vec3::Y).z > 0.08);
        }
    }

    #[test]
    fn gaze_absorbs_footfalls_while_shoulders_follow_the_chest() {
        for name in ["birchit", "kindlit"] {
            let rig = fixtures::fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
            let mut heights = [(f32::INFINITY, f32::NEG_INFINITY); 2];
            for tick in 0..64 {
                rig.sample_locomotion(0., TAU * tick as f32 / 64., 1., &mut pose);
                for (joint, (low, high)) in [HEAD, BODY].into_iter().zip(&mut heights) {
                    let y = pose[joint].translation.y;
                    *low = low.min(y);
                    *high = high.max(y);
                }
                rig.skin_matrices_into(&pose, &mut matrices)
                    .expect("walking matrices");
                assert_hinges(
                    &rig,
                    &matrices,
                    &[
                        (BODY, LEFT),
                        (BODY, RIGHT),
                        (LEFT, LEFT_TIP),
                        (RIGHT, RIGHT_TIP),
                    ],
                );
            }
            let [head, chest] = heights.map(|(low, high)| high - low);
            assert!(
                head > 0.01 && head < chest,
                "{name} head {head}, chest {chest}"
            );
        }
    }

    #[test]
    fn swimming_wave_travels_from_body_to_tail_without_opening_the_hinges() {
        for name in ["jiglet", "barbelisk", "musketunge"] {
            let rig = fixtures::fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
            for sample in [SpeciesRig::sample_locomotion, SpeciesRig::sample_swimming] {
                for tick in 0..32 {
                    sample(&rig, 0., TAU * tick as f32 / 32., 1., &mut pose);
                    rig.skin_matrices_into(&pose, &mut matrices)
                        .expect("fish matrices");
                    assert_hinges(
                        &rig,
                        &matrices,
                        &[(BODY, HEAD), (BODY, RIGHT), (RIGHT, RIGHT_TIP)],
                    );
                    let body = pose[BODY].rotation;
                    let tail = pose[RIGHT].rotation;
                    let fork = pose[RIGHT_TIP].rotation;
                    match tick {
                        8 => assert!((body * Vec3::Z).x > 0.14),
                        16 => assert!((body.conjugate() * tail * Vec3::Z).x > 0.28),
                        24 => assert!((tail.conjugate() * fork * Vec3::Z).x > 0.38),
                        _ => {}
                    }
                }
            }
        }
    }

    #[test]
    fn diagonal_trot_and_four_beat_walk_pin_their_rear_paws() {
        for (name, contact, hind) in [("kindlit", 0.40, 0.54), ("contrakett", 0.56, 0.25)] {
            let rig = fixtures::fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            for tick in 0..128 {
                let t = tick as f32 / 128.;
                rig.sample_locomotion(0., t * TAU, 1., &mut pose);
                for (joint, delay) in [(LEFT_HIND, hind), (RIGHT_HIND, hind + 0.5)] {
                    let phase = (t + delay).fract();
                    let bind = rig.joints[joint].bind;
                    let offset = pose[joint].translation - bind.translation;
                    if phase <= contact {
                        let expected = rig.walk_cycle * (0.5 * contact - phase);
                        assert!((offset.z - expected).abs() < 0.00001, "{name} slipped");
                        assert!(offset.y.abs() < 0.00001);
                        assert_eq!(pose[joint].rotation, bind.rotation);
                    } else if phase > 0.67 && phase < 0.79 {
                        assert!(offset.y > 0.04, "{name} dragged a hind foot");
                    }
                }
            }
        }
    }

    #[test]
    fn steering_fins_oppose_each_other_and_turtles_kick_with_both_rear_feet() {
        for name in ["musketunge", "contrakett"] {
            let rig = fixtures::fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            rig.sample_swimming(0., 0.25 * TAU, 1., &mut pose);
            let advance = |i: usize| pose[i].translation.z - rig.joints[i].bind.translation.z;
            if name == "musketunge" {
                assert!(advance(LEFT_FOOT) > 0.05 && advance(RIGHT_FOOT) < -0.05);
            } else {
                assert!(advance(LEFT_HIND) > 0.12 && advance(RIGHT_HIND) > 0.12);
                assert!(advance(LEFT_FOOT) < -0.10 && advance(RIGHT_FOOT) < -0.10);
            }
        }
    }
}
