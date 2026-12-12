//! Bake attacks in chest space. The feet bear the load on land. In the
//! air and water they travel with the torso and the distal joints trail it.

use bevy::prelude::{Quat, Vec3};

use super::super::smooth;
use super::{
    BODY, CREST, Gait, Gesture, HEAD, Joint, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP, Pose, RIGHT,
    RIGHT_CREST, RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP, pulse,
};

// The strike takes less time to accelerate than it takes to settle back.
fn arc(t: f32, start: f32, peak: f32, end: f32) -> f32 {
    smooth((t - start) / (peak - start)) - smooth((t - peak) / (end - peak))
}

pub(super) fn strike(style: Gesture, mode: Gait, t: f32, joints: &[Joint], pose: &mut Pose) {
    // The eyes aim at the same instant for everyone. A stalking animal
    // snaps out early while a heavy shoulder stays loaded a little longer.
    let (load, contact, release) = match style {
        Gesture::Stalk | Gesture::Flutter | Gesture::Scan => (0.155, 0.435, 0.76),
        Gesture::Shield | Gesture::Charge => (0.225, 0.55, 0.93),
        Gesture::Blossom | Gesture::Swirl | Gesture::Call => (0.17, 0.49, 0.92),
        Gesture::Glide | Gesture::Burst | Gesture::Spring => (0.19, 0.52, 0.80),
        _ => (0.18, 0.48, 0.84),
    };
    let brace = arc(t, 0.02, load, load + 0.20);
    let drive = arc(t, load, contact, release);
    let chest = arc(t, load - 0.045, contact - 0.055, release - 0.055);
    let follow = arc(t, contact - 0.15, contact + 0.13, release + 0.05);
    let settle = arc(t, release - 0.18, release - 0.015, 0.99);
    let surge = chest - 0.56 * brace - 0.20 * settle;
    let reach = drive - 0.51 * brace - 0.15 * settle;
    let twist = chest - 0.73 * brace - 0.61 * follow;
    // Hold the shoulders open through contact on a broad leaf or paddle
    // sweep. The left petal leads the bloom and the right arm rows.
    let sweep = reach - 0.24 * follow;
    let floating = matches!(mode, Gait::Wing | Gait::Hover | Gait::Swim);

    // Pitch down to charge or pounce. A caller lifts its chin to project,
    // a flower opens upwards, and the body banks into a wing or fin stroke.
    let (rise, yaw, roll, pitch) = match style {
        Gesture::Stalk => (-0.035 * drive, 0.12 * twist, -0.11 * twist, 0.31 * reach),
        Gesture::Sniff => (0.03 * chest, -0.18 * twist, 0.08 * twist, 0.25 * follow),
        Gesture::Charge => (
            -0.062 * drive,
            0.06 * twist,
            0.,
            0.30 * drive + 0.14 * brace,
        ),
        Gesture::Shield => (-0.031 * follow, -0.15 * twist, 0., 0.16 * drive),
        Gesture::Paddle => (0.025 * drive, -0.30 * sweep, 0.07 * twist, 0.20 * reach),
        Gesture::Drum => (
            0.025 * chest - 0.035 * follow,
            -0.22 * twist,
            0.10 * twist,
            0.20 * follow,
        ),
        Gesture::Call => (
            0.070 * drive,
            0.,
            0.,
            0.18 * brace - 0.32 * drive + 0.10 * follow,
        ),
        Gesture::Blossom => (0.052 * drive, 0.30 * sweep, -0.09 * twist, 0.16 * reach),
        Gesture::Spring => (
            0.077 * chest - 0.04 * settle,
            0.06 * twist,
            0.,
            0.31 * follow - 0.18 * chest,
        ),
        Gesture::Swirl => (0.085 * drive, 0.51 * twist, -0.19 * surge, 0.16 * reach),
        Gesture::Drift => (
            0.018 * brace + 0.060 * follow,
            -0.24 * twist,
            0.24 * twist,
            0.11 * reach,
        ),
        Gesture::Ripple => (0.018 * chest, 0.23 * twist, 0.05 * surge, 0.16 * reach),
        Gesture::Glide => (
            0.085 * brace + 0.074 * follow,
            -0.10 * twist,
            0.23 * twist,
            0.31 * reach,
        ),
        Gesture::Burst => (0.083 * chest, 0.17 * twist, -0.15 * twist, 0.21 * reach),
        Gesture::Flutter => (0.052 * drive, -0.16 * twist, 0.13 * twist, 0.20 * reach),
        Gesture::Scan => (0.037 * brace, 0.22 * twist, 0.10 * brace, 0.32 * reach),
        Gesture::Watch => (0.016 * drive, -0.23 * twist, 0.09 * twist, 0.18 * reach),
    };
    // A flier catches air on the backswing before pitching forward. Keep
    // the low wing and the trailing feet clear through the return stroke.
    let dip = if floating {
        rise + 0.135 * brace + 0.15 * drive + 0.115 * follow + 0.084 * settle
    } else {
        rise - 0.037 * brace - 0.020 * settle
    };
    let turn = Quat::from_rotation_y(yaw)
        * Quat::from_rotation_x(0.13 * surge)
        * Quat::from_rotation_z(roll);
    let shift = Vec3::new(
        0.15 * yaw,
        dip,
        if floating { 0.145 } else { 0.098 } * surge,
    );
    pose[BODY].translation = shift;
    pose[BODY].rotation = turn;
    // The gaze stays on target as the chest twists past it. Lead the
    // shoulders with the muzzle, then let the neck absorb the recoil.
    let look = match style {
        Gesture::Scan => -0.31 * brace + 0.13 * follow,
        Gesture::Ripple => 0.15 * (drive - follow),
        _ => -0.28 * yaw,
    };
    pose[HEAD].rotation = Quat::from_rotation_y(look)
        * Quat::from_rotation_x(pitch)
        * Quat::from_rotation_z(-0.43 * roll);
    pose[HEAD].translation = Vec3::new(0.19 * yaw, dip + 0.018 * (follow - brace), 0.178 * reach);

    for (arm, tip, crest, front, rear, side) in [
        (LEFT, LEFT_TIP, CREST, LEFT_FOOT, LEFT_HIND, -1.),
        (RIGHT, RIGHT_TIP, RIGHT_CREST, RIGHT_FOOT, RIGHT_HIND, 1.),
    ] {
        // The crest flexes back under acceleration and overshoots as
        // the head slows. Petals also unfurl outward from the crown.
        let fan = if style == Gesture::Blossom {
            0.23 * follow
        } else {
            0.
        };
        pose[crest].translation.z = 0.021 * drive;
        pose[crest].rotation = Quat::from_rotation_x(0.29 * (follow - drive) - 0.10 * settle)
            * Quat::from_rotation_z(side * fan - 0.13 * twist);

        // Local articulation comes first. The whole shoulder or tail base
        // then orbits the body, keeping the hinge on the turning surface.
        match style {
            Gesture::Glide | Gesture::Flutter | Gesture::Burst => {
                let beat = match style {
                    Gesture::Glide => 0.48 * brace - 0.50 * drive + 0.33 * follow,
                    Gesture::Flutter => {
                        0.33 * brace - 0.40 * pulse(t, 0.19, 0.48) + 0.30 * pulse(t, 0.35, 0.64)
                            - 0.38 * pulse(t, 0.52, 0.84)
                    }
                    _ => -0.36 * brace + 0.60 * chest - 0.46 * follow,
                };
                pose[arm].rotation =
                    Quat::from_rotation_z(side * beat) * Quat::from_rotation_y(side * 0.33 * surge);
                pose[tip].rotation = Quat::from_rotation_z(side * 0.41 * (follow - chest))
                    * Quat::from_rotation_y(-side * 0.17 * follow);
            }
            Gesture::Ripple => {
                // A bend reaches the tail fork after the trunk reverses.
                if arm == RIGHT {
                    pose[arm].rotation = Quat::from_rotation_y(0.37 * (drive - brace - settle));
                    pose[tip].rotation = Quat::from_rotation_y(0.46 * (follow - chest));
                }
                if mode == Gait::Swim {
                    pose[front].rotation = Quat::from_rotation_y(side * 0.31 * surge)
                        * Quat::from_rotation_z(side * 0.22 * follow);
                }
            }
            Gesture::Paddle | Gesture::Drum => {
                // Pull one shoulder back while the other strikes. The
                // drummer answers the first blow with the opposite arm.
                let lead = if style == Gesture::Paddle {
                    RIGHT
                } else {
                    LEFT
                };
                let stroke = if arm == lead {
                    drive - 0.73 * brace
                } else if style == Gesture::Drum {
                    follow - 0.66 * chest
                } else {
                    0.49 * brace - 0.80 * drive
                };
                // A long paddle feathers on the return stroke. Sweeping
                // through the same angle both ways digs its tip into the floor.
                let angle = if stroke < 0. && style == Gesture::Paddle {
                    0.27
                } else {
                    0.56
                };
                pose[arm].rotation = Quat::from_rotation_x(-angle * stroke)
                    * Quat::from_rotation_z(side * 0.20 * chest);
                pose[tip].rotation = Quat::from_rotation_x(0.25 * (stroke - follow));
            }
            Gesture::Blossom | Gesture::Swirl | Gesture::Drift => {
                let bloom = arc(t - side * 0.042, 0.19, 0.50, 0.86);
                pose[arm].rotation = Quat::from_rotation_z(side * (0.39 * bloom - 0.21 * brace))
                    * Quat::from_rotation_y(-side * 0.18 * follow);
                pose[tip].rotation = Quat::from_rotation_z(side * 0.29 * (follow - bloom));
            }
            Gesture::Shield => {
                pose[arm].translation.z = 0.065 * reach;
                pose[arm].rotation = Quat::from_rotation_y(-side * 0.29 * drive)
                    * Quat::from_rotation_z(-side * 0.22 * brace);
                pose[tip].rotation = Quat::from_rotation_x(-0.22 * follow);
            }
            Gesture::Stalk | Gesture::Sniff | Gesture::Charge => {
                pose[arm].rotation = Quat::from_rotation_y(side * 0.22 * surge);
                pose[tip].rotation = Quat::from_rotation_z(side * 0.21 * follow);
            }
            Gesture::Scan | Gesture::Watch | Gesture::Call | Gesture::Spring => {
                let spread = if style == Gesture::Call { 0.42 } else { 0.26 };
                pose[arm].rotation = Quat::from_rotation_z(side * spread * reach)
                    * Quat::from_rotation_x(-0.26 * (drive + side * twist));
                pose[tip].rotation = Quat::from_rotation_z(side * 0.28 * (follow - drive));
            }
        }
        for joint in [arm, front, rear] {
            if joint == arm || floating {
                let pivot = joints[joint].bind.translation - joints[BODY].bind.translation;
                pose[joint].translation += shift + (turn * pivot - pivot);
                pose[joint].rotation = turn * pose[joint].rotation;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Transform, Vec3};

    use super::super::super::tests::fixture;
    use super::{BODY, HEAD, LEFT, LEFT_FOOT, LEFT_HIND, RIGHT, RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP};
    use crate::species_rig::{Clip, Playback, SpeciesRig};

    fn sample(rig: &SpeciesRig, t: f32, pose: &mut [Transform]) {
        let seconds = t * rig.clip(Clip::Attack).duration;
        rig.sample_into(Clip::Attack, seconds, Playback::Clamp, pose)
            .expect("attack sample");
    }

    #[test]
    fn the_chest_drives_the_strike_before_the_head_and_the_feet_hold() {
        let mut peaks = Vec::new();
        for name in ["kindlit", "birchit", "pouchid", "babehemoth"] {
            let rig = fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut furthest = [(0., 0); 2];
            let mut recovery = 0.0_f32;
            for tick in 0..=96 {
                sample(&rig, tick as f32 / 96., &mut pose);
                for joint in [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND] {
                    assert_eq!(pose[joint], rig.joints[joint].bind, "{name} slipped");
                }
                for (joint, peak) in [BODY, HEAD].into_iter().zip(&mut furthest) {
                    let z = pose[joint].translation.z - rig.joints[joint].bind.translation.z;
                    if z > peak.0 {
                        *peak = (z, tick);
                    }
                    if tick >= 72 && joint == HEAD {
                        recovery = recovery.min(z);
                    }
                }
            }
            let [(chest, push), (head, strike)] = furthest;
            assert!(chest > 0.08 && head > 0.16 && recovery < -0.01, "{name}");
            assert!(push + 2 < strike, "{name} lacks weight transfer");
            peaks.push(strike);
        }
        assert!(
            peaks[0] + 7 < peaks[3],
            "a pounce should beat a heavy charge"
        );
    }

    #[test]
    fn wing_downstroke_and_tail_lash_reverse_after_their_parent_turns() {
        for (name, hinge, tip, axis) in [
            ("silohawk", BODY, RIGHT, Vec3::X),
            ("musketunge", RIGHT, RIGHT_TIP, Vec3::Z),
        ] {
            let rig = fixture(name);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut bend = |t| {
                sample(&rig, t, &mut pose);
                let relative = pose[hinge].rotation.conjugate() * pose[tip].rotation;
                let motion = relative * axis;
                if hinge == BODY { motion.y } else { motion.x }
            };
            if hinge == BODY {
                assert!(bend(0.19) > 0.37 && bend(0.48) < -0.23 && bend(0.70) > 0.);
            } else {
                assert!(bend(0.42) < -0.24 && bend(0.69) > 0.24);
            }
        }
    }

    #[test]
    fn drummers_follow_the_leading_strike_with_the_other_arm() {
        let rig = fixture("pipulse");
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for (time, leading, trailing) in [(0.42, LEFT, RIGHT), (0.67, RIGHT, LEFT)] {
            sample(&rig, time, &mut pose);
            let swing = |arm: usize| {
                let local = pose[BODY].rotation.conjugate() * pose[arm].rotation;
                (local * Vec3::Z).y
            };
            assert!(swing(leading) > swing(trailing) + 0.10);
        }
    }
}
