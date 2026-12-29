//! Sample the actor and the sprung rod together, in rider space. The
//! original animation's forty-frame cast and four hook pulls are the clock.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::{IVec2, Quat, Transform, Vec3};

use super::{CastDrawing, Rod, Stage};
use crate::bicycle::{self, PaddleStroke};
use crate::human_locomotion::rotate_world;
use crate::open_people::PersonRig;

pub(super) const AXLE: Vec3 = Vec3::new(-0.0463, -0.043, 0.0542);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Pose {
    pub(super) rod: Rod,
    pub(super) water: IVec2,
    pub(super) aboard: bool,
    pub(super) alert: bool,
    pub(super) grip: Vec3,
    pub(super) angle: Quat,
    pub(super) crank: Quat,
    pub(super) flex: f32,
    pub(super) flight: f32,
    pub(super) dip: f32,
    pub(super) wash: Option<f32>,
    pub(super) twitch: f32,
    lean: f32,
    watch: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Pose {
    pub(in crate::new_bark_actors) fn sample(action: CastDrawing, aboard: bool, bike: bool, still: bool) -> Self {
        let stage = match (action.stage, still) {
            (Stage::Cast(_), true) => Stage::Hold { bite: false },
            (Stage::Hook(_), true) => Stage::Hold { bite: true },
            (stage, _) => stage,
        };
        // Wind back, unload, then let the blank rebound through the first
        // spreading ring. The cork leaves the rod a beat after the hand.
        let mut pitch = 1.12;
        let mut draw = 0.;
        let mut pull = 0.;
        let mut flight = 1.;
        let mut dip = 0.;
        let mut wash = None;
        let mut twitch = 0.;
        let mut turns = 0.;
        let mut bend = 0.15;
        match stage {
            Stage::Cast(frame) => {
                let f = f32::from(frame);
                let release = ease((f - 4.) / 9.);
                let recover = ease((f - 13.) / 9.);
                draw = 1. - release;
                pitch += -draw * (0.64 + 0.56 * ease(f / 4.)) + 0.34 * (release - recover);
                bend += -0.49 * (ease((f - 4.) / 5.) - release)
                    + 0.24 * (release - recover);
                flight = ((f - 9.) / 11.).clamp(0., 1.);
                if frame >= 20 {
                    let t = ((f - 20.) / 19.).min(1.);
                    dip = (t * TAU * 2.).sin() * 0.036 * (1. - t).powi(2);
                    wash = Some(t);
                }
            }
            Stage::Hook(frame) => {
                let t = (f32::from(frame) / 32.).min(1.);
                let grip = ease(t * 5.);
                let knock = (TAU * 4. * t).sin() * (1. - t);
                pull = grip * (1. + 0.24 * knock);
                turns = ease(t);
                twitch = knock;
                dip = 0.023 * grip + 0.071 * knock.max(0.);
                bend += 0.85 * pull + 0.28 * knock;
                wash = Some((2. * t).fract());
            }
            Stage::Alert | Stage::Hold { bite: true } => {
                pull = 1.;
                turns = 1.;
                bend = 1.;
                dip = 0.023;
            }
            Stage::Hold { bite: false } => {}
        }
        let raise = draw + 0.83 * pull;
        let base = if aboard { 0.332 } else if bike { 0.866 } else { 0.7 };
        let grip = Vec3::new(
            0.11 + 0.062 * draw,
            base + 0.131 * raise,
            0.283 + if bike { 0.042 } else { 0. } - 0.076 * raise,
        );
        // Cast to the left of a canoe's prow, clear of the stowed paddle.
        let sweep = if aboard { 0.239 } else { 0.034 };
        let angle = Quat::from_rotation_y(sweep) * Quat::from_rotation_x(pitch - 0.54 * pull);
        Self {
            rod: action.rod,
            water: action.water,
            aboard,
            alert: stage == Stage::Alert,
            grip,
            angle,
            crank: Quat::from_rotation_x(TAU * turns + 0.82),
            flex: bend * match action.rod {
                Rod::Cane => 1.06,
                Rod::Glass => 0.92,
                Rod::Lacquer => 0.78,
            },
            flight,
            dip,
            wash,
            twitch,
            lean: (if bike { -0.27 } else { 0.136 }) - 0.224 * raise,
            watch: 0.29 * flight - 0.09 * pull,
        }
    }

    /// Aim the upper body and solve both contact points after the legs are set.
    pub(crate) fn fit(self, rig: &PersonRig, joints: &mut [Transform], scale: Vec3) {
        if self.aboard {
            bicycle::seat_legs(rig, joints, scale, PaddleStroke::BENCH_HEIGHT);
        }
        let torso = Quat::from_rotation_x(self.lean);
        rotate_world(rig, joints, rig.skin_nodes[rig.chest_joint], torso);
        rotate_world(
            rig, joints, rig.skin_nodes[rig.head_joint],
            Quat::from_rotation_x(self.watch) * torso.inverse(),
        );
        let support = self.angle * Quat::from_rotation_z(FRAC_PI_2);
        let (second, bearing) = if self.rod == Rod::Cane {
            // Grip low on the split cane. No reel on the Old Rod.
            (self.grip - self.angle * Vec3::Y * 0.122, support)
        } else {
            let crank = AXLE + self.crank * Vec3::new(-0.055, 0.0318, 0.);
            (self.grip + self.angle * crank, Quat::IDENTITY)
        };
        let wrist = Vec3::new(0., 0.0165, -0.0535);
        let curl = Quat::from_rotation_x(1.05);
        bicycle::fit_grips(
            rig, joints, scale,
            [
                (self.grip + support * wrist, support * curl),
                (second + bearing * wrist, bearing * curl * Quat::from_rotation_y(PI)),
            ],
        );
    }
}
