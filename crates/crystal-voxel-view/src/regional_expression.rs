//! Facial acting and tail follow-through in the local space of the head
//! and pelvis. Looking precedes the larger head turn.

use std::f32::consts::TAU;

use bevy::prelude::{Quat, Transform};

use super::{BRUSH, EYE_TRACKS, EYES, JAW, LEFT_BROW, RIGHT_BROW, smooth};
use crate::species_rig::Clip;

fn hold(time: f32, start: f32, rise: f32, stay: f32, fall: f32) -> f32 {
    let elapsed = time - start;
    smooth(elapsed / rise) - smooth((elapsed - rise - stay) / fall)
}

/// Upper bounds on local movement for the animated visibility envelope.
pub(super) fn excursion(joint: usize, radius: f32) -> f32 {
    match joint {
        BRUSH => 0.86 * radius,
        JAW => 0.72 * radius,
        _ => 0.024 + 0.24 * radius,
    }
}

fn acting(cue: Clip, t: f32, pose: &mut [Transform]) {
    let (open, lower, arch, lift, sweep) = match cue {
        Clip::Idle => {
            // Pause the rhythmic swish for a double flick at the head turn.
            let flick = hold(t, 0.18, 0.09, 0.11, 0.21);
            let eyebrow = hold(t, 0.20, 0.055, 0.095, 0.16);
            let wag = (TAU * 2. * t + 0.48 * (TAU * t).sin()).sin();
            let chatter = (TAU * 5. * (t - 0.21)).sin();
            let breath = hold(t, 0.06, 0.17, 0.03, 0.15) + hold(t, 0.64, 0.12, 0.04, 0.13);
            (
                0.20 * breath,
                -0.25 * breath,
                eyebrow,
                0.13 * flick,
                0.19 * wag + 0.26 * flick * chatter,
            )
        }
        Clip::Attack => {
            let tense = hold(t, 0.02, 0.14, 0.17, 0.41);
            let call = hold(t, 0.25, 0.18, 0.09, 0.27);
            let recoil = hold(t, 0.53, 0.18, 0.02, 0.22);
            (
                call,
                tense,
                0.,
                0.26 * tense + 0.05 * recoil,
                -0.34 * tense + 0.35 * recoil,
            )
        }
        Clip::Hit => {
            let pull = hold(t, 0.04, 0.14, 0.03, 0.39);
            let startle = hold(t, 0.37, 0.23, 0.03, 0.34);
            (
                0.48 * pull,
                0.76 * pull - 0.85 * startle,
                0.,
                0.28 * pull,
                0.31 * pull - 0.19 * startle,
            )
        }
    };
    // The tongue and lower lip descend together. The angular movement
    // gets larger towards the snout while the back of the jaw stays fixed.
    pose[JAW].rotation = Quat::from_rotation_x(0.30 * open);
    pose[JAW].scale.y = 1. + 0.32 * open;
    for (index, side) in [(LEFT_BROW, -1.), (RIGHT_BROW, 1.)] {
        let lift_one = if index == LEFT_BROW { arch } else { 0. };
        pose[index].translation.y += 0.017 * (lift_one - lower);
        pose[index].rotation = Quat::from_rotation_z(side * (0.19 * lower - 0.14 * lift_one));
    }
    pose[BRUSH].rotation = Quat::from_rotation_y(sweep) * Quat::from_rotation_x(lift);
}

/// Trade the idle glance for a fixed point inside the bend. Pupil depth
/// encodes the socket size, even on a second face with a different scale.
pub(super) fn look_into_turn(pose: &mut [Transform], lead: f32) {
    let weight = smooth(lead.abs() * 1.9);
    for [lid, pupil, _] in pose[EYES..].as_chunks_mut::<EYE_TRACKS>().0 {
        let target = 0.21 * lead.signum() * pupil.translation.z * lid.scale.y;
        pupil.translation.x += (target - pupil.translation.x) * weight;
    }
}

pub(super) fn sample(cue: Clip, phase: f32, duration: f32, pose: &mut [Transform]) {
    acting(cue, phase, pose);
    let (close, look, lift) = match cue {
        Clip::Idle => {
            let time = phase * duration;
            // Blink during a change of attention, with a quicker close
            // than reopen. Heavier creatures blink once more as they settle.
            let tempo = smooth((duration - 2.7) / 3.4);
            let glance = 0.505 + 0.087 * tempo;
            let blink = hold(
                time,
                duration * glance,
                0.053 + 0.024 * tempo,
                0.034,
                0.095 + 0.048 * tempo,
            );
            let second = if duration >= 4.8 {
                hold(time, duration * 0.115, 0.064, 0.020, 0.093)
            } else {
                0.
            };
            // The eyes pick a target quickly. Ease them back into the
            // sockets as the much slower neck catches up to the gaze.
            let look_at = |start| {
                let elapsed = time - duration * start;
                hold(elapsed, 0., 0.064, 0.09, duration * 0.15)
                    + 0.13 * hold(elapsed, 0.027, 0.038, 0., 0.072)
            };
            let near = look_at(0.210);
            let far = look_at(0.605);
            // A shorter corrective glance keeps the focus on the target
            // as the muzzle continues past it. The second look aims lower.
            let settle =
                hold(phase, 0.33, 0.041, 0.024, 0.11) - hold(phase, 0.74, 0.042, 0.025, 0.12);
            let lift = hold(phase, 0.17, 0.055, 0.036, 0.10);
            (
                blink + second,
                0.20 * (near - far) - 0.083 * settle,
                0.090 * lift - 0.065 * far + 0.033 * settle,
            )
        }
        Clip::Attack => {
            let aim = hold(phase, 0.018, 0.13, 0.10, 0.18);
            let release = hold(phase, 0.38, 0.11, 0.06, 0.23);
            (
                0.38 * aim - 0.075 * release,
                0.,
                -0.11 * aim + 0.04 * release,
            )
        }
        Clip::Hit => {
            let reflex = hold(phase, 0.025, 0.13, 0.19, 0.30);
            let recover = hold(phase, 0.57, 0.10, 0.04, 0.26);
            (reflex - 0.11 * recover, 0., 0.10 * recover)
        }
    };
    for [lid, pupil, edge] in pose[EYES..].as_chunks_mut::<EYE_TRACKS>().0 {
        let radius = pupil.translation.z;
        // Keep the matrix invertible. As the upper edge sweeps over the
        // socket, the pupil and glints pass behind the opaque iris.
        lid.scale.y = 1. - 0.90 * close;
        lid.translation.y -= 0.12 * radius * close;
        let shut = smooth((close - 0.58) / 0.42);
        lid.translation.z -= 0.25 * radius * shut;
        pupil.translation.x += radius * look * lid.scale.y;
        pupil.translation.y += radius * lift;
        pupil.translation.z -= 0.32 * radius * shut;
        edge.scale.y = 1. - 0.65 * close;
        // The outer edge softens into an arc on the downstroke. The
        // follow-through is gone at full closure and when fully open.
        edge.translation.y -= (0.30 + 0.28 * (1. - close)) * radius * close;
        edge.translation.z += radius * (0.30 * close - 0.24 * shut);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Mat4, Transform, Vec3};

    use super::super::{BRUSH, EYE_TRACKS, EYES, JAW, LEFT_BROW, RIGHT_BROW, tests::fixture};
    use crate::species_rig::{Clip, Playback};

    #[test]
    fn each_gaze_tracks_turns_inside_its_own_lids() {
        for name in ["pouchid", "borealynx", "mispair", "revertail", "plowzer"] {
            let rig = fixture(name);
            let mut idle = vec![Transform::IDENTITY; rig.joints.len()];
            for (cue, phase) in [(Clip::Idle, 0.27), (Clip::Hit, 0.24)] {
                rig.sample_into(
                    cue,
                    phase * rig.clip(cue).duration,
                    Playback::Clamp,
                    &mut idle,
                )
                .expect("expression sample");
                let mut pose = idle.clone();
                super::look_into_turn(&mut pose, 0.);
                assert_eq!(pose, idle);
                for side in [-1., 1.] {
                    super::look_into_turn(&mut pose, side);
                    for lid in (EYES..pose.len()).step_by(EYE_TRACKS) {
                        let eye = pose[lid + 1].translation;
                        let extent = side * eye.x / rig.joints[lid + 1].bind.translation.z;
                        if cue == Clip::Idle {
                            assert!((0.18..0.23).contains(&extent), "{name} {extent}");
                        } else {
                            assert!((0.0..0.03).contains(&extent), "{name} {extent}");
                        }
                        assert_eq!(pose[lid], idle[lid]);
                        assert_eq!(pose[lid + 2], idle[lid + 2]);
                    }
                }
            }
        }
    }

    #[test]
    fn jaws_open_on_release_and_brows_tighten_before_the_call() {
        let rig = fixture("borealynx");
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for j in [JAW, LEFT_BROW, RIGHT_BROW, BRUSH] {
            assert!(
                rig.joint_indices
                    .iter()
                    .any(|joints| usize::from(joints[0]) == j)
            );
        }
        let duration = rig.clip(Clip::Attack).duration;
        for t in [0.18, 0.46, 0.96] {
            rig.sample_into(Clip::Attack, duration * t, Playback::Clamp, &mut pose)
                .expect("strike");
            if t < 0.25 {
                assert!(pose[LEFT_BROW].rotation.z < -0.08);
                assert!(pose[RIGHT_BROW].rotation.z > 0.08);
            }
            if t == 0.46 {
                assert!(pose[JAW].rotation.x > 0.14 && pose[JAW].scale.y > 1.3);
            } else {
                assert_eq!(pose[JAW], rig.joints[JAW].bind);
            }
        }
    }

    #[test]
    fn eye_tracks_focus_close_on_impact_and_reopen_without_moving_the_skull() {
        for name in [
            "pouchid",
            "birchit",
            "kindlit",
            "rustlebee",
            "contrakett",
            "mesablast",
        ] {
            let rig = fixture(name);
            assert!(rig.joints.len() > EYES, "{name} has no eyes");
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut matrices = vec![Mat4::IDENTITY; pose.len()];
            for (cue, phase) in [(Clip::Idle, 0.27), (Clip::Attack, 0.19), (Clip::Hit, 0.24)] {
                rig.sample_into(
                    cue,
                    phase * rig.clip(cue).duration,
                    Playback::Clamp,
                    &mut pose,
                )
                .expect("sample expression");
                rig.skin_matrices_into(&pose, &mut matrices)
                    .expect("eye matrices");
                for i in (EYES..pose.len()).step_by(EYE_TRACKS) {
                    let parent = rig.joints[i].parent.expect("eye socket");
                    let local = matrices[parent].inverse() * matrices[i];
                    let height = local.transform_vector3(Vec3::Y).length();
                    assert!(local.determinant() > 0.09);
                    match cue {
                        Clip::Idle => assert!(pose[i + 1].translation.x > 0.),
                        Clip::Attack => assert!((0.60..0.70).contains(&height)),
                        Clip::Hit => assert!((0.09..0.11).contains(&height)),
                    }
                }
            }
        }
    }
}
