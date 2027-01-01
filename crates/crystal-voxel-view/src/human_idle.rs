//! Quiet standing poses, independent of the supplied crouched combat Idle.
//! Only the weighted skin moves; actor position and facing remain authoritative.
pub(crate) mod arm_reach;
pub(crate) mod battle_portrait;
mod field_personality;
mod stance;

use self::battle_portrait::BattlePortrait;
use crate::new_bark_actors::town_props;
use crate::new_bark_actors::trainer_motion::{Gesture, TrainerPose};
use crate::{
    human_locomotion::{HumanLocomotion, REFERENCE_HEIGHT, rotate_world, stance_ankle, world},
    new_bark_actors::character_meshes::CharacterKind,
    open_people::PersonRig,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
struct Manner {
    stance: stance::Stance,
    player: bool,
    period: f32,
    sway: f32,
    lean: f32,
    glance: f32,
    arm_space: f32,
    forearm_space: f32,
    arm_forward: f32,
    #[cfg(any(test, all(feature = "people-review", not(target_arch = "wasm32"))))]
    elbow_tuck: f32,
    elbow: [f32; 2],
    stagger: f32,
    chest_pitch: f32,
    head_pitch: f32,
}

fn manner(kind: CharacterKind) -> Manner {
    use CharacterKind::*;
    let mut m = Manner {
        stance: stance::Stance::default(),
        player: false,
        period: 5.2,
        sway: 0.009,
        lean: 0.015,
        glance: 0.12,
        arm_space: 0.146,
        forearm_space: 0.025,
        arm_forward: -0.078,
        #[cfg(any(test, all(feature = "people-review", not(target_arch = "wasm32"))))]
        elbow_tuck: 0.,
        elbow: [0.13, 0.18],
        stagger: 0.018,
        chest_pitch: 0.,
        head_pitch: 0.,
    };
    match kind {
        Northstar(model) => {
            let look = model.look();
            let roomy = look.width > 1.08 || model.long_coat();
            m.arm_space = if roomy { 0.274 } else { 0.226 };
            m.forearm_space = if roomy { 0.055 } else { 0.007 };
            // Let the elbow sit behind the shoulder line. The forearm
            // returns forward to the side seam instead of hanging rigidly.
            m.arm_forward = if model.long_coat() { -0.044 } else { -0.097 };
            m.period = if look.height < 1.22 { 3.9 } else { 5.4 };
            m.elbow = [0.18, 0.25];
            if matches!(model.source(), "mn_player_m" | "mn_player_f") {
                // A relaxed trail stance. Keep the upper arms off the coat
                // and bend each forearm independently beside the pack straps.
                m.player = true;
                m.arm_space = 0.255;
                m.arm_forward = -0.105;
                m.forearm_space = -0.035;
                m.elbow = [0.43, 0.29];
                m.lean = 0.026;
                m.stagger = 0.028;
                m.period = 4.3;
            }
        }
        Youngster | StandingYoungster | BugCatcher | GameboyKid | Twin | Bugsy => {
            m.period = 3.7;
            m.sway = 0.017;
            m.glance = 0.22;
            m.elbow = [0.20, 0.11];
            m.stagger = 0.035;
        }
        Mom | RedsMom | Daisy | Teacher | PokefanF => {
            m.period = 5.8;
            m.lean = -0.018;
            m.glance = 0.15;
            m.elbow = [0.15, 0.26];
        }
        Nurse | Receptionist | LinkReceptionist | OldLinkReceptionist | Clerk | Officer => {
            m.period = 6.0;
            m.sway = 0.005;
            m.lean = 0.0;
            m.glance = 0.08;
            m.elbow = [0.16, 0.16];
            m.stagger = 0.0;
        }
        Elm | Oak | Scientist | Bill | SuperNerd | Pharmacist => {
            m.period = 5.5;
            m.lean = -0.025;
            m.glance = 0.19;
            m.elbow = [0.12, 0.34];
        }
        Elder | Gramps | Granny | Pryce | Kurt | KurtOutside | Sage | Blaine | Gentleman => {
            m.period = 6.6;
            m.sway = 0.006;
            m.lean = 0.025;
            m.glance = 0.09;
            m.elbow = [0.20, 0.24];
            m.stagger = 0.01;
        }
        Rival | Blue | Cal | CooltrainerM | CooltrainerF | Karen | Clair | Rocker => {
            m.period = 4.8;
            m.sway = 0.012;
            m.lean = 0.035;
            m.elbow = [0.24, 0.10];
            m.stagger = 0.030;
        }
        Biker | BlackBelt | Bruno | Chuck | Brock | Surge | Sailor | Captain | PokefanM
        | Outdoorsman => {
            m.period = 5.7;
            m.sway = 0.007;
            m.arm_space = 0.19;
            m.elbow = [0.13, 0.16];
            m.stagger = 0.025;
        }
        Beauty | Lass | KimonoGirl | Erika | Jasmine | Sabrina | Will | Morty => {
            m.period = 6.1;
            m.sway = 0.006;
            m.lean = -0.018;
            m.elbow = [0.14, 0.20];
            m.stagger = 0.012;
        }
        Trainer | TrainerFemale | Red | Fisher | FishingGuru | Falkner | Janine | Koga | Lance
        | Misty | GymGuide | Rocket | RocketGirl | SwimmerGirl | SwimmerGuy | UnusedGuy
        | Whitney => {}
    }
    let look = crate::npc_appearance::look(kind);
    if crate::garment_body::hem(look).is_some() || look.costume == "coat" {
        // Bring the palms forward of the fabric and preserve each
        // character's asymmetric elbow bends.
        m.arm_space = m.arm_space.max(0.20);
        m.forearm_space = 0.09;
        m.arm_forward = 0.14;
        for elbow in &mut m.elbow {
            *elbow += 0.20;
        }
        // The swivel remains an offline study. A uniform correction folds
        // wide hanging sleeves into the sash and twists the shoulder root.
        #[cfg(all(feature = "people-review", not(target_arch = "wasm32")))]
        if let Ok(value) = std::env::var("CRYSTAL_PEOPLE_REVIEW_IDLE_ELBOW_TUCK") {
            m.elbow_tuck = value.parse().expect("idle elbow tuck must be numeric");
            assert!(m.elbow_tuck.is_finite() && (0.0..=1.0).contains(&m.elbow_tuck));
        }
    }
    m
}

/// Aim the arms once in the upright bind pose. A standing hand can rest
/// across the body, but using that bend plane for a deeper running flex
/// sends the wrist through the belt. Keep the hinge facing forward with a
/// small inward angle, leaving room for the actual sleeves and load.
pub(super) fn stride_arms(
    rig: &PersonRig,
    kind: CharacterKind,
    arms: [[usize; 3]; 2],
    pose: &mut [Transform],
) {
    let m = manner(kind);
    let clearance = 0.105 + 0.61 * m.arm_space + 0.45 * m.forearm_space;
    for (side, [upper, lower, wrist]) in arms.into_iter().enumerate() {
        let sign = if side == 0 { 1. } else { -1. };
        let bend = 0.19 + 0.32 * m.elbow[side];
        let arm = Vec3::new(sign * clearance, -1., -0.5 * bend).normalize();
        let forward = Vec3::new(-sign * 0.19, 0., 1.);
        let tangent = (forward - arm * arm.dot(forward)).normalize();
        let forearm = arm * bend.cos() + tangent * bend.sin();
        aim(rig, pose, upper, lower, arm);
        aim(rig, pose, lower, wrist, forearm);
    }
}

pub(crate) struct HumanIdle {
    straps: [Option<arm_reach::Target>; 2],
    portrait: Option<BattlePortrait>,
    rest: Vec<Transform>,
    feet: [(Vec3, Quat); 2],
    battle_feet: [(Vec3, Quat); 2],
    arms: [[usize; 3]; 2],
    hips: Vec3,
    width: f32,
    manner: Manner,
    battle_manner: Manner,
    phase: f32,
    hands: crate::hand_pose::Hands,
}

impl HumanIdle {
    /// Close the fitted digits after placing the wrists on a rigid grip.
    pub(crate) fn grasp_handle(&self, pose: &mut [Transform]) {
        self.hands.sample(0.80, 0., pose);
    }

    pub(crate) fn new(rig: &PersonRig, kind: CharacterKind) -> Self {
        let rest = rig.nodes.clone();
        let hips = world(rig, &rest, rig.skin_nodes[rig.hips_joint]).transform_point3(Vec3::ZERO);
        let units = rig.height / REFERENCE_HEIGHT;
        let battle_manner = manner(kind);
        let mut manner = battle_manner;
        // Keep field body language separate from the combat and prop controls.
        if let CharacterKind::Northstar(model) = kind {
            if let Some(p) = field_personality::for_source(model.source()) {
                manner.period = p.period;
                manner.sway = p.sway;
                manner.lean = p.lean;
                manner.glance = p.glance;
                // Preserve costume clearance already encoded by manner().
                let clearance = [manner.elbow[0] - 0.18, manner.elbow[1] - 0.25];
                manner.elbow = std::array::from_fn(|side| (p.elbow[side] + clearance[side].max(0.)).min(0.45));
                manner.chest_pitch = p.chest_pitch;
                manner.head_pitch = p.head_pitch;
            }
            manner.stance = stance::Stance::new(rig, model.design(), manner.elbow, manner.lean);
        }
        let mut battle_feet = std::array::from_fn(|side| {
            let shin = rig.skin_nodes[rig.leg_joints[side][1]];
            let foot = *rig
                .skin_nodes
                .iter()
                .find(|&&n| rig.parents[n] == Some(shin))
                .expect("human shin requires a foot");
            let (_, rotation, _) = world(rig, &rest, foot).to_scale_rotation_translation();
            let sign = if side == 0 { 1. } else { -1. };
            // Keep both soles level. A small turnout opens the stance
            // without pitching the shoe or moving the planted ankle.
            let mut point = stance_ankle(rig, hips, foot, sign);
            if manner.player {
                point.x += sign * 0.022 * units;
            }
            point.z += sign * manner.stagger * units;
            let rotation = if matches!(kind, CharacterKind::Northstar(_)) {
                let turnout = if manner.player { 0.148 } else { 0.096 };
                Quat::from_rotation_y(sign * turnout) * rotation
            } else {
                rotation
            };
            (point, rotation)
        });
        let mut feet = battle_feet;
        if battle_manner.player {
            // Start staggered. The front shoe steps farther out once
            // the rear leg takes the weight of the throw.
            battle_feet[0].0.z += 0.142 * units;
            battle_feet[1].0.z -= 0.089 * units;
        }
        if let CharacterKind::Northstar(model) = kind {
            stance::plant(model.design().semantic_source(), manner.stance.support, units, &mut feet);
        }
        let arms = rig.arm_chains();
        // Stable source identity, not process-random hashing. Instance clocks
        // add their own offset in the world renderer, so crowds do not breathe
        // or look around in unison, including actors sharing a body rig.
        let look = crate::npc_appearance::look(kind);
        let seed = look
            .texture_key
            .bytes()
            .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
        Self {
            straps: [None; 2],
            portrait: BattlePortrait::for_kind(kind),
            rest,
            feet,
            battle_feet,
            arms,
            hips,
            width: look.width,
            manner,
            battle_manner,
            phase: (seed % 997) as f32 / 997. * TAU,
            hands: crate::hand_pose::Hands::new(rig, kind),
        }
    }

    pub(crate) fn with_straps(mut self, straps: [Option<arm_reach::Target>; 2]) -> Self {
        self.manner.stance.strap = self.manner.stance.strap.filter(|&side| straps[side].is_some());
        self.straps = straps;
        self
    }

    pub(crate) fn sample(
        &self,
        rig: &PersonRig,
        gait: &HumanLocomotion,
        seconds: f32,
        pose: &mut [Transform],
    ) {
        self.sample_field(rig, gait, seconds, None, pose);
    }

    fn breathing_phase(&self, seconds: f32, period: f32) -> f32 {
        seconds.rem_euclid(period) / period * TAU + self.phase
    }

    /// Seconds since the rib cage began to settle on this breath.
    pub(crate) fn exhalation(&self, seconds: f32) -> f32 {
        let period = self.manner.period;
        (self.breathing_phase(seconds, period) - 1.58).rem_euclid(TAU) * period / TAU
    }

    /// Fit optional field gestures to the standing rig before solving either
    /// knee. Walking can then blend the actual ankle targets from both poses.
    /// Return the fraction of horizontal iris travel relative to this head pose.
    pub(crate) fn sample_field(
        &self,
        rig: &PersonRig,
        gait: &HumanLocomotion,
        seconds: f32,
        trainer: Option<TrainerPose>,
        pose: &mut [Transform],
    ) -> f32 {
        pose.copy_from_slice(&self.rest);
        let (m, mut feet) = if trainer.is_some_and(TrainerPose::is_battle) {
            (self.battle_manner, self.battle_feet)
        } else {
            (self.manner, self.feet)
        };
        // Separate slow clocks give breathing, weight transfer and occasional
        // glances their own rhythm. No large bob, knee pumping or root travel.
        let breathing_phase = self.breathing_phase(seconds, m.period);
        // Inhale progressively, pause briefly; exhale more softly. Unlike
        // a uniform bob, ribcage and relaxed hands respond at different times.
        let breath = breathing_phase.sin() * 0.87 + (2. * breathing_phase - 0.65).sin() * 0.13;
        let release = (breathing_phase - 0.24).sin();
        let shift = (seconds.rem_euclid(13.0) / 13.0 * TAU + self.phase).sin();
        let units = rig.height / REFERENCE_HEIGHT;
        let mut gesture = if let Some(trainer) = trainer {
            trainer.place_feet(self.width, units, &mut feet);
            trainer.gesture(seconds, m.period, self.phase, m.glance)
        } else {
            let glance_phase = seconds.rem_euclid(17.0) / 17.0 * TAU + self.phase;
            let look = glance_phase.sin().powi(5) * m.glance;
            Gesture {
                look,
                shoulder: look * 0.12,
                ..Default::default()
            }
        };
        let portrait = self
            .portrait
            .filter(|_| trainer.is_some_and(TrainerPose::is_opponent));
        if let Some(staging) = portrait {
            staging.plant(self.hips, &mut feet);
            staging.direct(&mut gesture);
            gesture.dip += staging.crouch / units;
        }
        let hips = rig.skin_nodes[rig.hips_joint];
        let parent = rig.parents[hips]
            .map(|p| world(rig, pose, p))
            .unwrap_or(Mat4::IDENTITY);
        let quiet = trainer.map_or(1., TrainerPose::at_rest);
        let hold = trainer.map_or(1., TrainerPose::hold_prop);
        let freedom = if m.stance.support != 0. {
            trainer.map_or(1., TrainerPose::standing)
        } else {
            quiet
        };
        m.stance.direct(&mut gesture, quiet, hold);
        // The back leg carries the pack. Turn the pelvis toward the free
        // knee and let the rib cage counter it. Keep the feet where the
        // last step put them even when the character looks over a shoulder.
        let support = m.stance.support * freedom;
        let delivery = trainer.and_then(TrainerPose::delivery);
        if let Some(action) = delivery {
            feet[0].0 += action.step * units;
            gait.lift_heel(&mut feet, 1, action.heel);
        }
        let carry = support.abs();
        let bias = m.lean * (1. - carry) + 0.054 * support;
        let transfer = bias + m.sway * shift + gesture.shift;
        let offset = Vec3::new(
            transfer * units,
            (-0.008 + 0.011 * freedom + 0.025 * carry + 0.0015 * breath - gesture.dip) * units,
            (delivery.map_or(0., |d| d.forward) - 0.036 * carry) * units,
        );
        // Let the loaded shoulder turn a little as the weight transfers.
        // The neck cancels that yaw, so the gaze still follows the visitor.
        // Keep planted feet, spoken cues and carried props independent.
        let settle_yaw = freedom * (m.stance.turn + 0.83 * gesture.shift + 0.009 * release);
        // Let the free hip drop as weight settles over the other foot.
        // Counter-rotate above the waist, keeping the eye line and hands
        // independent of this tilt. Both feet are planted after the shift.
        let hip_tilt = (transfer * (0.73 + 0.41 * carry)).clamp(-0.074, 0.074) * freedom;
        let turn = 0.113 * support + delivery.map_or(0., |d| d.hip_turn);
        let pelvis = Quat::from_rotation_z(hip_tilt) * Quat::from_rotation_y(turn);
        let center = gait.idle_hips(self.hips + offset, pelvis, &feet, units);
        pose[hips].translation = parent.inverse().transform_point3(center);
        rotate_world(rig, pose, hips, pelvis);
        gait.turn_chest(
            rig,
            pose,
            Quat::from_euler(
                EulerRot::YXZ,
                gesture.shoulder + settle_yaw,
                m.chest_pitch + breath * 0.014 + 0.052 * carry + gesture.incline
                    + delivery.map_or(0., |d| d.lean),
                -transfer * 0.28 + gesture.shift * 0.49 - support * 0.069,
            ) * pelvis.inverse(),
        );
        // In the field the player normally has a TrainerPose, even when
        // standing quietly. Let the eyes clear the brim between actions.
        let occupied = gesture
            .reach
            .into_iter()
            .chain(gesture.signal)
            .fold(0., f32::max);
        let relaxed = freedom * (1. - occupied.clamp(0., 1.));
        let gaze = if m.player && trainer.is_none() {
            -0.104
        } else if m.player {
            -0.008 - 0.070 * relaxed
        } else {
            -0.008
        };
        rotate_world(
            rig,
            pose,
            rig.skin_nodes[rig.head_joint],
            Quat::from_euler(
                EulerRot::YXZ,
                gesture.look - settle_yaw,
                gaze + m.head_pitch - 0.024 * carry - breath * 0.007 + release * 0.002 + gesture.nod,
                bias * 0.30 + support * 0.043 - gesture.shift * 0.39 - relaxed * 0.089 * gesture.look,
            ),
        );
        if carry > 0. {
            let lead = 0.054 * support + 0.027 * gesture.shift;
            let settle = carry * (0.039 + 0.023 * release);
            arm_reach::shoulders(rig, pose, self.arms, [lead - settle, lead + settle]);
        }
        let palms = portrait.map(|staging| staging.palms(rig, &self.rest, pose, &gesture, breath));
        let folded = portrait.is_some_and(BattlePortrait::folded);
        for (side, &[upper, lower, wrist]) in self.arms.iter().enumerate() {
            if let Some(targets) = palms {
                let across = if folded { 0.66 } else { 0. };
                arm_reach::reach_around(rig, pose, self.arms[side], side, targets[side], across);
                // Keep the signature stance and free hand. Blend the casting
                // arm out of the portrait, then return it to its live target.
                if side == 1 && let Some(cast) = delivery {
                    let ready = [upper, lower, wrist].map(|joint| pose[joint].rotation);
                    aim(rig, pose, upper, lower, cast.arm[0]);
                    aim(rig, pose, lower, wrist, cast.arm[1]);
                    rotate_world(rig, pose, wrist, cast.wrist);
                    for (joint, start) in [upper, lower, wrist].into_iter().zip(ready) {
                        pose[joint].rotation = start.slerp(pose[joint].rotation, cast.entry);
                    }
                }
                continue;
            }
            if let Some([arm, forearm]) =
                town_props::directions(trainer, &gesture, rig, pose, self.arms[side], side)
            {
                aim(rig, pose, upper, lower, arm);
                aim(rig, pose, lower, wrist, forearm);
                continue;
            }
            let sign = if side == 0 { 1. } else { -1. };
            let drift = release * (0.012 + side as f32 * 0.002) + shift * 0.008;
            let reach = gesture.reach[side];
            let signal = gesture.signal[side];
            // Let the free arm hang off the loaded shoulder. Its elbow
            // releases after the chest and the palm follows a little later.
            let weight = (offset.x / (units * 0.055)).clamp(-1., 1.) * sign;
            let settle = (breathing_phase - 0.56 - sign * 0.08).sin();
            let elbow = relaxed * (0.052 - 0.036 * weight + 0.024 * settle);
            let hanging = 0.5 * (carry + sign * support);
            let loose = 0.5 * (carry - sign * support);
            let bend = m.elbow[side] * (1. - 0.57 * hanging) + 0.184 * loose;
            let sleeve = -0.051 * hanging + 0.043 * loose;
            let clearance = relaxed * (0.030 + 0.018 * weight);
            let opening = relaxed * m.stance.open[side];
            // Elbows hang below the shoulders and open hands rest beside the
            // thighs. Slight asymmetry conveys personality without a guard.
            let arm = Vec3::new(
                sign * (m.arm_space + opening + clearance + sleeve + 0.08 * reach + 0.14 * signal),
                -1. + 0.44 * signal,
                m.arm_forward + drift - 0.38 * elbow - 0.086 * loose + 0.07 * reach + 0.55 * signal,
            );
            let forearm = Vec3::new(
                sign * (m.forearm_space - 0.46 * opening - 0.12 * signal + 0.062 * hanging),
                -1. + 1.31 * signal,
                bend + elbow + drift + 0.38 * reach + 0.73 * signal,
            );
            let casting = delivery.filter(|_| side == 1);
            let direction = |index: usize, from: Vec3| {
                casting.map_or(from, |cast| from.normalize().lerp(cast.arm[index], cast.entry))
            };
            aim(rig, pose, upper, lower, direction(0, arm));
            aim(rig, pose, lower, wrist, direction(1, forearm));
            if relaxed > 0. {
                let turn = 0.06 + 0.024 * (breathing_phase - 0.82).sin() - 0.016 * weight;
                let twist = sign * (relaxed * turn + 0.20 * hanging - 0.092 * loose);
                let fall = 0.095 * carry + 0.14 * loose + 0.022 * carry * settle;
                rotate_world(rig, pose, wrist, Quat::from_rotation_y(twist) * Quat::from_rotation_x(fall));
            }
            if reach > 0. || signal > 0. || casting.is_some() {
                let ready = Quat::from_rotation_y(sign * (reach * 0.16 + signal * 0.28))
                    * Quat::from_rotation_x(signal * 0.24);
                let hand = casting.map_or(ready, |cast| ready.slerp(cast.wrist, cast.entry));
                rotate_world(rig, pose, wrist, hand);
            }
            #[cfg(any(test, all(feature = "people-review", not(target_arch = "wasm32"))))]
            tuck_elbow(rig, pose, upper, lower, wrist, m.elbow_tuck);
        }
        gait.plant_idle(rig, &feet, pose);
        self.hands.sample(if folded { 0.46 } else { 0. }, breath, pose);
        let (roll, unfold) = trainer.map_or((0., 0.), TrainerPose::hand_accent);
        for side in 0..2 {
            let rest = m.stance.hands[side].map(|palm| (palm, hold));
            let adjustment = self.straps[side].map(|palm| {
                if m.stance.strap == Some(side) {
                    (palm.slide(gesture.adjust[side]), hold)
                } else {
                    (palm, gesture.adjust[side])
                }
            });
            if let Some((target, amount)) = rest.or(adjustment).filter(|&(_, t)| t > 0.) {
                let grip = target.place(rig, pose, self.arms[side], side, amount);
                self.hands.sample_hand(grip, breath, Some(side), pose);
            } else if m.stance.support != 0. && roll > 0. && gesture.signal[side] > 0. {
                let cue = (2.25 * gesture.signal[side]).min(1.);
                arm_reach::present(rig, pose, self.arms[side], side, cue * roll);
                self.hands.unfurl(side, cue * unfold, pose);
            }
        }
        if let Some(side) = portrait.and_then(BattlePortrait::lead) {
            let cue = gesture.challenge;
            let roll = 0.49 * cue.open - 0.16 * cue.draw;
            arm_reach::present(rig, pose, self.arms[side], side, roll);
            self.hands.sample_hand(0.64 * cue.draw, breath, Some(side), pose);
            self.hands.unfurl(side, cue.open, pose);
        }
        if let Some(action) = delivery {
            self.hands.sample_hand(action.grip, breath, Some(1), pose);
            self.hands.unfurl(1, action.spread, pose);
        }
        gesture.iris
    }
}

/// Swivel the existing elbow plane about the shoulder-to-wrist line. The
/// wrist lies on that axis, so its position and both bone lengths stay fixed.
/// Counter-rotation at the wrist preserves the full hand/prop frame as well.
#[cfg(any(test, all(feature = "people-review", not(target_arch = "wasm32"))))]
fn tuck_elbow(
    rig: &PersonRig,
    pose: &mut [Transform],
    upper: usize,
    lower: usize,
    wrist: usize,
    strength: f32,
) {
    if strength == 0. {
        return;
    }
    let shoulder = world(rig, pose, upper).w_axis.truncate();
    let elbow = world(rig, pose, lower).w_axis.truncate();
    let (_, hand_rotation, hand) = world(rig, pose, wrist).to_scale_rotation_translation();
    let axis = (hand - shoulder).normalize();
    let radial = elbow - shoulder - axis * (elbow - shoulder).dot(axis);
    let back = Vec3::NEG_Z - axis * Vec3::NEG_Z.dot(axis);
    if radial.length_squared() < 1e-10 || back.length_squared() < 1e-10 {
        return;
    }
    let current = radial.normalize();
    let target = back.normalize();
    let angle = axis.dot(current.cross(target)).atan2(current.dot(target));
    let limit = std::f32::consts::FRAC_PI_6;
    rotate_world(
        rig,
        pose,
        upper,
        Quat::from_axis_angle(axis, angle.clamp(-limit, limit) * strength),
    );
    let next_hand_rotation = world(rig, pose, wrist).to_scale_rotation_translation().1;
    rotate_world(
        rig,
        pose,
        wrist,
        hand_rotation * next_hand_rotation.inverse(),
    );
}

fn aim(rig: &PersonRig, pose: &mut [Transform], joint: usize, child: usize, direction: Vec3) {
    // HumanIdle::new follows parents from the wrist. Both points therefore
    // share this entire chain, even after the previous joint has been aimed.
    debug_assert_eq!(rig.parents[child], Some(joint));
    let parent = rig.parents[joint]
        .map(|p| world(rig, pose, p))
        .unwrap_or(Mat4::IDENTITY);
    let base = parent * pose[joint].to_matrix();
    let tip = base * pose[child].to_matrix();
    let current = tip.transform_point3(Vec3::ZERO) - base.transform_point3(Vec3::ZERO);
    let delta = Quat::from_rotation_arc(current.normalize(), direction.normalize());
    let rotation = parent.to_scale_rotation_translation().1;
    pose[joint].rotation =
        (rotation.inverse() * delta * rotation * pose[joint].rotation).normalize();
}

#[cfg(any(test, feature = "people-review"))]
pub(crate) mod validation {
    use super::*;

    pub(crate) fn validate() {
        standing_weight_stays_over_the_middle_of_the_actual_soles();
        #[cfg(not(target_arch = "wasm32"))]
        tucked_elbows_keep_hands_and_prop_frames_while_preserving_the_original_bend();
        relaxed_idle_keeps_every_identity_upright_grounded_and_continuous();
        relaxed_idle_skin_and_walk_transitions_stay_above_floor_and_inside_bounds();
    }

    #[cfg_attr(test, test)]
    #[cfg_attr(test, ignore = "requires supplied human rigs")]
    fn standing_weight_stays_over_the_middle_of_the_actual_soles() {
        use crate::new_bark_actors::character_meshes::SOURCE_KINDS;
        let mut poses = 0;
        let mut support_range = Vec2::new(f32::INFINITY, f32::NEG_INFINITY);
        for kind in SOURCE_KINDS
            .iter()
            .map(|&(_, k)| k)
            .chain([CharacterKind::Outdoorsman])
        {
            let rig = crate::open_people::get(crate::npc_appearance::look(kind).base).unwrap();
            let gait = HumanLocomotion::for_character(rig, kind);
            let idle = HumanIdle::new(rig, kind);
            let units = rig.height / REFERENCE_HEIGHT;
            let foot_nodes = rig.leg_joints.map(|leg| {
                let shin = rig.skin_nodes[leg[1]];
                *rig.skin_nodes
                    .iter()
                    .find(|&&n| rig.parents[n] == Some(shin))
                    .unwrap()
            });
            let foot_joints: Vec<_> = rig
                .skin_nodes
                .iter()
                .enumerate()
                .filter_map(|(j, &node)| {
                    let mut ancestor = Some(node);
                    while let Some(n) = ancestor {
                        if foot_nodes.contains(&n) {
                            return Some(j as u16);
                        }
                        ancestor = rig.parents[n];
                    }
                    None
                })
                .collect();
            // Measure the actual heel-to-toe contact surface, including the
            // toe bones. Checking ankle/hip alignment alone missed this bug.
            let sole: Vec<_> = rig
                .mesh
                .positions
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let attached: f32 = (0..4)
                        .filter(|&w| foot_joints.contains(&rig.ids[i][w]))
                        .map(|w| rig.weights[i][w])
                        .sum();
                    (p[1] <= rig.floor + 0.005 * units && attached > 0.999).then_some(i)
                })
                .collect();
            assert!(sole.len() >= 8, "{kind:?}: missing actual sole samples");
            let mut pose = rig.nodes.clone();
            for frame in 0..24 {
                idle.sample(rig, &gait, frame as f32 * 0.83, &mut pose);
                let inverse = world(rig, &pose, rig.mesh_node).inverse();
                let palette: Vec<_> = rig
                    .skin_nodes
                    .iter()
                    .zip(&rig.inverse_binds)
                    .map(|(&n, bind)| inverse * world(rig, &pose, n) * *bind)
                    .collect();
                let mut rear = f32::INFINITY;
                let mut front = f32::NEG_INFINITY;
                for &i in &sole {
                    let p = Vec3::from_array(rig.mesh.positions[i]);
                    let z: f32 = (0..4)
                        .map(|w| {
                            palette[rig.ids[i][w] as usize].transform_point3(p).z
                                * rig.weights[i][w]
                        })
                        .sum();
                    rear = rear.min(z);
                    front = front.max(z);
                }
                assert!(front - rear > 0.15 * units);
                for joint in [rig.hips_joint, rig.head_joint] {
                    let z = inverse
                        .transform_point3(
                            world(rig, &pose, rig.skin_nodes[joint]).w_axis.truncate(),
                        )
                        .z;
                    let fraction = (z - rear) / (front - rear);
                    support_range.x = support_range.x.min(fraction);
                    support_range.y = support_range.y.max(fraction);
                    assert!(
                        (0.30..=0.70).contains(&fraction),
                        "{kind:?}: body rests at {fraction} of actual heel-to-toe support, frame={frame}"
                    );
                }
                poses += 1;
            }
        }
        assert_eq!(poses, 1800);
        eprintln!(
            "Standing sole balance: {poses} poses across all 75 people; hip/head support range={support_range:?}"
        );
    }

    #[cfg_attr(test, test)]
    #[cfg_attr(test, ignore = "requires supplied human rigs")]
    #[cfg(not(target_arch = "wasm32"))]
    fn tucked_elbows_keep_hands_and_prop_frames_while_preserving_the_original_bend() {
        use crate::new_bark_actors::character_meshes::SOURCE_KINDS;
        let mut corrected = 0;
        let mut poses = 0;
        let mut maximum_hand_error = 0_f32;
        for kind in SOURCE_KINDS
            .iter()
            .map(|&(_, k)| k)
            .chain([CharacterKind::Outdoorsman])
        {
            let rig = crate::open_people::get(crate::npc_appearance::look(kind).base).unwrap();
            let gait = HumanLocomotion::new(rig);
            let mut idle = HumanIdle::new(rig, kind);
            let look = crate::npc_appearance::look(kind);
            if crate::garment_body::hem(look).is_some() || look.costume == "coat" {
                idle.manner.elbow_tuck = 0.65;
            }
            let mut reference = HumanIdle::new(rig, kind);
            reference.manner.elbow_tuck = 0.;
            let mut before = rig.nodes.clone();
            let mut after = before.clone();
            let changed: Vec<_> = idle.arms.iter().flat_map(|a| [a[0], a[2]]).collect();
            for frame in 0..32 {
                let seconds = frame as f32 * 0.43;
                reference.sample(rig, &gait, seconds, &mut before);
                idle.sample(rig, &gait, seconds, &mut after);
                for i in 0..before.len() {
                    if !changed.contains(&i) {
                        assert_eq!(
                            before[i], after[i],
                            "{kind:?}: unrelated local pose changed"
                        );
                    }
                    assert_eq!(before[i].translation, after[i].translation);
                    assert_eq!(before[i].scale, after[i].scale);
                }
                for &[upper, lower, wrist] in &idle.arms {
                    let s = world(rig, &before, upper).w_axis.truncate();
                    let old = world(rig, &before, lower).w_axis.truncate();
                    let new = world(rig, &after, lower).w_axis.truncate();
                    assert!(
                        (new - s).x.abs() <= (old - s).x.abs() + 1e-5,
                        "{kind:?}: elbow moved farther out"
                    );
                    if idle.manner.elbow_tuck > 0. && (new - s).x.abs() + 0.0001 < (old - s).x.abs()
                    {
                        corrected += 1;
                    }
                    // The local forearm rotation is the original elbow bend.
                    assert_eq!(before[lower].rotation, after[lower].rotation);
                    let a = world(rig, &before, wrist).to_cols_array();
                    let z = world(rig, &after, wrist).to_cols_array();
                    let error = a
                        .iter()
                        .zip(z)
                        .map(|(a, z)| (a - z).abs())
                        .fold(0_f32, f32::max);
                    maximum_hand_error = maximum_hand_error.max(error);
                    assert!(error < 2e-5, "{kind:?}: wrist/prop frame drift {error}");
                }
                for &joint in rig.hand_joints.iter().flatten() {
                    let node = rig.skin_nodes[joint];
                    let a = world(rig, &before, node).to_cols_array();
                    let z = world(rig, &after, node).to_cols_array();
                    assert!(
                        a.iter().zip(z).all(|(a, z)| (a - z).abs() < 2e-5),
                        "{kind:?}: finger frame changed"
                    );
                }
                poses += 1;
            }
        }
        assert_eq!(poses, 2400);
        assert!(corrected > 100);
        eprintln!(
            "Idle elbow swivel: {poses} poses, {corrected} inward elbows; maximum preserved hand-frame error={maximum_hand_error}"
        );
    }

    #[cfg_attr(test, test)]
    #[cfg_attr(test, ignore = "requires supplied human rigs")]
    fn relaxed_idle_keeps_every_identity_upright_grounded_and_continuous() {
        use crate::new_bark_actors::character_meshes::SOURCE_KINDS;
        let mut signatures = std::collections::HashSet::new();
        for kind in SOURCE_KINDS
            .iter()
            .map(|&(_, k)| k)
            .chain([CharacterKind::Outdoorsman])
        {
            let rig = crate::open_people::get(crate::npc_appearance::look(kind).base).unwrap();
            let gait = HumanLocomotion::new(rig);
            let idle = HumanIdle::new(rig, kind);
            let mut pose = rig.nodes.clone();
            let mut next = pose.clone();
            let mut start = pose.clone();
            idle.sample(rig, &gait, 0., &mut start);
            let units = rig.height / REFERENCE_HEIGHT;
            // Different named characters must not receive an identical pose,
            // even when they share one rig and one general manner.
            signatures.insert(
                start
                    .iter()
                    .flat_map(|t| t.rotation.to_array().map(f32::to_bits))
                    .collect::<Vec<_>>(),
            );
            for frame in 0..96 {
                let seconds = frame as f32 * 0.43;
                idle.sample(rig, &gait, seconds, &mut pose);
                idle.sample(rig, &gait, seconds + 0.001, &mut next);
                let point = |node| world(rig, &pose, node).transform_point3(Vec3::ZERO);
                for ((t, b), n) in pose.iter().zip(&rig.nodes).zip(&next) {
                    assert!(t.translation.is_finite() && t.rotation.is_finite());
                    assert!((t.rotation.length_squared() - 1.).abs() < 1e-4);
                    assert_eq!(t.scale, b.scale, "idle must not stretch bones");
                    assert!(
                        t.rotation.angle_between(n.rotation) < 0.003,
                        "{kind:?}: idle velocity pop"
                    );
                    assert!(t.translation.distance(n.translation) < units * 0.0001);
                }
                for &[upper, lower, wrist] in &idle.arms {
                    assert!(point(upper).y > point(lower).y + 0.12 * units);
                    assert!(point(lower).y > point(wrist).y + 0.12 * units);
                    assert!(
                        point(wrist).y < point(rig.skin_nodes[rig.hips_joint]).y + 0.08 * units,
                        "{kind:?}: hands raised into a guard"
                    );
                }
                for (side, leg) in rig.leg_joints.iter().enumerate() {
                    let upper = rig.skin_nodes[leg[0]];
                    let lower = rig.skin_nodes[leg[1]];
                    let foot = *rig
                        .skin_nodes
                        .iter()
                        .find(|&&n| rig.parents[n] == Some(lower))
                        .unwrap();
                    assert!(
                        point(foot).distance(idle.feet[side].0) < 0.002,
                        "{kind:?}: planted foot moved at {seconds}: {:?} vs {:?}",
                        point(foot),
                        idle.feet[side].0
                    );
                    let length =
                        point(upper).distance(point(lower)) + point(lower).distance(point(foot));
                    let extension = (point(upper).y - point(foot).y) / length;
                    assert!(
                        extension > 0.95,
                        "{kind:?}: idle still crouches ({extension}), side={side} time={seconds}"
                    );
                }
            }
            assert!(
                start
                    .iter()
                    .zip(&pose)
                    .any(|(a, b)| a.rotation.angle_between(b.rotation) > 0.01),
                "{kind:?}: idle is frozen"
            );
            // Sampling is stateless: revisiting a time is bit exact.
            idle.sample(rig, &gait, 0., &mut pose);
            assert_eq!(start, pose);
            // Every independent clock wraps without a seam.
            for period in [idle.manner.period, 13., 17.] {
                idle.sample(rig, &gait, period - 0.001, &mut pose);
                idle.sample(rig, &gait, period + 0.001, &mut next);
                for (a, b) in pose.iter().zip(&next) {
                    assert!(
                        a.rotation.angle_between(b.rotation) < 0.003,
                        "{kind:?}: clock seam"
                    );
                }
            }
        }
        assert_eq!(
            signatures.len(),
            75,
            "each character needs an individual idle"
        );
    }

    #[cfg(test)]
    #[test]
    #[ignore = "requires supplied human rigs"]
    fn northstar_role_poses_are_grounded_and_battle_samples_are_bit_exact() {
        use crate::northstar_people::Model;
        use crystal_render_api::VisualBattleSide;

        for source in [
            "mn_rival_reed", "mn_story_jo", "mn_story_ivy", "mn_portrait_ice_enforcer",
            "mn_var_miner", "mn_var_field_ranger", "mn_var_fossil_researcher_copper",
            "mn_var_schoolboy_sand", "mn_var_ice_angler_f", "mn_var_camp_cook",
        ] {
            let kind = CharacterKind::Northstar(Model::find(source).unwrap());
            let rig = crate::open_people::get(crate::npc_appearance::look(kind).base).unwrap();
            let gait = HumanLocomotion::for_character(rig, kind);
            let role = HumanIdle::new(rig, kind);
            let mut baseline = HumanIdle::new(rig, kind);
            baseline.manner = baseline.battle_manner;
            assert_eq!(role.feet, baseline.feet, "{source}: changed field shoe targets");
            let mut actual = rig.nodes.clone();
            let mut original = actual.clone();
            let head = rig.skin_nodes[rig.head_joint];
            let chest = rig.skin_nodes[rig.chest_joint];
            let mut difference: f32 = 0.;
            for time in [0., 0.7, 1.9, 3.2, 6.] {
                role.sample(rig, &gait, time, &mut actual);
                baseline.sample(rig, &gait, time, &mut original);
                for joint in [head, chest] {
                    difference = difference.max(actual[joint].rotation.angle_between(original[joint].rotation));
                }
                for (side, leg) in rig.leg_joints.iter().enumerate() {
                    let shin = rig.skin_nodes[leg[1]];
                    let foot = rig.skin_nodes.iter().find(|&&n| rig.parents[n] == Some(shin)).copied().unwrap();
                    assert!(world(rig, &actual, foot).w_axis.truncate().distance(role.feet[side].0) < 0.002,
                        "{source}: idle shoe drifted");
                }
                for battle in [
                    TrainerPose::battle(VisualBattleSide::Enemy),
                    TrainerPose::battle(VisualBattleSide::Player),
                    TrainerPose::battle(VisualBattleSide::Player).with_throw(0.52),
                ] {
                    role.sample_field(rig, &gait, time, Some(battle), &mut actual);
                    baseline.sample_field(rig, &gait, time, Some(battle), &mut original);
                    assert_eq!(actual, original, "{source}: field personality leaked into a battle pose");
                }
            }
            assert!(difference > 0.025, "{source}: posture barely changed");
        }
    }
    #[cfg_attr(test, test)]
    #[cfg_attr(test, ignore = "requires supplied human rigs")]
    fn relaxed_idle_skin_and_walk_transitions_stay_above_floor_and_inside_bounds() {
        for kind in [
            CharacterKind::Trainer,
            CharacterKind::TrainerFemale,
            CharacterKind::Mom,
            CharacterKind::Youngster,
            CharacterKind::Officer,
            CharacterKind::Elm,
            CharacterKind::Granny,
            CharacterKind::Brock,
            CharacterKind::KimonoGirl,
            CharacterKind::Blue,
        ] {
            let rig = crate::open_people::get(crate::npc_appearance::look(kind).base).unwrap();
            let gait = HumanLocomotion::new(rig);
            let idle = HumanIdle::new(rig, kind);
            let bounds = rig.locomotion_bounds();
            let mut pose = rig.nodes.clone();
            let mut standing = pose.clone();
            let mut moving = pose.clone();
            for frame in 0..24 {
                let seconds = frame as f32 * 0.83;
                idle.sample(rig, &gait, seconds, &mut standing);
                for run in [0., 1.] {
                    gait.sample(rig, frame as f32 / 24. * TAU, run, &mut moving);
                    for weight in [0., 0.15, 0.5, 0.85, 1.] {
                        for ((p, a), b) in pose.iter_mut().zip(&standing).zip(&moving) {
                            *p = Transform {
                                translation: a.translation.lerp(b.translation, weight),
                                rotation: a.rotation.slerp(b.rotation, weight).normalize(),
                                scale: a.scale.lerp(b.scale, weight),
                            };
                        }
                        if weight > 0. {
                            gait.plant_blend(rig, &standing, &moving, weight, &mut pose);
                        }
                        let inverse = world(rig, &pose, rig.mesh_node).inverse();
                        let palette = rig
                            .skin_nodes
                            .iter()
                            .zip(&rig.inverse_binds)
                            .map(|(&n, bind)| inverse * world(rig, &pose, n) * *bind)
                            .collect::<Vec<_>>();
                        let mut floor = f32::INFINITY;
                        for ((p, ids), weights) in
                            rig.mesh.positions.iter().zip(&rig.ids).zip(&rig.weights)
                        {
                            let p = Vec3::from_array(*p);
                            let v = (0..4)
                                .map(|i| palette[ids[i] as usize].transform_point3(p) * weights[i])
                                .sum::<Vec3>();
                            assert!(
                                v.cmpge(bounds.0 - Vec3::splat(0.01)).all()
                                    && v.cmple(bounds.1 + Vec3::splat(0.01)).all(),
                                "{kind:?}: idle/step escapes culling"
                            );
                            floor = floor.min(v.y);
                        }
                        assert!(
                            floor >= rig.floor - 0.01,
                            "{kind:?}: sole below floor at {seconds}, weight={weight}, run={run}: {floor} vs {}",
                            rig.floor
                        );
                        if weight == 0. {
                            assert!(
                                floor < rig.floor + 0.02,
                                "{kind:?}: idle floats above floor"
                            );
                        }
                    }
                }
            }
        }
    }
}
