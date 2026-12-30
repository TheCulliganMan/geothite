//! Field and battle poses. All distances and angles are relative to the
//! renderer's actor transform. The published foot, facing and gait stay intact.

use std::f32::consts::{PI, TAU};

use bevy::prelude::{Quat, Vec2, Vec3};
use crystal_render_api::VisualBattleSide;

use super::Motion;
use super::town_gesture::TownGesture;
use crate::human_locomotion::footwork::{Footwork, Frame, Tracker};

#[path = "trainer_motion/secondary.rs"]
mod secondary;
use secondary::{SecondaryMotion, Swing};

fn angle(yaw: f32) -> f32 {
    (yaw + PI).rem_euclid(TAU) - PI
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Distribute a published stride over the frames that would otherwise repeat
/// its final pose. Only completed travel is available for playback. At one
/// position per render the shoes use the exact distance-driven phase.
#[derive(Default)]
pub(super) struct StridePlayback {
    remaining: f32,
    seconds: f32,
    rate: f32,
    landing_rate: f32,
}

impl StridePlayback {
    pub(super) fn sample(&mut self, previous: &Motion, motion: &Motion, dt: f32) -> f32 {
        if motion.walk_weight == 0. || previous.walk_weight < 0.05 {
            *self = Self::default();
            return motion.phase;
        }
        let dt = dt.clamp(0., 0.25);
        if motion.phase_arc > 0. {
            // A wrap can hide a whole cycle from two normalized phases.
            // Replay only the latest bounded arc; a stalled publication
            // must not wind the body through several steps after arrival.
            self.remaining = (self.remaining + motion.phase_arc).min(1.75);
            // Limit how late a step can finish on a stalled host. If the
            // cadence changes, finish the outstanding arc with the new one.
            self.seconds = (previous.still_for + dt).min(0.125);
            let mean = self.remaining / self.seconds.max(1e-6);
            // Carry the velocity through an early publication. Bound the
            // incoming slope so the cubic never turns back or overshoots.
            self.rate = if self.rate > 0. {
                self.rate.clamp(0.25 * mean, 1.75 * mean)
            } else {
                mean
            };
            self.landing_rate = mean;
        }
        if self.seconds <= dt + 1e-6 {
            // Retain velocity for contiguous steps only. A held final pose
            // has no remaining travel to spend when motion resumes.
            self.rate = if self.seconds > 0. { self.landing_rate } else { 0. };
            self.remaining = 0.;
            self.seconds = 0.;
            return motion.phase;
        }
        // Sample the remaining cubic Hermite arc and its derivative. With
        // a steady cadence both slopes equal the mean and playback is linear.
        let t = dt / self.seconds;
        let u = 1. - t;
        let mean = self.remaining / self.seconds;
        let start = self.rate - mean;
        let end = self.landing_rate - mean;
        self.remaining = ((self.remaining + dt * (t * end - u * start)) * u)
            .clamp(0., self.remaining);
        self.rate = mean + start * u * (1. - 3. * t) + end * t * (3. * t - 2.);
        self.seconds -= dt;
        (motion.phase - self.remaining).rem_euclid(TAU)
    }
}

// During an in-place turn, give each foot half the beat to move. The
// supporting shoe cancels the actor's yaw around the floor anchor. A full
// reversal takes two such pairs so the knees never have to cross.
#[derive(Clone, Copy)]
struct Pivot {
    target: f32,
    arc: f32,
    carry: [Vec2; 2],
}

impl Pivot {
    fn steps(self, yaw: f32) -> [Vec2; 2] {
        // A shoe that was already turning the other way has further to
        // travel than the hips. Split its return before the knees cross.
        let long_turn =
            self.arc.abs() > 2. || self.carry.iter().any(|step| (self.arc - step.x).abs() > 2.);
        let beats = if long_turn { 2. } else { 1. };
        let progress = (1. - angle(self.target - yaw) / self.arc).clamp(0., 1.);
        if progress == 1. {
            return [Vec2::ZERO; 2];
        }
        let beat = (progress * beats).fract();
        let arc = self.arc / beats;
        // Start with the outside shoe, unless the other foot is still
        // airborne from an interrupted pivot. Finish that step first.
        let carry = if progress * beats < 1. {
            self.carry
        } else {
            [Vec2::ZERO; 2]
        };
        let first = if carry[0].y != carry[1].y {
            usize::from(carry[1].y > carry[0].y)
        } else {
            usize::from(arc > 0.)
        };
        std::array::from_fn(|side| {
            let t = (beat * 2. - if side == first { 0. } else { 1. }).clamp(0., 1.);
            let from = carry[side];
            // Interpolate the world bearing only during this shoe's swing.
            // Dropping the old offset earlier slides a planted foot as the
            // root turns, especially if the player changes direction twice.
            let landing = ease(t);
            let rotation = from.x * (1. - landing) + (landing - beat) * arc;
            let height = from.y * (1. - landing);
            let peak = (0.065 * (arc - from.x).abs().min(1.)).max(from.y);
            let lift = height + (peak - height) * (4. * t * (1. - t)).powi(2);
            Vec2::new(rotation, lift)
        })
    }
}

#[derive(Default)]
pub(super) struct TrainerMotion {
    pivot: Option<Pivot>,
    stride: Tracker,
    turn_age: Option<f32>,
    secondary: SecondaryMotion,
    trailing_weight: f32,
    recovery: Recovery,
    eyes: Vec2,
    attention: Vec2,
    torso_attention: Vec2,
    steps: [Vec2; 2],
    speech: SpeechMotion,
}

/// Additional pose values for the current field sample. No independent clock.
#[derive(Clone, Copy, Default)]
pub(crate) struct TrainerPose {
    pub(crate) lead: f32,
    pub(crate) drive: f32,
    pub(crate) footwork: Footwork,
    pub(crate) turn_age: Option<f32>,
    pub(super) town: Option<TownGesture>,
    recovery: Option<Recovery>,
    swing: Swing,
    eye_lead: f32,
    attention: Vec2,
    torso_attention: Vec2,
    steps: [Vec2; 2],
    variation: f32,
    battle: Option<VisualBattleSide>,
    throw_progress: Option<f32>,
    speech: SpeechMotion,
}

/// Conversational timing is presentation-only. The active cue disappears as
/// soon as the native printer closes; the arms then ease back to rest.
#[derive(Clone, Copy, Default)]
struct SpeechMotion {
    focus: f32,
    emphasis: f32,
    elapsed: f32,
}

#[derive(Default)]
pub(crate) struct FacialPose {
    pub(crate) jaw: f32,
    pub(crate) rounding: f32,
    pub(crate) brow: f32,
    pub(crate) accent: f32,
}

impl SpeechMotion {
    fn phrase(self, delay: f32) -> f32 {
        let t = (self.elapsed - delay).max(0.);
        0.5 + 0.5 * (t * 3.2 + 0.21 * (t * 0.73).sin()).sin()
    }

    fn advance(&mut self, active: bool, printing: bool, dt: f32) {
        let follow = 1. - (-dt.max(0.) * 9.).exp();
        self.focus += ((if active { 1. } else { 0. }) - self.focus) * follow;
        self.emphasis += ((if active && printing { 1. } else { 0. }) - self.emphasis) * follow;
        if active { self.elapsed += dt.max(0.); }
        if self.focus < 0.001 && !active { *self = Self::default(); }
    }

    fn apply(self, gesture: &mut Gesture, variation: f32, carrying: bool) {
        let focus = self.focus;
        let emphasis = self.emphasis;
        if focus == 0. { return; }
        // Stay oriented toward the listener, with non-periodic clause-length
        // accents rather than repetitive oscillating chatter.
        let accent = emphasis * self.phrase(0.).powi(3);
        gesture.nod = gesture.nod * (1. - focus * 0.75) - focus * 0.035 + accent * 0.10;
        gesture.shoulder *= 1. - focus * 0.4;
        if !carrying {
            let hand = usize::from(variation > 0.52);
            for i in 0..2 {
                gesture.signal[i] *= 1. - focus;
                gesture.reach[i] *= 1. - focus;
            }
            gesture.signal[hand] += focus * 0.09 + accent * 0.46;
            gesture.reach[hand] += accent * 0.25;
            gesture.shoulder += (if hand == 0 { -1. } else { 1. }) * accent * 0.07;
        }
    }
}

impl TrainerMotion {
    pub(super) fn speech(&mut self, pose: &mut TrainerPose, active: bool, printing: bool, dt: f32) {
        self.speech.advance(active, printing, dt);
        pose.speech = self.speech;
    }
}

/// A turn or stop reaches the hips before the shoulders and wrists settle.
/// Only field actors with a movement history use this layer.
#[derive(Clone, Copy, Default)]
struct Recovery {
    moving: f32,
    striding: f32,
    rest_seconds: Option<f32>,
    turn: f32,
    brake: f32,
}

impl Recovery {
    fn advance(&mut self, motion: &Motion, drive: f32, variation: f32, dt: f32) {
        // The trunk may turn without letting go of a strap or a notebook.
        // Release a resting hand only when the arms need to swing.
        self.striding = if motion.walk_weight > 0.04 {
            (self.striding + dt / 0.155).min(1.)
        } else {
            (self.striding - dt / 0.49).max(0.)
        };
        // Fade the idle action once through a whole pivot. Using the
        // instantaneous lead makes both hands pop up at a change of sign.
        if motion.walk_weight > 0.04 || motion.turn_lead.abs().max(self.turn.abs()) > 0.03 {
            self.moving = (self.moving + dt / (0.22 + 0.08 * variation)).min(1.);
        } else {
            self.moving = (self.moving - dt / 0.52).max(0.);
        }
        if self.moving == 1. {
            self.rest_seconds = Some(0.);
        } else if let Some(rest) = self.rest_seconds {
            // The longest one-off idle gesture has finished by 3.5 s.
            self.rest_seconds = (rest + dt < 3.5).then_some(rest + dt);
        }

        let brake = (-drive).max(0.);
        if self.turn != motion.turn_lead || self.brake != brake {
            let follow = 1. - (-(12. - 4. * variation) * dt).exp();
            self.turn += (motion.turn_lead - self.turn) * follow;
            self.brake += (brake - self.brake) * follow;
            if motion.turn_lead == 0. && self.turn.abs() < 0.0005 {
                self.turn = 0.;
            }
            if brake == 0. && self.brake < 0.0005 {
                self.brake = 0.;
            }
        }
    }

    fn apply(self, gesture: &mut Gesture, lead: f32, drive: f32, variation: f32) {
        // The chest follows the head. Return exactly the same angle at
        // the neck to preserve the target set by the existing turn solver.
        let delay = 0.24 * (self.turn - lead);
        gesture.shoulder += delay;
        gesture.look -= delay;

        // Compress on landing, then let the chin and elbows follow through.
        // A stable preference for one hip keeps both arms from swinging in
        // perfect unison. The hand on the outside of a turn opens first.
        let load = (-drive).max(0.);
        let bias = 2. * variation - 1.;
        gesture.dip += 0.025 * load;
        gesture.shift += 0.016 * bias * self.brake;
        gesture.nod += 0.105 * self.brake - 0.045 * load;
        for (reach, side) in gesture.reach.iter_mut().zip([1., -1.]) {
            let swing = (side * self.turn).max(0.) * 0.60;
            let fold = (0.36 - side * 0.16 * bias) * self.brake;
            *reach += (1. - *reach) * (swing + fold);
        }
    }
}

// A person can briefly notice a passerby in front of them. Fade at the
// edge of the cone instead of spinning the head when someone walks behind.
fn attention(relative: Vec2, yaw: f32) -> Vec2 {
    let distance = relative.length_squared();
    if !(0.25..16.).contains(&distance) {
        return Vec2::ZERO;
    }
    let direction = angle(super::facing_yaw(relative) - yaw);
    let weight = ease((4. - distance.sqrt()) / 2.) * ease((1.55 - direction.abs()) / 0.65);
    Vec2::new(direction.clamp(-0.45, 0.45) * weight, weight)
}

impl TrainerMotion {
    pub(super) fn advance(
        &mut self,
        previous: &Motion,
        motion: &Motion,
        facing: Option<Vec2>,
        player: Vec2,
        variation: f32,
        dt: f32,
    ) -> TrainerPose {
        let dt = dt.clamp(0., 0.25);
        let walk = motion.walk_weight;
        // The difference between the gait blend and a slower follower gives
        // a forward impulse at takeoff, and the opposite one on braking.
        if walk != self.trailing_weight {
            self.trailing_weight += (walk - self.trailing_weight) * (1. - (-6. * dt).exp());
            if (walk - self.trailing_weight).abs() < 0.0005 {
                self.trailing_weight = walk;
            }
        }
        // A large pivot earns a single blink after the initial eye dart.
        // Keep the cooldown through direction changes and through release.
        self.turn_age = self.turn_age.map(|age| age + dt).filter(|&age| age < 1.8);
        let braking = motion.ground.is_some_and(|ground| ground.stopping);
        let planted = walk < 0.05 || braking;
        if motion.turn_lead == 0. || (walk > 0.98 && !braking) {
            self.pivot = None;
        } else if let Some(facing) = facing.filter(|v| v.is_finite() && v.length_squared() > 0.5) {
            let target = super::facing_yaw(facing);
            if self
                .pivot
                .is_none_or(|p| angle(target - p.target).abs() > 0.02)
            {
                let arc = angle(target - previous.yaw);
                if self.turn_age.is_none() && arc.abs() > 1.10 && walk < 0.05 && dt <= 0.18 {
                    self.turn_age = Some(dt);
                }
                self.pivot = (arc.abs() > 0.12 && planted).then_some(Pivot {
                    target,
                    arc,
                    carry: self.steps,
                });
            }
        }
        self.steps = self.pivot.map_or([Vec2::ZERO; 2], |p| p.steps(motion.yaw));
        let target = attention(player, motion.yaw);
        // The eyes acquire the visitor first. Integrate all three responses
        // toward the same bearing so their differences return to zero once
        // the head and shoulders have caught up.
        for (response, rate) in [
            (&mut self.eyes, 24.),
            (&mut self.attention, 8.),
            (&mut self.torso_attention, 3.),
        ] {
            if *response != target {
                *response = response.lerp(target, 1. - (-rate * dt).exp());
                if response.distance_squared(target) < 1e-6 {
                    *response = target;
                }
            }
        }
        let footwork = if let Some(ground) = motion.ground {
            let frame = Frame {
                phase: motion.phase,
                arc: motion.phase_arc,
                run: motion.run_weight,
                walk,
                width: ground.width,
                stride: ground.stride,
                compression: ground.compression,
                travel: Vec2::from_angle(motion.yaw).rotate(ground.travel),
                turn: angle(motion.yaw - previous.yaw),
                lead: motion.turn_lead,
                stopping: ground.stopping,
            };
            self.stride.advance(frame, dt)
        } else {
            self.stride = Tracker::default();
            Footwork::default()
        };
        let drive = ((walk - self.trailing_weight) * 2.8).clamp(-1., 1.);
        self.recovery.advance(motion, drive, variation, dt);
        TrainerPose {
            lead: motion.turn_lead,
            drive,
            footwork,
            turn_age: self.turn_age,
            town: None,
            recovery: Some(self.recovery),
            swing: self.secondary.sample(previous, motion, dt),
            eye_lead: (self.eyes.x - self.attention.x) * (1. - walk),
            attention: self.attention,
            torso_attention: self.torso_attention,
            steps: self.steps,
            variation,
            battle: None,
            throw_progress: None,
            speech: self.speech,
        }
    }
}

#[cfg(feature = "people-review")]
#[path = "trainer_motion/review.rs"]
pub(crate) mod review;
#[derive(Default)]
pub(crate) struct Gesture {
    pub(crate) shift: f32,
    pub(crate) dip: f32,
    pub(crate) look: f32,
    pub(crate) iris: f32,
    pub(crate) nod: f32,
    pub(crate) shoulder: f32,
    pub(crate) reach: [f32; 2],
    pub(crate) adjust: [f32; 2],
    pub(crate) signal: [f32; 2],
}

impl TrainerPose {
    /// Fraction of the small available iris travel toward a visitor or a
    /// new facing. The authored gaze takes over as soon as the turn settles.
    pub(crate) fn gaze(self) -> f32 {
        (self.eye_lead * 5. + self.lead * 1.45).clamp(-1., 1.)
    }

    /// Pitch and lateral deflection at the pack and hair tie, respectively.
    /// A braking gesture and its residual motion have separate timing.
    pub(crate) fn follow_through(self) -> (Vec2, Vec2) {
        let (turn, brake) = self.recovery.map_or((self.lead, 0.), |r| (r.turn, r.brake));
        let pack = Vec2::new(0.019 * self.drive.max(0.) + 0.010 * brake, 0.045 * turn);
        let hair = Vec2::new(0.034 * self.drive + 0.029 * brake, 0.11 * turn);
        (pack + self.swing.pack, hair + self.swing.hair)
    }

    /// Ease the studio rig into its speaking gesture on the same cadence as
    /// the field actor. A page awaiting input holds eye contact at rest.
    pub(crate) fn converse(&mut self, printing: bool, dt: f32) {
        self.speech.advance(true, printing, dt);
    }

    /// Articulate only the identified speaker, following the existing text
    /// printer's emphasis and its release at the end of a line. Trainer ball
    /// releases have their own single, bounded calling gesture.
    pub(crate) fn expression(self) -> FacialPose {
        if let Some(progress) = self.throw_progress {
            let call = ease((progress - 0.28) / 0.18) * (1. - ease((progress - 0.55) / 0.24));
            return FacialPose {
                jaw: call,
                brow: call * 0.8,
                rounding: call * 0.43,
                accent: 0.12,
            };
        }
        let speech = self.speech;
        if speech.focus <= 0. {
            return FacialPose::default();
        }
        let t = speech.elapsed;
        // The fingers and brows mark the same phrases. Leave space for
        // consonant closures and let the corners anticipate a rounded vowel.
        let phrase = speech.phrase(0.);
        let tempo = 21.4 + 2.6 * self.variation;
        let syllable = 0.5 + 0.5 * (t * tempo + (t * 7.7).sin() * 0.82).sin();
        let voiced = speech.emphasis * ease(phrase / 0.22);
        let shape = 0.5 + 0.5 * (13. * t + 0.8 * (4.8 * t).sin()).sin();
        FacialPose {
            jaw: voiced * ease((syllable - 0.13) / 0.87) * (0.52 + 0.48 * phrase),
            rounding: voiced * ease(shape) * (0.55 + 0.45 * syllable),
            brow: speech.focus * 0.22 + speech.emphasis * phrase.powi(3) * 0.78,
            accent: speech.emphasis * 0.38 * (3.1 * t - 0.6 + self.variation * PI).sin(),
        }
    }

    pub(crate) fn battle(side: VisualBattleSide) -> Self {
        Self {
            battle: Some(side),
            ..Default::default()
        }
    }

    /// The native exit fraction, not the renderer's elapsed visibility clock.
    pub(crate) fn throwing(progress: f32) -> Self {
        Self { battle: Some(VisualBattleSide::Player), throw_progress: Some(progress.clamp(0., 1.)), ..Default::default() }
    }

    #[cfg(feature = "people-review")]
    pub(crate) fn release_progress(self) -> Option<f32> {
        self.throw_progress
    }

    /// World-relative arm and forearm directions for the native throwing hand.
    /// Keep the elbow lifted through the overhand arc; the regular idle signal
    /// is a low pointing pose and cannot express a real throw by itself.
    pub(crate) fn throwing_arm(self, side: usize) -> Option<[Vec3; 2]> {
        let p = self.throw_progress?;
        if side != 1 { return None; }
        let rest = [Vec3::new(-0.16,-1.,0.1), Vec3::new(-0.06,-1.,0.24)];
        let wind = [Vec3::new(-0.56,0.12,-0.62), Vec3::new(-0.08,0.86,-0.28)];
        let release = [Vec3::new(-0.23,0.22,0.96), Vec3::new(-0.04,0.16,1.)];
        let follow = [Vec3::new(-0.18,-0.51,0.91), Vec3::new(0.12,-0.39,0.88)];
        let (a,b,t) = if p < 0.35 { (rest,wind,p/0.35) }
            else if p < THROW_RELEASE { (wind,release,(p-0.35)/(THROW_RELEASE-0.35)) }
            else if p < 0.79 { (release,follow,(p-THROW_RELEASE)/(0.79-THROW_RELEASE)) }
            else { (follow,rest,(p-0.79)/0.21) };
        Some(std::array::from_fn(|i| a[i].lerp(b[i],ease(t)).normalize_or_zero()))
    }

    pub(crate) fn throw_grip(self) -> f32 {
        self.throw_progress.map_or(0., |p| 1. - ease((p - 0.48) / 0.14))
    }

    /// Field personality must never alter an authored combat or throw pose.
    pub(crate) fn is_battle(self) -> bool {
        self.battle.is_some()
    }

    pub(crate) fn is_opponent(self) -> bool {
        self.battle == Some(VisualBattleSide::Enemy)
    }

    pub(super) fn settling(self) -> bool {
        self.speech.focus > 0.
            || self.swing.pack != Vec2::ZERO
            || self.swing.hair != Vec2::ZERO
            || self.settling_movement()
    }

    /// The wrist rolls as the arm rises. Let the fingers open a few
    /// frames later. Both relax when the printer pauses on a page.
    pub(crate) fn hand_accent(self) -> (f32, f32) {
        let voice = self.speech;
        if voice.emphasis == 0. || self.town.is_some() || self.battle.is_some() {
            return (0., 0.);
        }
        let beat = |delay| voice.emphasis * voice.phrase(delay).powi(2);
        (beat(0.043), beat(0.124))
    }

    /// Keep settled weight on the same leg when a conversation starts.
    pub(crate) fn standing(self) -> f32 {
        if self.battle.is_some() || self.town.is_some() {
            return 0.;
        }
        1. - ease(self.recovery.map_or(0., |r| r.moving))
    }

    /// Looking away and fidgeting stop while addressing a visitor.
    pub(crate) fn at_rest(self) -> f32 {
        (1. - self.speech.focus) * self.standing()
    }

    /// How firmly a standing hand rests on a prop through a pivot.
    pub(crate) fn hold_prop(self) -> f32 {
        if self.battle.is_some() || self.town.is_some() {
            return 0.;
        }
        1. - ease(self.recovery.map_or(0., |r| r.striding))
    }

    pub(super) fn settling_movement(self) -> bool {
        self.lead != 0.
            || self.drive != 0.
            || self.steps.iter().any(|step| step.length_squared() > 1e-7)
            || self
                .recovery
                .is_some_and(|r| r.moving > 0. || r.striding > 0. || r.turn.abs() > 0.0005 || r.brake > 0.0005)
    }

    pub(crate) fn place_feet(self, width: f32, units: f32, feet: &mut [(Vec3, Quat); 2]) {
        // Root width is applied before world yaw. Undo the yaw in those
        // same proportions so broad and narrow actors pivot about one ankle.
        let scale = Vec3::new(width, 1., 1.);
        for ((ankle, rotation), step) in feet.iter_mut().zip(self.steps) {
            if step != Vec2::ZERO {
                let yaw = Quat::from_rotation_y(step.x);
                *ankle = (yaw * (*ankle * scale)) / scale + Vec3::Y * step.y * units;
                *rotation = yaw * *rotation;
            }
        }
    }

    /// Transfer weight between hips. Alternate quiet glances with a longer
    /// observation, leaving the hands free for any authored town activity.
    pub(crate) fn gesture(self, seconds: f32, period: f32, phase: f32, glance: f32) -> Gesture {
        if let Some(progress) = self.throw_progress {
            return throw_gesture(progress);
        }
        if let Some(side) = self.battle {
            return battle_gesture(side, seconds, period, phase);
        }
        let interval = period * (1.12 + 0.36 * self.variation);
        let cycle = (seconds / interval + phase / TAU * 2.).rem_euclid(4.);
        let side = if cycle.rem_euclid(2.) < 1. { 1. } else { -1. };
        let t = cycle.fract() * interval;
        let hold = |start, rise, end, fall| ease((t - start) / rise) * ease((end - t) / fall);
        let quiet = 1. - ease(self.recovery.map_or(self.lead.abs() * 2., |r| r.moving));
        // A fidget that started while walking has no windup. Skip it
        // until the next beat, without delaying a glance at a passerby.
        let available = self
            .recovery
            .and_then(|r| r.rest_seconds)
            .map_or(1., |rest| ease((rest + 0.3 - t) / 0.3));
        let load = hold(0., 0.88, interval - 0.35, 1.1);
        let look = hold(0.55, 0.33, 2.22, 0.58);
        // The eyes find the next point first. As the head catches up the
        // iris returns to center, with the opposite lead on release. Use
        // the same beat as the neck so an interrupted glance cannot drift.
        let target = hold(0.43, 0.105, 1.69, 0.13);
        let iris = side * (target - look) * (0.56 + 0.19 * self.variation)
            * self.at_rest() * (1. - self.attention.y) * available;
        let follow = hold(0.7, 0.45, 2.42, 0.67);
        // Lead with the chin, then give the bearing back to the neck as
        // the shoulders catch up. The eyes stay on the same point through
        // the hold and can return before the torso finishes unwinding.
        let neck = 1.09 * look - 0.26 * follow;
        let adjusting = (side > 0.) == (self.variation < 0.5);
        let hand = if adjusting {
            available * hold(1.35, 0.52, 2.98, 0.8)
        } else {
            0.
        };
        let glance = side * (0.12 + glance) * (1. - self.attention.y);
        let turn_balance = (self.steps[1].y - self.steps[0].y) * 0.38;
        // As the chest turns, release the same angle at the neck. The
        // combined gaze then stays on the visitor across idle beats.
        let follow_player = 0.30 * self.torso_attention.x;
        let notice = (self.attention.y - self.torso_attention.y).max(0.);
        let mut reach = [0.; 2];
        reach[usize::from(side > 0.)] = quiet * hand;
        let mut adjust = [0.; 2];
        // Only the quiet adjustment beat makes contact. A point, a
        // recovery or an authored activity can use the same free hand.
        adjust[usize::from(side > 0.)] = self.at_rest() * hand;
        let mut gesture = Gesture {
            shift: (side * 0.027 * load * (1. - 0.6 * self.torso_attention.y)
                + 0.037 * self.torso_attention.x)
                * quiet
                + turn_balance,
            dip: 0.009 * (4. * load * (1. - load)) + (self.steps[0].y + self.steps[1].y) * 0.24,
            look: quiet * (glance * neck + self.attention.x - follow_player),
            iris,
            nod: quiet * (0.055 * hand + 0.035 * hold(0.54, 0.19, 1.01, 0.27) + 0.21 * notice),
            shoulder: quiet * (glance * follow * 0.30 + follow_player),
            reach,
            adjust,
            ..Default::default()
        };
        if let Some(town) = self.town {
            town.apply(&mut gesture, t, self.attention.y);
        } else if (cycle >= 2.) != (self.variation >= 0.5) {
            // Alternate the first pair of beats across the crowd. Release
            // these actions when a visitor or a turn draws attention away.
            let weight = quiet * available * (1. - self.attention.y);
            observe(&mut gesture, t, side, weight, adjusting);
        }
        if let Some(recovery) = self.recovery {
            recovery.apply(&mut gesture, self.lead, self.drive, self.variation);
        }
        let listener = self.attention.x - follow_player;
        gesture.look += (listener - gesture.look) * self.speech.focus * 0.8;
        self.speech.apply(&mut gesture, self.variation, self.town.is_some());
        gesture
    }
}

fn observe(gesture: &mut Gesture, t: f32, side: f32, weight: f32, adjusting: bool) {
    let hold = |start, rise, end, fall| weight * ease((t - start) / rise) * ease((end - t) / fall);
    if adjusting {
        // Lift the chin, look back across the horizon, then let the
        // shoulders follow. The other hand is already adjusting a sleeve.
        gesture.nod -= 0.15 * hold(0.29, 0.57, 3.06, 0.78);
        gesture.look -= side * 0.23 * hold(1.76, 0.62, 3.22, 0.72);
        gesture.shoulder -= side * 0.09 * hold(1.98, 0.65, 3.43, 0.74);
    } else {
        // Turn the nearer palm up, glance down at it and turn the wrist
        // once before lowering the elbow. The chest brings that shoulder
        // forward while the neck compensates to keep sight of the hand.
        let arm = usize::from(side < 0.);
        let lift = hold(0.33, 0.73, 2.85, 0.93);
        let inspect = hold(0.58, 0.53, 2.44, 0.65);
        let wrist = hold(1.08, 0.36, 2.06, 0.45);
        gesture.signal[arm] = 0.61 * lift + 0.10 * wrist;
        gesture.reach[arm] = 0.54 * wrist;
        gesture.reach[1 - arm] = 0.28 * hold(0.52, 0.64, 2.65, 0.67);
        gesture.shoulder -= side * 0.12 * lift;
        gesture.look += side * 0.12 * lift;
        gesture.nod += 0.25 * inspect;
        gesture.dip += 0.006 * inspect;
    }
}

/// A single command on entering the arena. Draw the hand in first, rotate
/// through the chest, then lead with the forearm and settle into a ready pose.
/// The head counters the shoulder turn to keep looking at the opponent.
/// A planted, overhand release with weight gathered before the elbow drives
/// forward, the wrist opens, and the other arm counterbalances. Exactly one
/// native exit supplies the 0..1 interval (never an extra animation timer).
pub(crate) const THROW_RELEASE: f32 = 0.60;

fn throw_gesture(progress: f32) -> Gesture {
    let p = progress.clamp(0., 1.);
    let pulse = |a: f32, b: f32, c: f32| ease((p-a)/(b-a)) * ease((c-p)/(c-b));
    let gather = pulse(0., 0.26, 0.57);
    let wind = pulse(0.06, 0.36, THROW_RELEASE);
    let drive = pulse(0.34, THROW_RELEASE, 0.88);
    let follow = pulse(THROW_RELEASE, 0.76, 1.);
    let guard = pulse(0.08, 0.40, 0.93);
    let shoulder = 0.25 * wind - 0.31 * drive - 0.09 * follow;
    Gesture {
        shift: -0.033 * gather + 0.026 * drive + 0.012 * follow,
        dip: 0.035 * gather + 0.012 * follow,
        look: -shoulder * 0.94,
        nod: 0.045 * gather - 0.065 * drive + 0.04 * follow,
        iris: 0.,
        shoulder,
        reach: [0.18 * guard, 0.20 + 0.64 * wind + 0.49 * follow],
        adjust: [0.; 2],
        signal: [0.28 * guard, 0.32 * wind + 0.96 * drive],
    }
}

fn battle_gesture(side: VisualBattleSide, seconds: f32, period: f32, phase: f32) -> Gesture {
    let player = side == VisualBattleSide::Player;
    let sign = if player { -1. } else { 1. };
    let arm = usize::from(player);
    let t = (seconds - if player { 0. } else { 0.18 }).max(0.);
    let pulse = |start: f32, peak: f32, end: f32| {
        ease((t - start) / (peak - start)) * ease((end - t) / (end - peak))
    };
    // Match the established breathing cadence and the character's phase.
    // A quick command starts sooner and carries further through the chest.
    let energy = ((6.6 - period) / 2.9).clamp(0., 1.);
    let contact = 0.58 - 0.10 * energy + 0.03 * phase.sin();
    let release = contact + 0.15 + 0.07 * phase.cos();
    let prepare = pulse(0., contact * 0.42, contact - 0.04);
    let drive = pulse(contact - 0.36, contact - 0.08, release + 0.30);
    let extend = ease((t - contact + 0.28) / 0.28) * ease((1.30 - t) / (1.30 - release));
    // The elbow folds as the wrist comes down. Let the supporting arm
    // relax earlier and absorb the return through the hips and shoulders.
    let brace = pulse(0.04, contact - 0.13, release + 0.18);
    let recover = pulse(release, release + 0.25, 1.43);
    let ready = ease(t / 0.85) * (0.85 + 0.15 * (seconds / period * TAU + phase).sin());
    let shoulder =
        sign * (0.14 * prepare - (0.23 + 0.07 * energy) * drive + 0.08 * recover - 0.09 * ready);
    let mut signal = [0.; 2];
    signal[arm] = extend;
    let mut reach = [0.23 * ready; 2];
    reach[arm] += 0.85 * prepare + 0.25 * ready + 0.42 * recover;
    reach[1 - arm] += 0.63 * brace;
    Gesture {
        shift: sign * (0.027 * prepare - 0.022 * drive + 0.014 * recover - 0.012 * ready),
        dip: 0.024 * prepare + 0.012 * drive + 0.011 * recover + 0.008 * ready,
        shoulder,
        look: -shoulder * 0.94,
        nod: 0.075 * pulse(0.08, contact - 0.22, contact) - 0.048 * extend + 0.04 * recover
            - 0.02 * ready,
        iris: 0.,
        reach,
        adjust: [0.; 2],
        signal,
    }
}

#[cfg(test)]
mod tests {
    use super::{Motion, StridePlayback, TrainerMotion, TrainerPose};
    use crate::human_idle::HumanIdle;
    use crate::human_locomotion::{HumanLocomotion, REFERENCE_HEIGHT};
    use crate::new_bark_actors::character_meshes::CharacterKind;
    use bevy::prelude::{Quat, Vec2, Vec3};
    use crystal_render_api::VisualBattleSide;
    use std::f32::consts::TAU;

    #[test]
    fn sparse_steps_fill_render_frames_without_predicting_travel() {
        for (hz, frames) in [(30, 1), (60, 3), (90, 10), (120, 2), (120, 12)] {
            let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
            let mut stride = StridePlayback::default();
            let mut phase = 0.;
            let dt = 1. / hz as f32;
            for frame in 1..=3 * hz {
                let position = Vec2::X * ((frame / frames * frames) as f32 * dt * 16.);
                let previous = motion;
                motion.advance(position, Some(Vec2::X), 16., dt);
                let next = stride.sample(&previous, &motion, dt);
                if frame > hz {
                    let arc = (next - phase).rem_euclid(TAU);
                    let expected = dt * TAU / crate::human_locomotion::WALK_DISTANCE;
                    assert!((arc - expected).abs() < 1e-4, "{hz}Hz frame {frame}: {arc}");
                }
                if frames == 1 || frame % frames == frames - 1 {
                    assert_eq!(next, motion.phase);
                }
                assert_eq!(position, motion.last_world_foot);
                phase = next;
            }
            let previous = motion;
            motion.advance(Vec2::ZERO, Some(Vec2::Y), 16., dt);
            assert_eq!(stride.sample(&previous, &motion, dt), 0.);
            assert_eq!(stride.remaining, 0.);
        }
    }

    #[test]
    fn changing_stride_speed_eases_without_passing_the_published_foot() {
        let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
        motion.walk_weight = 1.;
        motion.phase = TAU - 0.20;
        let mut playback = StridePlayback::default();
        let dt = 0.01;
        for arc in [0.48, 0.96, 0.56] {
            let mut previous = motion;
            previous.still_for = 7. * dt;
            motion.phase = (motion.phase + arc).rem_euclid(TAU);
            motion.phase_arc = arc;
            let mut last = previous.phase;
            let mut total = 0.;
            for frame in 0..8 {
                let next = playback.sample(&previous, &motion, dt);
                let advance = (next - last).rem_euclid(TAU);
                total += advance;
                assert!(advance > 0. && total <= arc + 1e-5);
                if frame == 0 && arc == 0.96 {
                    assert!(advance > 0.06 && advance < 0.12);
                }
                last = next;
                previous = motion;
                motion.phase_arc = 0.;
            }
            assert_eq!(last, motion.phase);
            assert!((total - arc).abs() < 1e-5);
        }
    }

    #[test]
    fn sparse_complete_cycle_retains_a_bounded_visual_arc() {
        let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
        motion.walk_weight = 1.;
        motion.phase = 0.75;
        let previous = motion;
        motion.phase_arc = TAU;
        motion.still_for = 0.;
        // A complete turn of phase returns to precisely the same wrapped value.
        let mut old = previous;
        old.still_for = 0.10;
        let mut playback = StridePlayback::default();
        let sample = playback.sample(&old, &motion, 1. / 60.);
        assert_ne!(sample, motion.phase);
        assert!(playback.remaining > 0. && playback.remaining <= 1.75);
    }

    #[test]
    fn battle_command_uses_one_arm_and_releases_into_a_stable_stance() {
        for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
            let trainer = TrainerPose::battle(side);
            let mut previous = trainer.gesture(0., 5.2, 0., 0.1);
            let mut peak = 0_f32;
            for frame in 1..=1200 {
                let seconds = frame as f32 / 120.;
                let sample = trainer.gesture(seconds, 5.2, 0., 0.1);
                assert_eq!(sample.signal[side.index()], 0.);
                let arm = 1 - side.index();
                assert!((sample.signal[arm] - previous.signal[arm]).abs() < 0.05);
                assert!((sample.look + sample.shoulder).abs() < 0.025);
                peak = peak.max(sample.signal[arm]);
                if seconds >= 1.5 {
                    assert_eq!(sample.signal[arm], 0.);
                    assert!(sample.reach[arm] > 0.3);
                }
                previous = sample;
            }
            assert!(peak > 0.99);
        }
    }

    #[test]
    fn battle_commands_brace_hold_and_recover_at_individual_tempos() {
        for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
            let trainer = TrainerPose::battle(side);
            let delay: f32 = if side == VisualBattleSide::Player {
                0.
            } else {
                0.18
            };
            let arm = 1 - side.index();
            let quick = |t: f32| trainer.gesture(t + delay, 3.7, 0.75 * TAU, 0.1);
            let measured = |t: f32| trainer.gesture(t + delay, 6.6, 0.25 * TAU, 0.1);
            for rest in [quick(0.), measured(0.)] {
                assert_eq!(rest.reach, [0.; 2]);
                assert_eq!(rest.signal, [0.; 2]);
                assert_eq!((rest.shift, rest.dip, rest.nod), (0., 0., 0.));
            }
            assert!(quick(0.42).signal[arm] - measured(0.42).signal[arm] > 0.6);
            for command in [quick(0.42), measured(0.42)] {
                assert!(command.reach[1 - arm] > 0.55);
                assert_eq!(command.signal[1 - arm], 0.);
            }
            for (held, release) in [(quick(0.52), quick(0.85)), (measured(0.68), measured(1.01))] {
                assert_eq!(held.signal[arm], 1.);
                assert!(release.signal[arm] < 0.8);
                assert!(release.reach[arm] > held.reach[arm] + 0.27);
                assert!(release.reach[1 - arm] < held.reach[1 - arm]);
                assert!(release.shoulder.abs() < held.shoulder.abs());
            }
        }
    }

    #[test]
    #[ignore = "requires supplied human rigs"]
    fn battle_commands_extend_the_wrist_while_keeping_the_soles_planted() {
        use crate::human_locomotion;
        for (kind, side, time) in [
            (CharacterKind::Trainer, VisualBattleSide::Player, 0.54),
            (CharacterKind::TrainerFemale, VisualBattleSide::Enemy, 0.72),
        ] {
            let look = crate::npc_appearance::look(kind);
            let rig = crate::open_people::get(look.base).expect("trainer rig");
            let gait = HumanLocomotion::for_character(rig, kind);
            let idle = HumanIdle::new(rig, kind);
            let mut pose = rig.nodes.clone();
            let hand = &rig.hand_joints[1 - side.index()];
            let wrist = hand
                .iter()
                .map(|&joint| rig.skin_nodes[joint])
                .find(|&n| {
                    rig.parents[n].is_none_or(|p| !hand.iter().any(|&j| rig.skin_nodes[j] == p))
                })
                .expect("wrist joint");
            let trainer = Some(TrainerPose::battle(side));
            idle.sample_field(rig, &gait, 0., trainer, &mut pose);
            let rest = human_locomotion::world(rig, &pose, wrist).w_axis;
            let soles = [0, 1].map(|i| gait.sole_contacts(rig, &pose, i));
            idle.sample_field(rig, &gait, time, trainer, &mut pose);
            let pointed = human_locomotion::world(rig, &pose, wrist).w_axis;
            assert!(
                pointed.z - rest.z > rig.height * 0.12,
                "{kind:?} wrist barely moved"
            );
            // Check heel and toe through the weight transfer, the hold and
            // the recoil. An endpoint comparison alone misses a sliding foot.
            for frame in 1..=120 {
                idle.sample_field(rig, &gait, frame as f32 / 60., trainer, &mut pose);
                for (i, pair) in soles.into_iter().enumerate() {
                    for (before, after) in pair.into_iter().zip(gait.sole_contacts(rig, &pose, i)) {
                        assert!(
                            before.distance(after) < 0.0005,
                            "{kind:?} foot {i} slid at frame {frame}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn pivots_cancel_root_rotation_on_the_supporting_ankle() {
        for hz in [15, 30, 60, 120] {
            let dt = 1. / hz as f32;
            for facing in [Vec2::X, Vec2::NEG_X, Vec2::Y] {
                for width in [0.88, 1., 1.36] {
                    let scale = Vec3::new(width, 1., 1.);
                    let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
                    let mut trainer = TrainerMotion::default();
                    let rest = [0.085, -0.085].map(|x| (Vec3::new(x, 0., -0.052), Quat::IDENTITY));
                    let mut last = rest.map(|(point, _)| point * scale);
                    let mut peaks = [0_f32; 2];
                    for _ in 0..hz * 2 {
                        let previous = motion;
                        motion.advance(Vec2::ZERO, Some(facing), 16., dt);
                        let sample =
                            trainer.advance(&previous, &motion, Some(facing), Vec2::ZERO, 0.5, dt);
                        let mut feet = rest;
                        sample.place_feet(width, 1., &mut feet);
                        let next = feet
                            .map(|(point, _)| Quat::from_rotation_y(motion.yaw) * (point * scale));
                        assert!(next[0].y.min(next[1].y).abs() < 1e-6);
                        for side in 0..2 {
                            peaks[side] = peaks[side].max(next[side].y);
                            if last[side].y == 0. && next[side].y == 0. {
                                assert!(
                                    next[side].distance(last[side]) < 0.0003,
                                    "stationary ankle drift at {hz}Hz {facing:?} width={width}"
                                );
                            }
                        }
                        last = next;
                    }
                    assert!(
                        peaks.iter().all(|&lift| lift > 0.028 && lift <= 0.066),
                        "{hz}Hz {peaks:?}"
                    );
                    assert_eq!(trainer.steps, [Vec2::ZERO; 2]);
                    assert_eq!(motion.phase, 0.);
                }
            }
        }
    }

    #[test]
    fn reversing_a_pivot_keeps_the_supporting_shoe_anchored() {
        for hz in [15, 30, 60, 120] {
            let dt = 1. / hz as f32;
            for facing in [Vec2::X, Vec2::NEG_X] {
                // Interrupt once during the first swing and once during
                // the second. Both feet get a turn carrying the load.
                for frames in [hz / 15, hz / 5] {
                    let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
                    let mut trainer = TrainerMotion::default();
                    let mut turn = |towards| {
                        let previous = motion;
                        motion.advance(Vec2::ZERO, Some(towards), 16., dt);
                        let sample =
                            trainer.advance(&previous, &motion, Some(towards), Vec2::ZERO, 0., dt);
                        let mut feet =
                            [0.085, -0.085].map(|x| (Vec3::new(x, 0., -0.052), Quat::IDENTITY));
                        sample.place_feet(1., 1., &mut feet);
                        let yaw = Quat::from_rotation_y(motion.yaw);
                        feet.map(|(point, rot)| (yaw * point, yaw * rot))
                    };
                    let mut feet = turn(facing);
                    for _ in 1..frames {
                        feet = turn(facing);
                    }
                    let support = usize::from(feet[0].0.y > feet[1].0.y);
                    assert!(feet[1 - support].0.y > 0.025);
                    let (anchor, bearing) = feet[support];
                    for _ in 0..hz / 15 {
                        let step = turn(-facing);
                        let (point, rotation) = step[support];
                        assert!(point.distance(anchor) < 1e-5, "{hz}Hz, {frames} frames");
                        assert!((rotation * Vec3::Z).distance(bearing * Vec3::Z) < 1e-5);
                        assert!((0.0..=0.0651).contains(&step[1 - support].0.y));
                    }
                }
            }
        }
    }

    #[test]
    fn eyes_lead_the_head_and_shoulders_then_settle_on_the_visitor() {
        let motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
        for hz in [15, 30, 60, 120] {
            for sign in [-1., 1.] {
                let mut trainer = TrainerMotion::default();
                let dt = 1. / hz as f32;
                for frame in 1..=14 * hz {
                    let player = if frame <= 11 * hz {
                        Vec2::new(sign, -1.)
                    } else {
                        Vec2::Y
                    };
                    let pose = trainer.advance(&motion, &motion, None, player, 0.4, dt);
                    let sample = pose.gesture(frame as f32 * dt, 5.2, 0., 0.15);
                    let yaw = sign * (sample.look + sample.shoulder);
                    if frame == hz / 5 {
                        assert!((0.40..0.48).contains(&(sign * pose.gaze())));
                        assert!((0.35..0.37).contains(&yaw));
                        assert!(sample.shoulder.abs() < 0.07);
                        assert!((0.06..0.08).contains(&sample.nod));
                    }
                    if (3 * hz..=11 * hz).contains(&frame) {
                        assert_eq!(pose.gaze(), 0.);
                        assert!((yaw - 0.45).abs() < 1e-5);
                        assert!((sign * sample.shoulder - 0.135).abs() < 1e-5);
                        assert!(sample.shift * sign > 0.);
                    }
                }
                assert_eq!(trainer.eyes, Vec2::ZERO);
                assert_eq!(trainer.attention, Vec2::ZERO);
                assert_eq!(trainer.torso_attention, Vec2::ZERO);
            }
        }
    }

    #[test]
    fn idle_observations_alternate_and_yield_to_turns_and_visitors() {
        for (variation, check, scan, arm) in [(0.25, 3., 2., 1), (0.75, 0., 1., 0)] {
            let pose = TrainerPose {
                variation,
                ..Default::default()
            };
            let period = 3.7;
            let interval = period * (1.12 + 0.36 * variation);
            let sample = |pose: TrainerPose, t| pose.gesture(t, period, 0., 0.22);
            let check_time = check * interval + 1.5;
            let scan_time = scan * interval + 2.45;
            let inspection = sample(pose, check_time);
            assert!(inspection.signal[arm] > 0.70 && inspection.reach[arm] > 0.5);
            assert_eq!(inspection.signal[1 - arm], 0.);
            assert!(inspection.nod > 0.23);
            assert!(sample(pose, scan_time).nod < -0.07);
            assert!(sample(pose, scan_time).look.abs() > 0.22);
            assert_eq!(sample(pose, check_time + 2. * interval).signal, [0.; 2]);
            for interrupted in [
                TrainerPose { lead: 0.55, ..pose },
                TrainerPose {
                    attention: Vec2::Y,
                    torso_attention: Vec2::Y,
                    ..pose
                },
            ] {
                assert_eq!(sample(interrupted, check_time).signal, [0.; 2]);
                assert_eq!(sample(interrupted, check_time).nod, 0.);
            }
            // Check the whole pattern, including its wrap to the first beat.
            let mut last = sample(pose, 0.);
            for frame in 1..=(interval * 4. * 60.).ceil() as usize {
                let next = sample(pose, frame as f32 / 60.);
                assert!((next.signal[arm] - last.signal[arm]).abs() < 0.04);
                assert!((next.nod - last.nod).abs() < 0.02);
                assert!((next.look - last.look).abs() < 0.035);
                last = next;
            }
        }
    }

    #[test]
    fn an_idle_glance_leads_the_head_then_yields_to_a_visitor() {
        let pose = TrainerPose::default();
        let start = pose.gesture(0.54, 5.2, 0., 0.15);
        assert!(start.iris > 0.5 && start.look.abs() < 0.001);
        let hold = pose.gesture(1.2, 5.2, 0., 0.15);
        assert!(hold.look > 0.2 && hold.iris.abs() < 0.001);
        assert!(pose.gesture(1.73, 5.2, 0., 0.15).iris < -0.4);
        let focused = TrainerPose { attention: Vec2::new(0.35, 1.), ..pose };
        assert_eq!(focused.gesture(0.54, 5.2, 0., 0.15).iris, 0.);
    }

    #[test]
    fn glances_are_timed_individually_and_release_smoothly() {
        let a = TrainerPose {
            variation: 0.27,
            ..Default::default()
        };
        let b = TrainerPose {
            variation: 0.82,
            ..Default::default()
        };
        let mut previous = a.gesture(0., 5.2, 0., 0.15);
        let mut distinct = 0;
        let mut peak = Vec3::ZERO;
        for frame in 1..=3600 {
            let seconds = frame as f32 / 120.;
            let sample = a.gesture(seconds, 5.2, 0., 0.15);
            let other = b.gesture(seconds, 5.2, 0., 0.15);
            distinct += usize::from((sample.look - other.look).abs() > 0.18);
            assert!((sample.look - previous.look).abs() < 0.013);
            assert!((sample.shift - previous.shift).abs() < 0.0005);
            assert!((sample.reach[1] - previous.reach[1]).abs() < 0.025);
            peak = peak.max(Vec3::new(sample.look, sample.shift, sample.reach[1]));
            previous = sample;
        }
        assert!(peak.x > 0.25 && peak.y > 0.025 && peak.z > 0.99);
        assert!(distinct > 250);
        assert_eq!(super::attention(Vec2::Y, 0.), Vec2::ZERO);
        assert!(super::attention(Vec2::new(1., -1.), 0.).x > 0.40);
    }

    #[test]
    fn changing_turn_direction_lowers_the_hand_once_and_keeps_the_gaze_level() {
        for hz in [15, 30, 60, 120] {
            let dt = 1. / hz as f32;
            let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
            let mut trainer = TrainerMotion::default();
            let mut hand = 0.71;
            let mut peak = Vec2::ZERO;
            for frame in 1..=2 * hz {
                let previous = motion;
                let facing = if frame <= 2 * hz / 15 {
                    Vec2::X
                } else {
                    Vec2::NEG_X
                };
                motion.advance(Vec2::ZERO, Some(facing), 16., dt);
                let pose = trainer.advance(&previous, &motion, Some(facing), Vec2::ZERO, 0.75, dt);
                let sample = pose.gesture(1.5 + frame as f32 * dt, 3.7, 0., 0.22);
                assert!(sample.signal[0] <= hand + 1e-6, "{hz}Hz hand lifted again");
                assert!(hand - sample.signal[0] < 4.5 * dt, "{hz}Hz hand snapped");
                hand = sample.signal[0];
                // Isolate the turn from the idle animation. The outside
                // elbow follows the turn while the head cancels chest lag.
                let turn = pose.gesture(0., 3.7, 0., 0.22);
                assert!((turn.look + turn.shoulder).abs() < 1e-6);
                peak = peak.max(Vec2::from_array(turn.reach));
            }
            assert_eq!(hand, 0.);
            assert!(peak.min_element() > 0.14, "{hz}Hz {peak:?}");
        }
    }

    #[test]
    fn stops_absorb_weight_before_the_wrists_settle_and_skip_missed_fidgets() {
        for hz in [15, 30, 60, 120] {
            let dt = 1. / hz as f32;
            for (variation, beat, arm) in [(0.25, 3., 0), (0.75, 0., 1)] {
                let period = 3.7;
                let interval = period * (1.12 + 0.36 * variation);
                let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
                let mut trainer = TrainerMotion::default();
                let mut peak = [(0., 0); 3];
                for frame in 1..=4 * hz {
                    let previous = motion;
                    let distance = frame.min(hz) as f32 * dt * 16.;
                    motion.advance(Vec2::X * distance, Some(Vec2::X), 16., dt);
                    let pose = trainer.advance(
                        &previous,
                        &motion,
                        Some(Vec2::X),
                        Vec2::ZERO,
                        variation,
                        dt,
                    );
                    if frame < hz {
                        continue;
                    }
                    let t = beat * interval + frame as f32 * dt;
                    let sample = pose.gesture(t, period, 0., 0.22);
                    assert_eq!(sample.signal, [0.; 2], "joined a fidget halfway through");
                    let values = [sample.dip, sample.reach[arm], sample.nod];
                    for (max, value) in peak.iter_mut().zip(values) {
                        if value > max.0 {
                            *max = (value, frame);
                        }
                    }
                    assert!(sample.reach[arm] >= sample.reach[1 - arm]);
                    if frame == 4 * hz {
                        assert_eq!(sample.reach, [0.; 2]);
                        let next = pose.gesture((beat + 1.) * interval + 1.5, period, 0., 0.22);
                        assert!(next.reach[1 - arm] > 0.);
                    }
                }
                let [(dip, hips), (reach, wrist), (nod, head)] = peak;
                assert!(dip > 0.01 && reach > 0.12 && nod > 0.015, "{hz}Hz {peak:?}");
                assert!(hips < wrist && hips < head, "{hz}Hz {peak:?}");
            }
        }
    }

    #[test]
    fn starts_and_stops_have_opposite_impulses_and_settle() {
        for hz in [15, 30, 60, 120] {
            let dt = 1. / hz as f32;
            let mut motion = Motion::new(Vec2::ZERO, Vec2::X);
            let mut trainer = TrainerMotion::default();
            let mut peak = Vec2::ZERO;
            for frame in 1..=4 * hz {
                let previous = motion;
                let distance = frame.min(hz) as f32 * dt * 32.;
                motion.advance(Vec2::X * distance, Some(Vec2::X), 16., dt);
                let sample = trainer.advance(&previous, &motion, Some(Vec2::X), Vec2::ZERO, 0., dt);
                peak = peak.max(Vec2::new(sample.drive, -sample.drive));
                assert_eq!(sample.steps, [Vec2::ZERO; 2]);
                if frame == 4 * hz {
                    assert!(!sample.settling());
                }
            }
            assert!(
                peak.min_element() > 0.35 && peak.max_element() <= 1.,
                "{hz}Hz: {peak:?}"
            );
        }
    }

    #[test]
    #[ignore = "requires supplied human rigs"]
    fn joint_solver_keeps_one_level_sole_during_field_turns() {
        for kind in [
            CharacterKind::Trainer,
            CharacterKind::TrainerFemale,
            CharacterKind::Youngster,
            CharacterKind::PokefanM,
        ] {
            let look = crate::npc_appearance::look(kind);
            let rig = crate::open_people::get(look.base).expect("field turn needs supplied rig");
            let gait = HumanLocomotion::for_character(rig, kind);
            let idle = HumanIdle::new(rig, kind);
            let mut pose = rig.nodes.clone();
            idle.sample(rig, &gait, 0., &mut pose);
            let soles = [0, 1].map(|side| gait.sole_contacts(rig, &pose, side));
            let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
            let mut trainer = TrainerMotion::default();
            let dt = 1. / 60.;
            for frame in 0..480 {
                let facing = match frame {
                    0..=14 => Vec2::Y,
                    15..=40 => Vec2::X,
                    _ => Vec2::NEG_X,
                };
                let previous = motion;
                motion.advance(Vec2::ZERO, Some(facing), 16., dt);
                let sample = trainer.advance(&previous, &motion, Some(facing), Vec2::ZERO, 0.3, dt);
                idle.sample_field(rig, &gait, frame as f32 * dt, Some(sample), &mut pose);
                for side in [0, 1] {
                    let after = gait.sole_contacts(rig, &pose, side);
                    for (point, baseline) in after.into_iter().zip(soles[side]) {
                        let lift = (point.y - baseline.y) * REFERENCE_HEIGHT / rig.height;
                        assert!(
                            (lift - sample.steps[side].y).abs() < 0.0005,
                            "{kind:?} frame {frame} shoe {side} actual lift {lift}"
                        );
                    }
                }
            }
        }
    }
}


#[cfg(test)]
#[test]
fn speech_accents_only_while_printing_and_settle_after_close() {
    let mut motion = SpeechMotion::default();
    for _ in 0..30 { motion.advance(true, true, 1./60.); }
    assert!(motion.focus > 0.95 && motion.emphasis > 0.95);
    let mut speech = Gesture::default();
    motion.apply(&mut speech, 0.2, false);
    assert!(speech.signal[0] > 0.09 && speech.signal[1] == 0.);
    let mut carrying = Gesture::default();
    motion.apply(&mut carrying, 0.2, true);
    assert_eq!(carrying.signal, [0.,0.]);
    for _ in 0..60 { motion.advance(true, false, 1./60.); }
    assert!(motion.focus > 0.99 && motion.emphasis < 0.001);
    for _ in 0..90 { motion.advance(false, false, 1./60.); }
    assert_eq!(motion.focus, 0.);
    assert_eq!(motion.emphasis, 0.);
}


#[cfg(test)]
#[test]
fn native_throw_clock_has_anticipation_release_and_recovery() {
    let start = throw_gesture(0.);
    let wind = throw_gesture(0.35);
    let release = throw_gesture(THROW_RELEASE);
    let finish = throw_gesture(1.);
    assert!(wind.dip > 0.02 && wind.shoulder > 0.12);
    assert!(release.signal[1] > 0.95 && release.shoulder < -0.25);
    assert!(release.signal[0] < 0.28);
    assert_eq!(finish.signal, start.signal);
    assert_eq!(finish.dip, 0.);
    for frame in 1..=26 {
        let before = throw_gesture((frame-1) as f32/26.);
        let next = throw_gesture(frame as f32/26.);
        assert!((next.signal[1] - before.signal[1]).abs() < 0.30);
    }
}


#[cfg(test)]
#[test]
fn overhand_release_rotates_the_real_upper_and_forearm_together() {
    let wind = TrainerPose::throwing(0.35).throwing_arm(1).unwrap();
    let launch = TrainerPose::throwing(THROW_RELEASE).throwing_arm(1).unwrap();
    assert!(wind[0].z < -0.5 && wind[1].y > 0.8);
    assert!(launch[0].z > 0.9 && launch[1].z > 0.9);
    assert!(TrainerPose::throwing(0.35).throwing_arm(0).is_none());
    assert!(TrainerPose::throwing(0.35).throw_grip() > 0.99);
    assert!(TrainerPose::throwing(0.79).throw_grip() < 0.01);
    for i in 0..=26 {
        for arm in TrainerPose::throwing(i as f32/26.).throwing_arm(1).unwrap() {
            assert!(arm.is_finite() && (arm.length()-1.).abs()<1e-5);
        }
    }
}
