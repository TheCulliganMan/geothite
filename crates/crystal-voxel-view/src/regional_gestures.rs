//! Sampled once per skin. Cues use normalized time, so the pose follows the
//! attack and HP-loss timelines through pauses and changes of render rate.

use std::f32::consts::{PI, TAU};

use bevy::prelude::{Quat, Transform, Vec3};

use super::{
    BODY, BRUSH, CREST, Gait, HEAD, JOINTS, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP, RIGHT, RIGHT_CREST,
    RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP,
};
use crate::regional_mesh::Gaze;
use crate::species_rig::{Clip, Joint, SpeciesClip};

#[path = "regional_strikes.rs"]
mod strikes;

type Pose = [Transform; JOINTS];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gesture {
    Blossom,
    Stalk,
    Paddle,
    Swirl,
    Charge,
    Shield,
    Drum,
    Call,
    Scan,
    Flutter,
    Glide,
    Burst,
    Drift,
    Ripple,
    Spring,
    Sniff,
    Watch,
}

// Gait determines how weight reaches the ground. A gesture belongs to the
// family, including evolutions whose locomotion changes as they mature.
fn gesture(name: &str, mode: Gait) -> Gesture {
    match name {
        "pouchid" | "slipperina" | "cyprielle" | "pasquib" | "thawbonnet" | "vernacape"
        | "riceling" | "reedraft" | "zizalith" | "burrbud" | "burroot" => Gesture::Blossom,
        "kindlit" | "rimepelt" | "borealynx" | "verdigrim" | "trailpup" | "pathfang"
        | "waywolf" => Gesture::Stalk,
        "birchit" | "portabeau" | "voyagear" | "riffbit" | "dynarill" | "cascavolt" | "rondive" => {
            Gesture::Paddle
        }
        "kettlurk" | "sparkveil" | "aurorill" | "polarisma" => Gesture::Swirl,
        "babehemoth" | "sodcalf" | "rumblehide" | "thundraze" | "cubluff" | "talursa"
        | "wadebud" | "rakehorn" | "marshrack" | "scraplow" | "plowzer" => Gesture::Charge,
        "kensigard" | "trilume" | "panoplite" | "agatot" | "bandrake" | "fortigard" | "taconib"
        | "pelletank" | "taconarch" | "cindore" | "pelletor" | "mesablast" | "hissip"
        | "crosspout" | "contrakett" | "mudnip" | "bankmaw" | "goalossus" | "driftpeg"
        | "fencicle" | "rimeguard" => Gesture::Shield,
        "pipulse" | "cadenset" | "valorythm" | "pipboom" | "boomruff" | "prairondo" | "tapduck"
        | "dartduck" | "greytag" | "curdlet" | "squeakurd" | "popummel" => Gesture::Drum,
        "loobit" | "yodeloon" | "reverloon" | "chorip" | "choirbog" => Gesture::Call,
        "wickit" | "splitbeam" | "owletch" | "hollowl" | "vanechick" | "burrowbill" => {
            Gesture::Scan
        }
        "hushbat" | "deepulse" | "noctector" => Gesture::Burst,
        "rustlebee" | "patchebee" | "rivetqueen" | "mayquip" | "hatchrush" | "midgebit"
        | "skeeterex" | "mosquitan" | "rimefoil" => Gesture::Flutter,
        "rekink" | "revertail" | "knotlet" => Gesture::Ripple,
        _ => match mode {
            Gait::Wing => Gesture::Glide,
            Gait::Hover => Gesture::Drift,
            Gait::Swim | Gait::Slide => Gesture::Ripple,
            Gait::Bound => Gesture::Sniff,
            Gait::Hop => Gesture::Spring,
            Gait::Step => Gesture::Watch,
        },
    }
}

fn pulse(t: f32, start: f32, end: f32) -> f32 {
    if t <= start || t >= end {
        return 0.;
    }
    (PI * (t - start) / (end - start)).sin().powi(2)
}

// Carry each hinge with its parent, then flatten to the existing root-local
// palette. Only the small final tracks are needed at playback. This also
// keeps the camera envelope valid for interpolated poses between keys.
fn connect(joints: &[Joint], pose: &mut Pose) {
    for (joint, parent) in [
        (CREST, HEAD),
        (RIGHT_CREST, HEAD),
        (LEFT_TIP, LEFT),
        (RIGHT_TIP, RIGHT),
    ] {
        let pivot = joints[joint].bind.translation - joints[parent].bind.translation;
        let base = pose[parent];
        pose[joint].translation += base.translation + (base.rotation * pivot - pivot);
        pose[joint].rotation = base.rotation * pose[joint].rotation;
    }
}

// Let the head lead a look, pause, then ease back with a small overshoot.
// The neck length sets the delay. A flower's petals keep turning after
// the face stops, while the helmet on a heavy guard stays nearly rigid.
fn look(style: Gesture, t: f32, neck: f32, bank: f32, pose: &mut Pose) {
    let (roll, flex) = match style {
        Gesture::Scan | Gesture::Watch | Gesture::Call => (0.16, 0.07),
        Gesture::Blossom | Gesture::Swirl | Gesture::Drift => (0.08, 0.19),
        Gesture::Flutter | Gesture::Glide | Gesture::Burst => (0.09, 0.12),
        Gesture::Paddle | Gesture::Ripple => (0.04, 0.09),
        Gesture::Shield | Gesture::Charge => (0.04, 0.025),
        Gesture::Drum | Gesture::Spring | Gesture::Sniff | Gesture::Stalk => (0.11, 0.14),
    };
    let lag = 0.023 + 0.052 * neck.clamp(0., 1.);
    let turn = |u| pulse(u, 0.25, 0.50) - 0.63 * pulse(u, 0.59, 0.84);
    let lead = turn(t);
    let follow = turn(t - lag);
    let overrun = follow - lead;
    pose[HEAD].rotation *= Quat::from_rotation_z(bank * roll * (follow + 0.32 * overrun))
        * Quat::from_rotation_y(-0.10 * overrun);
    for (joint, offset) in [(CREST, 0.), (RIGHT_CREST, 0.018)] {
        let settle = turn(t - lag - offset) - lead;
        pose[joint].rotation *= Quat::from_rotation_y(flex * settle)
            * Quat::from_rotation_x(bank * 0.52 * flex * settle);
    }
}

// The eyes find the target first. The head catches up, then the shoulders
// take some of its weight. Bake the offsets before connecting the ears and
// wings so their hinges follow the new line of sight without sliding.
fn attention(gaze: Gaze, mode: Gait, t: f32, pose: &mut Pose) {
    let (turn, tilt, pause, lag) = match gaze {
        Gaze::Bright => (0.07, 0.14, 0.41, 0.052),
        Gaze::Gentle => (0.04, -0.10, 0.47, 0.072),
        Gaze::Watchful => (0.14, -0.06, 0.37, 0.042),
        Gaze::Feral => (0.11, 0.025, 0.43, 0.032),
        Gaze::Steady => (0.05, 0.015, 0.49, 0.084),
        Gaze::Veiled => (0.08, -0.13, 0.51, 0.065),
        Gaze::Bold => (0.09, 0.07, 0.42, 0.056),
    };
    let focus = |u| pulse(u, 0.226, pause) - 0.73 * pulse(u, 0.61, 0.86);
    let first = focus(t);
    let follow = focus(t - lag);
    let settle = focus(t - 1.5 * lag);
    // A bottom-dwelling swimmer can turn to look even while its barbels
    // are on the bed. Leave roll and the trailing fins to the swim cycle.
    if matches!(mode, Gait::Swim | Gait::Hover) {
        pose[HEAD].rotation = Quat::from_rotation_y(turn * first) * pose[HEAD].rotation;
        return;
    }
    pose[HEAD].rotation *= Quat::from_rotation_y(turn * (1.25 * first - 0.25 * follow))
        * Quat::from_rotation_z(tilt * (1.18 * follow - 0.18 * settle));
    pose[BODY].rotation *= Quat::from_rotation_y(0.42 * turn * settle);
    for (joint, side) in [(LEFT, -1.), (RIGHT, 1.)] {
        pose[joint].translation.z -= 0.24 * side * turn * settle;
    }
}

fn idle(style: Gesture, mode: Gait, t: f32, neck: f32, pose: &mut Pose) {
    // Three unequal breaths, one shifting centre of gravity, then a look
    // across the opponent. Secondary accents never repeat on every inhale.
    let sway = (TAU * t).sin();
    let wave = (TAU * 3. * t + 0.26 * sway).sin();
    let breath = 0.5 * (1. - (TAU * 3. * t + 0.26 * sway).cos());
    let glance = pulse(t, 0.26, 0.54) - 0.75 * pulse(t, 0.64, 0.90);
    let rise = match mode {
        Gait::Hover => 0.106 * breath + 0.103 * pulse(t, 0., 1.),
        Gait::Swim => 0.065 * breath,
        Gait::Wing => 0.024 * pulse(t, 0., 1.),
        _ => 0.,
    };
    // As the body settles, slow the roll and pitch before a low chin or
    // dangling fin can swing through the ground. Keep the yaw travelling.
    let bank = if matches!(mode, Gait::Hover | Gait::Swim) {
        rise / (rise + 0.012)
    } else {
        1.
    };
    let inhale = if mode == Gait::Wing { 0.014 } else { 0.042 } * breath;
    let shift = Vec3::new(0.032 * sway, inhale, 0.025 * breath);
    pose[BODY].translation = shift;
    pose[BODY].rotation =
        Quat::from_rotation_y(0.095 * sway) * Quat::from_rotation_z(-0.049 * wave * bank);
    pose[HEAD].translation = shift + Vec3::new(0.039 * glance, 0.013 * breath, 0.033 * glance);
    pose[HEAD].rotation = Quat::from_rotation_y(0.21 * glance)
        * Quat::from_rotation_x(0.063 * wave * bank - 0.059 * breath);
    for (joint, sign) in [(LEFT, -1.), (RIGHT, 1.)] {
        pose[joint].translation = shift + Vec3::X * (sign * 0.021 * breath);
        pose[joint].rotation = Quat::from_rotation_z(sign * 0.099 * breath);
    }
    for (joint, delay, sign) in [(CREST, 0., -1.), (RIGHT_CREST, 0.047, 1.)] {
        let lag = pulse(t, 0.34 + delay, 0.55 + delay) - pulse(t, 0.66 + delay, 0.88 + delay);
        pose[joint].rotation = Quat::from_rotation_z(0.11 * lag + sign * 0.078 * wave);
    }
    for joint in [
        BODY, HEAD, LEFT, RIGHT, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND,
    ] {
        pose[joint].translation.y += rise;
    }
    look(style, t, neck, bank, pose);
    let gather = pulse(t, 0.18, 0.54);
    let release = pulse(t, 0.45, 0.81);
    let flick = pulse(t, 0.64, 0.745) - 0.52 * pulse(t, 0.73, 0.83);
    match style {
        Gesture::Blossom => {
            // Unfold in sequence from the two flanks to the flower's crown.
            pose[HEAD].translation.y += 0.042 * release;
            for (arm, tip, petal, sign) in [
                (LEFT, LEFT_TIP, CREST, -1.),
                (RIGHT, RIGHT_TIP, RIGHT_CREST, 1.),
            ] {
                let bloom = pulse(t, 0.17 + sign * 0.06, 0.74 + sign * 0.06);
                pose[arm].rotation *= Quat::from_rotation_z(sign * 0.25 * bloom);
                pose[tip].rotation = Quat::from_rotation_z(-sign * 0.26 * release);
                pose[petal].rotation *= Quat::from_rotation_z(-sign * 0.30 * release);
                pose[petal].translation.x += sign * 0.044 * release;
            }
        }
        Gesture::Stalk | Gesture::Sniff => {
            let dip = if style == Gesture::Stalk {
                0.102
            } else {
                0.062
            };
            pose[HEAD].translation += Vec3::new(-0.031, -dip, 0.062) * gather;
            pose[HEAD].rotation *= Quat::from_rotation_x(0.18 * gather - 0.11 * flick);
            if style == Gesture::Sniff {
                // Two short draws of breath, then lift the nose to sample
                // the air. The ears prick up before the second breath.
                let sniff = pulse(t, 0.27, 0.35) + 0.78 * pulse(t, 0.355, 0.42);
                pose[HEAD].translation += Vec3::new(0., 0.017, 0.032) * sniff;
                pose[HEAD].rotation *= Quat::from_rotation_x(-0.12 * pulse(t, 0.44, 0.61));
                pose[RIGHT_CREST].rotation *= Quat::from_rotation_z(0.16 * pulse(t, 0.31, 0.44));
            } else {
                // Turn one ear toward the sound, then tilt the head.
                pose[CREST].rotation *= Quat::from_rotation_x(-0.24 * pulse(t, 0.16, 0.30));
                pose[HEAD].rotation *= Quat::from_rotation_z(0.10 * pulse(t, 0.24, 0.49));
            }
            pose[RIGHT].rotation *= Quat::from_rotation_y(-0.26 * wave);
            pose[RIGHT_TIP].rotation = Quat::from_rotation_z(0.32 * flick);
            pose[CREST].rotation *= Quat::from_rotation_z(0.38 * flick);
            pose[RIGHT_CREST].rotation *= Quat::from_rotation_z(-0.35 * pulse(t, 0.71, 0.83));
        }
        Gesture::Paddle => {
            pose[BODY].rotation *= Quat::from_rotation_y(0.16 * gather);
            pose[LEFT].rotation *= Quat::from_rotation_x(0.30 * gather);
            pose[RIGHT].translation.z -= 0.104 * gather;
            pose[RIGHT].rotation *= Quat::from_rotation_z(0.23 * release);
            pose[RIGHT_TIP].rotation = Quat::from_rotation_x(-0.39 * release);
        }
        Gesture::Swirl | Gesture::Drift => {
            let spin = if style == Gesture::Swirl { 0.25 } else { 0.13 };
            pose[BODY].rotation *= Quat::from_rotation_y(-spin * wave);
            pose[HEAD].translation.x += 0.045 * wave;
            for (arm, tip, side) in [(LEFT, LEFT_TIP, -1.), (RIGHT, RIGHT_TIP, 1.)] {
                pose[arm].translation += Vec3::new(0., 0.074 * sway * bank, 0.10 * wave) * side;
                pose[arm].rotation *= Quat::from_rotation_z(spin * wave * bank);
                pose[tip].rotation = Quat::from_rotation_y(side * spin * (gather - release));
            }
        }
        Gesture::Charge | Gesture::Shield => {
            let brace = if style == Gesture::Shield {
                gather
            } else {
                release
            };
            pose[BODY].translation.y -= 0.052 * brace;
            pose[HEAD].translation += Vec3::new(0., -0.087, 0.046) * brace;
            pose[HEAD].rotation *= Quat::from_rotation_x(0.19 * brace);
            for (arm, sign) in [(LEFT, -1.), (RIGHT, 1.)] {
                pose[arm].translation.z += 0.081 * gather;
                pose[arm].rotation *= Quat::from_rotation_y(sign * 0.24 * release);
            }
        }
        Gesture::Drum | Gesture::Call => {
            let lead = pulse(t, 0.29, 0.44);
            let answer = pulse(t, 0.43, 0.56);
            let accent = pulse(t, 0.67, 0.87);
            let rhythm = lead + 0.85 * answer + accent;
            if style == Gesture::Drum {
                // Alternate hands, then land the accent with both. Wrists
                // trail the shoulders through each rebound.
                pose[BODY].rotation *= Quat::from_rotation_y(0.11 * (lead - answer));
                pose[LEFT].rotation *=
                    Quat::from_rotation_x(-0.39 * (lead - 0.4 * answer + accent));
                pose[RIGHT].rotation *=
                    Quat::from_rotation_x(-0.37 * (answer - 0.4 * lead + accent));
                for (tip, start) in [(LEFT_TIP, 0.32), (RIGHT_TIP, 0.46)] {
                    let beat = pulse(t, start, start + 0.16) + pulse(t, 0.71, 0.90);
                    pose[tip].rotation *= Quat::from_rotation_x(0.24 * beat);
                }
                pose[HEAD].translation.y -= 0.042 * rhythm;
            } else {
                pose[BODY].translation.z += 0.063 * rhythm;
                pose[HEAD].rotation *= Quat::from_rotation_z(0.14 * (lead - answer));
                pose[HEAD].rotation *= Quat::from_rotation_x(-0.24 * rhythm);
                pose[HEAD].translation.y += 0.056 * rhythm;
            }
        }
        Gesture::Scan | Gesture::Watch => {
            let angle = if style == Gesture::Scan { 0.34 } else { 0.076 };
            pose[HEAD].rotation *=
                Quat::from_rotation_y(angle * glance) * Quat::from_rotation_z(-0.16 * release);
            pose[HEAD].translation.y += 0.03 * pulse(t, 0.68, 0.86);
        }
        Gesture::Ripple => {
            pose[BODY].rotation *= Quat::from_rotation_y(-0.19 * wave);
            pose[HEAD].translation.x -= 0.055 * wave;
            pose[RIGHT].rotation *= Quat::from_rotation_y(0.29 * sway);
            pose[RIGHT_TIP].rotation = Quat::from_rotation_y(0.38 * wave);
        }
        Gesture::Spring => {
            pose[BODY].translation.y -= 0.07 * gather;
            pose[HEAD].translation.y += 0.043 * (release - gather);
            pose[CREST].rotation *= Quat::from_rotation_x(0.37 * flick);
            pose[RIGHT_CREST].rotation *= Quat::from_rotation_x(-0.28 * flick);
        }
        Gesture::Flutter | Gesture::Glide | Gesture::Burst => wingbeat(style, t, pose),
    }
}

// Hide behind the rolled lip, then peek out. The petals open in sequence
// and settle after the head has risen. Leave the root and feet planted.
fn pouchid_peek(t: f32, pose: &mut Pose) {
    let tuck = pulse(t, 0.41, 0.70);
    let peek = pulse(t, 0.60, 0.84);
    pose[HEAD].translation.y -= 0.111 * tuck;
    pose[HEAD].rotation *= Quat::from_rotation_z(0.16 * peek - 0.08 * tuck)
        * Quat::from_rotation_x(0.11 * tuck - 0.09 * peek);
    for (arm, petal, side, offset) in [(LEFT, CREST, -1., 0.), (RIGHT, RIGHT_CREST, 1., 0.042)] {
        let open = pulse(t, 0.54 + offset, 0.81 + offset);
        let settle = pulse(t, 0.75 + offset, 0.93 + offset);
        pose[petal].rotation *= Quat::from_rotation_z(side * (0.58 * open - 0.10 * settle));
        pose[arm].translation += Vec3::new(-side * 0.038, 0.055, 0.04) * tuck;
    }
}

// The left root stays planted as the raised slipper traces an arc. The
// hanging petals trail the turn, then the hood tips toward the lead petal.
fn slipperina_step(t: f32, pose: &mut Pose) {
    let point = pulse(t, 0.11, 0.51);
    let swing = pulse(t, 0.25, 0.64);
    let bow = pulse(t, 0.54, 0.84);
    pose[RIGHT_FOOT].translation += Vec3::new(0.038 * swing, 0.061 * point, -0.076 * swing);
    pose[RIGHT_FOOT].rotation =
        Quat::from_rotation_x(0.35 * point) * Quat::from_rotation_y(0.32 * swing);
    pose[HEAD].rotation *= Quat::from_rotation_z(0.16 * point - 0.13 * bow);
    pose[CREST].rotation *= Quat::from_rotation_x(0.18 * bow);
    for (arm, tip, side) in [(LEFT, LEFT_TIP, -1.), (RIGHT, RIGHT_TIP, 1.)] {
        pose[arm].rotation *= Quat::from_rotation_y(0.28 * point - 0.22 * bow);
        pose[tip].rotation *= Quat::from_rotation_x(side * (0.31 * swing - 0.17 * bow));
    }
}

// Follow the gaze with a wave that travels down each vine in turn.
fn cyprielle_sweep(t: f32, pose: &mut Pose) {
    for (arm, tip, side, delay) in [(LEFT, LEFT_TIP, -1., 0.), (RIGHT, RIGHT_TIP, 1., 0.32)] {
        let reach = pulse(t, 0.16 + delay, 0.52 + delay);
        let curl = pulse(t, 0.26 + delay, 0.64 + delay);
        pose[arm].rotation *= Quat::from_rotation_y(-side * 0.38 * reach)
            * Quat::from_rotation_z(side * 0.19 * reach);
        pose[tip].rotation *=
            Quat::from_rotation_z(side * 0.30 * curl) * Quat::from_rotation_x(0.20 * curl);
        pose[HEAD].rotation *= Quat::from_rotation_z(-side * 0.12 * curl);
    }
}

fn wingbeat(style: Gesture, t: f32, pose: &mut Pose) {
    let (beats, depth, lift) = match style {
        Gesture::Flutter => (9., 0.37, 0.052),
        Gesture::Burst => (6., 0.15 + 0.43 * pulse(t, 0.20, 0.78), 0.088),
        _ => (4., 0.58 - 0.42 * pulse(t, 0.53, 0.95), 0.081),
    };
    let angle = TAU * beats * t + 0.53 * (TAU * t).sin();
    let (wave, lag) = angle.sin_cos();
    // Fold on the recovery stroke. A bending wrist leads the elbow
    // back out into the next downstroke, while the head tracks level.
    let recovery = (0.5 + 0.5 * lag) * wave;
    let tuck = if style == Gesture::Flutter {
        0.12
    } else {
        0.23
    };
    let up = 0.5 * lift * (1. - lag);
    for joint in [
        BODY, HEAD, LEFT, RIGHT, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND,
    ] {
        pose[joint].translation.y += up;
    }
    for (arm, tip, sign) in [(LEFT, LEFT_TIP, -1.), (RIGHT, RIGHT_TIP, 1.)] {
        pose[arm].rotation = Quat::from_rotation_z(sign * depth * wave)
            * Quat::from_rotation_y(sign * 0.15 * (1. - lag));
        pose[tip].rotation = Quat::from_rotation_z(sign * 0.25 * (lag - 1.))
            * Quat::from_rotation_y(-sign * tuck * recovery)
            * Quat::from_rotation_x(-0.16 * wave);
    }
    pose[BODY].rotation *= Quat::from_rotation_x(0.075 * wave * depth);
    pose[HEAD].translation.y -= 0.23 * up;
}

// Secondary gestures use the same key times as the base motion. No
// additional timers, controller updates or per-frame species lookup.
// Continuous Kettlurk crest: the real authored face points diagonally
// (-X,+Z), not the generic +Z. The headward water bends with its horns
// and gaze; the lower volume and the two side currents settle behind it.
// This is an idle-only additive wave, not a changed attack cue or gait.
fn kettlurk_roll(t: f32, pose: &mut Pose) {
    let forward = Vec3::new(-0.852, 0., 0.524).normalize();
    let axis = Vec3::Y.cross(forward).normalize();
    // Three unequal plunging cycles over the existing Swirl duration.
    // Ease the additive motion to zero at the existing loop seam.
    let fade = (PI * t).sin().powi(2);
    let a = TAU * 3. * t + 0.22 * (TAU * t).sin();
    let crest = fade * a.sin();
    let follow = fade * (a - 0.70).sin();
    let fall = fade * (a - 1.28).sin();
    pose[HEAD].translation += forward * (0.082 * crest)
        + Vec3::Y * (0.038 * crest);
    pose[HEAD].rotation *= Quat::from_axis_angle(axis, 0.18 * crest);
    pose[BODY].translation += forward * (0.026 * follow);
    pose[BODY].rotation *= Quat::from_axis_angle(axis, 0.055 * follow);
    // Keep the existing opposed-arm Swirl depth spread. Add only the
    // lagging pitch of thin water curtains, not humanoid wrist gestures.
    for (arm, tip, side) in [(LEFT, LEFT_TIP, -1.), (RIGHT, RIGHT_TIP, 1.)] {
        pose[arm].rotation *= Quat::from_axis_angle(axis, 0.05 * (follow + side * fall));
        pose[tip].rotation *= Quat::from_axis_angle(axis, 0.082 * fall);
    }
}

fn details(name: &str, t: f32, pose: &mut Pose) {
    match name {
        "bunjant" => {
            // Old timber moves with weight: the roots stay planted while
            // one massive log fist rolls inward, then the other answers.
            // The outer moss follows the shoulder rather than snapping
            // with the smaller head turn. Show the actual end-grain.
            let first = pulse(t, 0.15, 0.48);
            let second = pulse(t, 0.50, 0.85);
            let lag = pulse(t, 0.22, 0.55) - pulse(t, 0.56, 0.90);
            pose[BODY].translation.y -= 0.027 * (first + second);
            pose[BODY].rotation *= Quat::from_rotation_y(0.09 * (first - second));
            pose[HEAD].rotation *= Quat::from_rotation_x(0.074 * (first + second));
            for (arm, tip, crown, side, load) in [
                (LEFT, LEFT_TIP, CREST, -1., first),
                (RIGHT, RIGHT_TIP, RIGHT_CREST, 1., second),
            ] {
                pose[arm].rotation *= Quat::from_rotation_x(-0.15 * load)
                    * Quat::from_rotation_y(-side * 0.13 * load);
                pose[tip].rotation *= Quat::from_rotation_y(side * 0.30 * load);
                pose[crown].rotation *= Quat::from_rotation_z(side * 0.055 * lag);
            }
        }
        "vergloom" => {
            // The cryptid slowly lowers its hunched silhouette, peers from
            // under the hanging moss, and drags its heavy knuckles inward.
            // Crest foliage trails the head instead of turning as a helmet.
            let crouch = pulse(t, 0.16, 0.57);
            let peek = pulse(t, 0.42, 0.80);
            let shake = pulse(t, 0.55, 0.78) - 0.45 * pulse(t, 0.76, 0.91);
            pose[BODY].translation.y -= 0.048 * crouch;
            pose[BODY].rotation *= Quat::from_rotation_x(0.095 * crouch);
            pose[HEAD].translation += Vec3::new(0., -0.040 * crouch, 0.035 * peek);
            pose[HEAD].rotation *= Quat::from_rotation_x(0.16 * crouch - 0.15 * peek);
            for (arm, tip, tuft, side, delay) in [
                (LEFT, LEFT_TIP, CREST, -1., 0.),
                (RIGHT, RIGHT_TIP, RIGHT_CREST, 1., 0.09),
            ] {
                let drag = pulse(t, 0.22 + delay, 0.58 + delay);
                pose[arm].translation.z += 0.036 * drag;
                pose[arm].rotation *= Quat::from_rotation_x(-0.15 * drag)
                    * Quat::from_rotation_y(side * 0.12 * drag);
                pose[tip].rotation *= Quat::from_rotation_x(0.12 * peek);
                pose[tuft].rotation *= Quat::from_rotation_z(side * 0.12 * shake);
            }
        }
        "hushbat" => {
            // Unlike the broad flying bats, its resting wrap has almost no
            // lateral lever. Open the folded sleeve at its real shoulder,
            // and roll the thumb outward on the power stroke. Keep the
            // exact six-beat Burst cadence and existing continuous keys.
            let angle = TAU * 6. * t + 0.53 * (TAU * t).sin();
            let (wave, lag) = angle.sin_cos();
            for (arm, tip, side) in [(LEFT, LEFT_TIP, -1.), (RIGHT, RIGHT_TIP, 1.)] {
                pose[arm].rotation *= Quat::from_rotation_z(side * 0.26 * wave);
                pose[tip].rotation *= Quat::from_rotation_z(side * 0.16 * wave)
                    * Quat::from_rotation_y(-side * 0.16 * (1. - lag));
            }
        }
        "whitewhirl" => {
            // The upper and lower banks are deliberately different feather
            // fans. Ease their recovery in opposite phases while the head
            // stays attentive; the three source streamers keep their
            // distinct existing BRUSH follow-through.
            let gust = pulse(t,0.18,0.63);
            let following = pulse(t,0.34,0.80);
            pose[RIGHT_TIP].rotation *= Quat::from_rotation_y(-0.16*gust);
            pose[LEFT_TIP].rotation *= Quat::from_rotation_z(-0.10*following);
            pose[HEAD].rotation *= Quat::from_rotation_y(0.15*(gust-following));
        }
        "deepulse" | "noctector" => {
            // The open cave wings are a real lateral fan. On the return
            // stroke a compact wrist still flexes, but the adult's long
            // membrane must not wrap behind the skull and eclipse its own
            // profile. The attack power stroke remains unchanged.
            let adult = name == "noctector";
            let angle = TAU * 6. * t + 0.53 * (TAU * t).sin();
            let (wave, lag) = angle.sin_cos();
            let recovery = (0.5 + 0.5 * lag) * wave;
            let remain = if adult { 0.11 } else { 0.07 };
            for (arm,tip,side) in [(LEFT,LEFT_TIP,-1.),(RIGHT,RIGHT_TIP,1.)] {
                pose[arm].rotation *= Quat::from_rotation_y(-side * remain * (1. - lag));
                pose[tip].rotation *= Quat::from_rotation_y(side * remain * recovery);
            }
            let listen = pulse(t,0.23,0.52)-0.65*pulse(t,0.63,0.86);
            pose[HEAD].rotation *= Quat::from_rotation_y(0.10*listen);
            pose[CREST].rotation *= Quat::from_rotation_x(-0.14*listen);
            pose[RIGHT_CREST].rotation *= Quat::from_rotation_x(0.10*listen);
        }
        "shedstag" => {
            // Mature guardian breathes, listens, and brings its detached
            // shed branches forward in staggered spectral arcs.
            let inhale=pulse(t,0.08,0.40);
            let attention=pulse(t,0.35,0.68);
            pose[BODY].rotation *= Quat::from_rotation_x(-0.035*inhale);
            pose[HEAD].rotation *= Quat::from_rotation_x(-0.085*attention);
            pose[HEAD].translation.y += 0.020*attention;
            for (crest,side,lag) in [(CREST,-1.,0.),(RIGHT_CREST,1.,0.08)] {
                let drift=pulse(t,0.28+lag,0.78+lag);
                pose[crest].rotation *= Quat::from_rotation_y(side*0.13*drift)
                    * Quat::from_rotation_z(-side*0.085*drift);
            }
        }
        "flurrit" | "hareskift" | "velvawn" | "kindlit" | "rimepelt" | "borealynx" => {
            // Pick up a sound with one ear, listen with the other, release.
            let long = matches!(name, "flurrit" | "hareskift");
            for (ear, sign, delay) in [(CREST, -1., 0.), (RIGHT_CREST, 1., 0.075)] {
                let listen = pulse(t, 0.08 + delay, 0.32 + delay);
                let settle = pulse(t, 0.26 + delay, 0.4 + delay);
                let flick = (if long { 0.32 } else { 0.23 }) * (listen - 0.43 * settle);
                pose[ear].rotation *= Quat::from_rotation_z(-sign * flick)
                    * Quat::from_rotation_y(sign * 0.67 * flick);
            }
        }
        "wickit" | "cindore" | "emberm" | "smoulden" | "cinderfen" | "haulgeist" => {
            let draft = pulse(t, 0.09, 0.92);
            let flutter = (TAU * (5. * t + 0.1 * (TAU * 3. * t).sin())).sin();
            pose[CREST].rotation *= Quat::from_rotation_z(0.17 * draft * flutter);
        }
        "rustlebee" | "patchebee" | "rivetqueen" | "mayquip" | "hatchrush" | "dewdant"
        | "barricant" => {
            for (ear, sign, lag) in [(CREST, -1., 0.), (RIGHT_CREST, 1., 0.06)] {
                let feel = pulse(t, 0.42 + lag, 0.78 + lag) * (TAU * 4. * (t - lag)).sin();
                pose[ear].rotation *= Quat::from_rotation_z(sign * 0.21 * feel);
            }
        }
        "wadebud" | "marshrack" | "rakehorn" | "rumblehide" | "thundraze" | "babehemoth" => {
            let lift = pulse(t, 0.56, 0.86) - 0.25 * pulse(t, 0.79, 0.955);
            pose[HEAD].rotation *= Quat::from_rotation_x(-0.15 * lift);
            pose[HEAD].translation.y += 0.018 * lift;
        }
        _ => {}
    }
}

// Species-specific follow-through layered onto the same native attack
// receipt. No new timing keys, body lift or moving foot contacts.
fn forest_legend_strike(name: &str, t: f32, pose: &mut Pose) {
    match name {
        "bunjant" => {
            let load = pulse(t, 0.08, 0.40);
            let swing = pulse(t, 0.28, 0.67);
            let settle = pulse(t, 0.55, 0.91);
            pose[RIGHT].rotation *= Quat::from_rotation_y(-0.22 * load)
                * Quat::from_rotation_x(-0.27 * swing);
            pose[RIGHT_TIP].rotation *= Quat::from_rotation_y(0.30 * swing)
                * Quat::from_rotation_x(0.12 * settle);
            pose[LEFT].rotation *= Quat::from_rotation_x(0.10 * load - 0.08 * settle);
            pose[LEFT_TIP].rotation *= Quat::from_rotation_y(-0.12 * load);
        }
        "vergloom" => {
            let gather = pulse(t, 0.10, 0.39);
            let rake = pulse(t, 0.31, 0.69);
            let trail = pulse(t, 0.50, 0.90);
            pose[HEAD].rotation *= Quat::from_rotation_x(0.11 * gather - 0.08 * rake);
            pose[LEFT].rotation *= Quat::from_rotation_x(-0.25 * rake)
                * Quat::from_rotation_y(0.15 * gather);
            pose[RIGHT].rotation *= Quat::from_rotation_x(-0.13 * trail);
            pose[LEFT_TIP].rotation *= Quat::from_rotation_x(0.17 * trail);
            pose[CREST].rotation *= Quat::from_rotation_z(-0.09 * trail);
            pose[RIGHT_CREST].rotation *= Quat::from_rotation_z(0.11 * trail);
        }
        _ => {}
    }
}

fn hit(style: Gesture, mode: Gait, t: f32, pose: &mut Pose) {
    // Let an impact propagate from the chest to the face and then the tips.
    let lean = -pulse(t, 0., 0.51) + 0.26 * pulse(t, 0.41, 0.91);
    let echo = -pulse(t, 0.08, 0.67) + 0.24 * pulse(t, 0.56, 1.);
    let (pitch, rise, turn, spread) = match style {
        Gesture::Blossom | Gesture::Swirl => (0.15, 0.048, 0.31, 0.34),
        Gesture::Stalk | Gesture::Sniff => (0.27, -0.037, 0.092, 0.19),
        Gesture::Charge => (0.31, -0.065, 0.073, 0.13),
        Gesture::Paddle | Gesture::Drum => (0.17, 0.029, -0.29, 0.22),
        Gesture::Glide | Gesture::Burst | Gesture::Flutter => (0.23, 0.042, 0.16, 0.46),
        Gesture::Ripple | Gesture::Drift => (0.19, 0.026, 0.25, 0.20),
        Gesture::Call | Gesture::Spring => (0.092, 0.079, 0.074, 0.31),
        Gesture::Shield => (0.11, -0.018, -0.088, -0.21),
        Gesture::Scan | Gesture::Watch => (0.18, 0.015, 0.16, 0.25),
    };
    let dip = rise * lean;
    let wind = turn * (lean - 0.36 * echo);
    let torque = 0.18 * (lean - echo);
    pose[BODY].translation = Vec3::new(0.12 * wind, dip, 0.083 * lean);
    pose[BODY].rotation = Quat::from_rotation_x(0.17 * lean)
        * Quat::from_rotation_y(wind)
        * Quat::from_rotation_z(torque);
    pose[HEAD].translation = Vec3::new(0.21 * wind, 1.12 * dip, 0.172 * lean);
    pose[HEAD].rotation = Quat::from_rotation_x(pitch * lean)
        * Quat::from_rotation_y(-0.68 * wind)
        * Quat::from_rotation_z(-0.59 * torque);
    for (arm, tip, tuft, sign) in [
        (LEFT, LEFT_TIP, CREST, -1.),
        (RIGHT, RIGHT_TIP, RIGHT_CREST, 1.),
    ] {
        let reach = match style {
            Gesture::Paddle | Gesture::Drum => 0.106 * (lean - sign * echo),
            Gesture::Shield => 0.157 * lean,
            _ => 0.071 * (lean - sign * echo),
        };
        pose[arm].translation = Vec3::new(sign * 0.027 * lean, dip, reach);
        pose[arm].rotation =
            Quat::from_rotation_z(sign * spread * lean) * Quat::from_rotation_y(0.20 * echo);
        pose[tip].rotation = Quat::from_rotation_z(sign * 0.33 * (echo - lean))
            * Quat::from_rotation_x(-0.18 * echo);
        pose[tuft].translation.z += 0.027 * echo;
        pose[tuft].rotation = Quat::from_rotation_x(0.23 * (echo - lean))
            * Quat::from_rotation_z(-0.15 * echo + sign * 0.17 * torque);
    }
    if matches!(mode, Gait::Wing | Gait::Hover | Gait::Swim) {
        for joint in [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND] {
            pose[joint].translation.z = 0.098 * echo;
            pose[joint].translation.y = 0.05 * lean;
        }
    }
}

pub(super) fn animation(
    name: &str,
    mode: Gait,
    half_width: f32,
    clip: Clip,
    joints: &[Joint],
) -> SpeciesClip {
    let style = gesture(name, mode);
    let gaze = Gaze::for_species(name);
    let duration = match clip {
        Clip::Idle => {
            let tempo = match style {
                Gesture::Flutter => 2.83,
                Gesture::Glide => 3.41,
                Gesture::Burst => 3.02,
                Gesture::Spring | Gesture::Drum => 3.91,
                Gesture::Charge | Gesture::Shield => 6.12,
                Gesture::Swirl | Gesture::Drift => 5.72,
                Gesture::Stalk | Gesture::Sniff | Gesture::Ripple => 4.65,
                _ => 5.19,
            };
            tempo * (0.90 + 0.24 * half_width.clamp(0.2, 1.))
        }
        Clip::Attack => 0.58,
        Clip::Hit => 0.38,
    };
    let steps = if clip == Clip::Idle { 96 } else { 32 };
    let mut times = Vec::with_capacity(steps + 1);
    let mut rotations = Vec::with_capacity(JOINTS - 1);
    let mut offsets = Vec::with_capacity(JOINTS - 1);
    for _ in 1..JOINTS {
        rotations.push(Vec::with_capacity(steps + 1));
        offsets.push(Vec::with_capacity(steps + 1));
    }
    for tick in 0..=steps {
        let t = tick as f32 / steps as f32;
        times.push(t * duration);
        let mut pose = [Transform::IDENTITY; JOINTS];
        // A one-shot needs three coincident controls at each end to leave
        // and return to bind at rest. The sampler repeats the outer one.
        let padding = if clip == Clip::Idle { 0 } else { 1 };
        if tick > padding && tick < steps - padding {
            match clip {
                Clip::Idle => {
                    idle(style, mode, t, joints[HEAD].bind.translation.y, &mut pose);
                    match name {
                        "pouchid" => pouchid_peek(t, &mut pose),
                        "slipperina" => slipperina_step(t, &mut pose),
                        "cyprielle" => cyprielle_sweep(t, &mut pose),
                        "kettlurk" => kettlurk_roll(t, &mut pose),
                        _ => details(name, t, &mut pose),
                    }
                    attention(gaze, mode, t, &mut pose);
                }
                Clip::Attack => {
                    strikes::strike(style, mode, t, joints, &mut pose);
                    forest_legend_strike(name, t, &mut pose);
                }
                Clip::Hit => hit(style, mode, t, &mut pose),
            }
            connect(joints, &mut pose);
            if clip == Clip::Hit && matches!(mode, Gait::Wing | Gait::Hover | Gait::Swim) {
                let rise = 0.14 * pulse(t, 0., 0.51)
                    + 0.09 * pulse(t, 0.08, 0.72)
                    + 0.028 * pulse(t, 0.49, 1.);
                for joint in &mut pose[1..] {
                    joint.translation.y += rise;
                }
            }
        }
        for (i, joint) in pose[1..].iter().enumerate() {
            debug_assert!(joint.rotation.w > 0.);
            rotations[i].push(joint.rotation.normalize());
            offsets[i].push(joint.translation);
        }
    }
    if clip == Clip::Idle {
        // Mirror the first and last cubic spans through neutral. They share
        // a tangent, so even the fastest wingbeat crosses bind at full speed.
        let floating = matches!(mode, Gait::Swim | Gait::Hover);
        for (rotation, offset) in rotations.iter_mut().zip(&mut offsets) {
            for i in 1..=2 {
                let mut velocity = (offset[i] - offset[steps - i]) * 0.5;
                let mut tangent = rotation[i]
                    .slerp(rotation[steps - i].conjugate(), 0.5)
                    .normalize();
                if floating {
                    // A fin or trailing tip can touch the floor at bind.
                    // Only lateral drift and yaw can cross it at speed.
                    velocity.y = 0.;
                    tangent = Quat::from_xyzw(0., tangent.y, 0., tangent.w).normalize();
                }
                offset[i] = velocity;
                offset[steps - i] = -velocity;
                rotation[i] = tangent;
                rotation[steps - i] = tangent.conjugate();
            }
        }
    }
    SpeciesClip {
        name: format!("{name}.{}", clip.suffix()),
        duration,
        loop_suggested: clip == Clip::Idle,
        cue_relative: clip != Clip::Idle,
        extras: String::new(),
        times,
        rotations,
        offsets,
    }
}

/// Sample the regional joints with a uniform cubic B-spline. All four
/// coefficients are nonnegative and sum to one, keeping offsets inside the
/// control hull. Rotations share the identity hemisphere, so normalizing
/// their weighted sum stays inside the largest angle used by the camera fit.
pub(in crate::species_rig) fn sample_gesture(
    clip: &SpeciesClip,
    cue: Clip,
    left: usize,
    t: f32,
    pose: &mut [Transform],
) {
    let last = clip.times.len() - 1;
    let before = if left == 0 && clip.loop_suggested {
        last - 1
    } else {
        left.saturating_sub(1)
    };
    let after = if left + 2 > last && clip.loop_suggested {
        1
    } else {
        (left + 2).min(last)
    };
    let right = left + 1;
    let u = 1. - t;
    let a = u * u * u / 6.;
    let b = (4. - 3. * t * t * (2. - t)) / 6.;
    let c = (4. - 3. * u * u * (2. - u)) / 6.;
    let d = t * t * t / 6.;
    for (i, joint) in pose[1..JOINTS].iter_mut().enumerate() {
        let v = &clip.offsets[i];
        let q = &clip.rotations[i];
        joint.translation += v[before] * a + v[left] * b + v[right] * c + v[after] * d;
        joint.rotation = (q[before] * a + q[left] * b + q[right] * c + q[after] * d).normalize();
    }
    let phase = (left as f32 + t) / last as f32;
    super::expression::sample(cue, phase, clip.duration, pose);
    if clip.name.starts_with("whitewhirl.") {
        pose[BRUSH].rotation = whitewhirl_streamer(cue, phase);
    }
}

// An adult snow bunting banks into a gust: the three long weather vanes
// catch up after the wing fans brake. Preserve the body-local attachment
// and the source's original move/HP clocks, but avoid a rigid tail or
// generic mammalian wag. Pitch only raises the low feathers off the floor.
fn whitewhirl_streamer(cue: Clip, t: f32) -> Quat {
    let (yaw, pitch, roll) = match cue {
        Clip::Idle => {
            // Four broad wing beats in Glide; the tail makes two slower,
            // delayed cross-current adjustments rather than echoing each flap.
            let wind = (TAU * 2. * t).sin();
            let late = pulse(t, 0.24, 0.68);
            let turn = (TAU * t).sin();
            (-0.22 * wind + 0.09 * late,
             0.16 * turn * turn + 0.04 * late,
             0.09 * wind)
        }
        Clip::Attack => {
            let catch = pulse(t, 0.08, 0.44);
            let fan = pulse(t, 0.29, 0.70);
            let settle = pulse(t, 0.56, 0.97);
            (-0.33 * catch + 0.24 * fan - 0.08 * settle,
             0.12 * catch + 0.24 * fan,
             0.12 * (fan - catch))
        }
        Clip::Hit => {
            let recoil = pulse(t, 0.04, 0.50);
            let recover = pulse(t, 0.31, 0.94);
            (0.26 * recoil - 0.18 * recover,
             0.18 * recoil + 0.07 * recover,
             -0.12 * recoil)
        }
    };
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll)
}

#[cfg(test)]
mod tests {
    use super::super::tests as fixtures;
    use crate::species_rig::{Clip, Playback};
    use bevy::prelude::Transform;

    #[test]
    fn orchid_dance_keeps_one_root_planted_and_passes_the_wave_between_vines() {
        let dancer = fixtures::fixture("slipperina");
        let mut pose = vec![Transform::IDENTITY; dancer.joints.len()];
        dancer
            .sample_into(
                Clip::Idle,
                0.31 * dancer.clip(Clip::Idle).duration,
                Playback::Loop,
                &mut pose,
            )
            .expect("raised slipper");
        assert_eq!(pose[super::LEFT_FOOT], dancer.joints[super::LEFT_FOOT].bind);
        assert!(
            pose[super::RIGHT_FOOT].translation.y
                > dancer.joints[super::RIGHT_FOOT].bind.translation.y + 0.05
        );
        let dancer = fixtures::fixture("cyprielle");
        pose.resize(dancer.joints.len(), Transform::IDENTITY);
        for (phase, leading, trailing) in [
            (0.34, super::LEFT, super::RIGHT),
            (0.66, super::RIGHT, super::LEFT),
        ] {
            dancer
                .sample_into(
                    Clip::Idle,
                    phase * dancer.clip(Clip::Idle).duration,
                    Playback::Loop,
                    &mut pose,
                )
                .expect("vine sweep");
            assert!(pose[leading].rotation.y.abs() > 0.17);
            assert!(pose[trailing].rotation.y.abs() < 0.03);
        }
    }

    #[test]
    fn drummers_alternate_hands_before_the_shared_downbeat() {
        let rig = fixtures::fixture("boomruff");
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for (phase, left, right) in [(0.36, true, false), (0.49, false, true), (0.77, true, true)] {
            rig.sample_into(
                Clip::Idle,
                phase * rig.clip(Clip::Idle).duration,
                Playback::Loop,
                &mut pose,
            )
            .expect("idle beat");
            assert_eq!(pose[super::LEFT].rotation.x < -0.13, left);
            assert_eq!(pose[super::RIGHT].rotation.x < -0.13, right);
        }
    }

    #[test]
    fn forest_legends_have_distinct_deliberate_weight_bearing_motion() {
        for name in ["bunjant", "vergloom"] {
            let rig = fixtures::fixture(name);
            for cue in [Clip::Idle, Clip::Attack] {
                let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
                for phase in [0.21, 0.31, 0.48, 0.66, 0.85] {
                    rig.sample_into(cue, phase * rig.clip(cue).duration, Playback::Clamp, &mut pose)
                        .expect("native rooted forest guardian");
                    for foot in [super::LEFT_FOOT, super::RIGHT_FOOT] {
                        assert_eq!(pose[foot], rig.joints[foot].bind, "{name} root must stay planted");
                    }
                }
            }
            assert_eq!(rig.clip(Clip::Attack).duration, 0.58);
            assert_eq!(rig.clip(Clip::Hit).duration, 0.38);
        }
        let mut first = [Transform::IDENTITY; super::JOINTS];
        let mut second = first;
        super::details("bunjant", 0.315, &mut first);
        super::details("bunjant", 0.675, &mut second);
        assert!(first[super::LEFT_TIP].rotation.y.abs() > 0.13);
        assert!(first[super::RIGHT_TIP].rotation.y.abs() < 0.01);
        assert!(second[super::RIGHT_TIP].rotation.y.abs() > 0.13);
        assert!(second[super::LEFT_TIP].rotation.y.abs() < 0.01);
        let mut cryptid = [Transform::IDENTITY; super::JOINTS];
        super::details("vergloom", 0.365, &mut cryptid);
        assert!(cryptid[super::BODY].translation.y < -0.04);
        assert!(cryptid[super::LEFT].translation.z > 0.02);
    }

    #[test]
    fn wingbeats_and_reactions_keep_velocity_across_control_times() {
        for name in ["rustlebee", "hushbat", "cyprielle", "kindlit", "voyagear"] {
            let rig = fixtures::fixture(name);
            for clip in Clip::ALL {
                let controls = rig.clip(clip);
                let playback = if controls.loop_suggested {
                    Playback::Loop
                } else {
                    Playback::Clamp
                };
                let sample = |seconds| {
                    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
                    rig.sample_into(clip, seconds, playback, &mut pose)
                        .expect("regional sample");
                    pose
                };
                // A linear segment changes velocity abruptly at a key. Probe
                // both sides, including the bind seam and cue endpoints.
                let delta = controls.times[1] * 0.002;
                for &time in &controls.times {
                    let before = sample(time - delta);
                    let at = sample(time);
                    let after = sample(time + delta);
                    for (i, joint) in at.iter().enumerate() {
                        let incoming = joint.rotation * before[i].rotation.conjugate();
                        let outgoing = after[i].rotation * joint.rotation.conjugate();
                        assert!(
                            incoming.abs_diff_eq(outgoing, 0.000015),
                            "{name} {clip:?} pivot {i} changed angular velocity at {time}"
                        );
                        let approach = joint.translation - before[i].translation;
                        let departure = after[i].translation - joint.translation;
                        assert!(
                            approach.abs_diff_eq(departure, 0.000015),
                            "{name} {clip:?} pivot {i} changed velocity at {time}"
                        );
                    }
                }
            }
        }
    }
}
