//! Fixed-camera motion sheets. Advance one history per character, including
//! the travel preceding the transition. No field session or save is involved.

use bevy::math::Vec2;
use bevy::prelude::{Query, Transform, With};
use crystal_core::timing::GB_FRAME_DURATION_SECONDS;
use crystal_render_api::VisualBattleSide;
use crystal_render_api::VisualGroundGait::{self, Running, Standing, Walking};

use super::{Motion, TrainerMotion, TrainerPose};
use crate::bicycle::{PaddleStroke, Ride};
use crate::human_locomotion::{REFERENCE_HEIGHT, stride_scale};
use crate::new_bark_actors::canoe::{Bank, Cycle, Landing};
use crate::new_bark_actors::character_meshes::CharacterKind;
use crate::new_bark_actors::stride::StridePlayback;
use crate::new_bark_actors::{ModeledActor, PLAYER_PRESENTATION_SCALE, Travel};
use crate::open_people_skin::{Mode, Person};

#[derive(Default, Clone, Copy)]
pub(crate) struct Cell {
    pub(crate) seconds: f32,
    pub(crate) yaw: f32,
    pub(crate) frame: Frame,
    pub(crate) landing: Option<Landing>,
    pub(crate) boarding: Option<f32>,
    departure: Option<[Frame; 2]>,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Frame {
    phase: f32,
    contact: f32,
    run: f32,
    weight: f32,
    pub(crate) pose: Option<TrainerPose>,
    pub(crate) afloat: Option<PaddleStroke>,
    pub(crate) ride: Option<Ride>,
    pub(crate) hop: Option<(f32, f32)>,
}

impl Frame {
    fn mode(self) -> Mode {
        Mode::for_mount(self.ride.is_some(), self.afloat.is_some())
    }

    fn apply(
        self,
        person: &mut Person,
        time: f32,
        joints: &mut Query<&mut Transform, With<ModeledActor>>,
    ) {
        person.bicycle = self.ride;
        person.canoe = self.afloat;
        person.surfing = self.afloat.is_some();
        person.trainer_pose = self.pose;
        person.run_blend = self.run;
        person.hop_step = self.hop.filter(|_| self.ride.is_none());
        person.update_contact(self.phase, self.contact, self.weight, time, None, joints);
    }
}

impl Cell {
    pub(crate) fn bike(self) -> Option<(Ride, f32)> {
        let active = self.frame.ride;
        let ride = active.or_else(|| self.departure?[1].ride)?;
        let opacity = if self.departure.is_some() {
            Ride::opacity(self.seconds, active.is_some())
        } else {
            1.
        };
        (opacity > 0.).then_some((ride, opacity))
    }

    pub(crate) fn apply(
        self,
        person: &mut Person,
        time: f32,
        joints: &mut Query<&mut Transform, With<ModeledActor>>,
    ) {
        if let Some([prior, last]) = self.departure {
            // Reconstruct the same two outgoing samples for each still.
            // The warm-up passes of the camera must not advance this clock.
            let dt = GB_FRAME_DURATION_SECONDS as f32;
            person.prepare_travel(None, 0.);
            prior.apply(person, time - self.seconds - dt, joints);
            person.prepare_travel(Some(last.mode()), dt);
            last.apply(person, time - self.seconds, joints);
            person.prepare_travel(Some(self.frame.mode()), self.seconds);
        }
        if let Some(landing) = self.landing {
            person.stow_paddle(landing.paddle_motion);
        }
        self.frame.apply(person, time, joints);
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Sequence {
    Travel(Transition),
    Ledge { bicycle: bool },
    Throw,
    Challenge,
}

#[derive(Clone, Copy)]
pub(crate) struct Transition {
    before: VisualGroundGait,
    after: VisualGroundGait,
    approach: Vec2,
    facing: Vec2,
    frames: [usize; 8],
    from: Mode,
    to: Mode,
}

impl Sequence {
    pub(crate) fn new(name: &str, canoe: bool, bicycle: bool) -> Self {
        match name {
            "ledge" if !canoe => Self::Ledge { bicycle },
            "throw" if !canoe && !bicycle => Self::Throw,
            "challenge" if !canoe && !bicycle => Self::Challenge,
            _ => Self::Travel(Transition::new(name, canoe, bicycle)),
        }
    }

    pub(crate) fn sample(self, kind: CharacterKind) -> [Cell; 8] {
        let tick = GB_FRAME_DURATION_SECONDS as f32;
        let pose = |seconds, trainer| Cell {
            seconds,
            frame: Frame { pose: Some(trainer), ..Frame::default() },
            ..Cell::default()
        };
        match self {
            Self::Travel(change) => change.sample(kind, false),
            Self::Ledge { bicycle } => {
                let action = if bicycle { "ride" } else { "slowdown" };
                let mut change = Transition::new(action, false, bicycle);
                change.frames = [0, 2, 5, 8, 12, 15, 20, 30];
                change.sample(kind, true)
            }
            // Include the two native frames that straddle the release.
            Self::Throw => [0., 4., 8., 12., 15., 16., 22., 26.]
                .map(|i| pose(1.8 + i * tick, TrainerPose::battle(VisualBattleSide::Player).with_throw(i / 26.))),
            Self::Challenge => [0., 11., 21., 30., 39., 51., 69., 98.]
                .map(|i| pose(i * tick, TrainerPose::battle(VisualBattleSide::Enemy))),
        }
    }
}

impl Transition {
    fn new(name: &str, canoe: bool, bicycle: bool) -> Self {
        let straight = Vec2::NEG_Y;
        let mode = Mode::for_mount(bicycle, canoe);
        let change = match (mode, name) {
            (Mode::Bike, "mount") => Some((Mode::Foot, mode, Standing, Running)),
            (Mode::Bike, "dismount") => Some((mode, Mode::Foot, Standing, Standing)),
            (Mode::Canoe, "launch") => Some((Mode::Foot, mode, Walking, Walking)),
            (Mode::Canoe, "land") => Some((mode, Mode::Foot, Walking, Walking)),
            _ => None,
        };
        if let Some((from, to, before, after)) = change {
            return Self {
                before, after, from, to, approach: straight, facing: straight,
                frames: [0, 1, 3, 5, 7, 10, 13, 19],
            };
        }
        if bicycle {
            let change = [0, 2, 4, 7, 11, 15, 21, 32];
            let (before, after, facing, frames) = match name {
                "start" => (Standing, Running, straight, change),
                "ride" => (Running, Running, straight, [0, 4, 9, 13, 18, 22, 27, 31]),
                "stop" => (Running, Standing, straight, [0, 2, 4, 7, 11, 18, 26, 40]),
                "turn" => (Standing, Standing, Vec2::NEG_X, change),
                "corner" => (Running, Running, Vec2::X, change),
                "corner-left" => (Running, Running, Vec2::NEG_X, change),
                "reverse" => (Running, Running, Vec2::Y, [0, 3, 6, 10, 15, 19, 24, 36]),
                _ => panic!("unknown bicycle movement for the character reviewer: {name}"),
            };
            return Self { before, after, approach: straight, facing, frames, from: mode, to: mode };
        }
        if canoe {
            if name == "turn-back" {
                return Self {
                    before: Standing,
                    after: Standing,
                    approach: Vec2::X,
                    facing: straight,
                    frames: [0, 2, 4, 6, 10, 16, 21, 35],
                    from: mode,
                    to: mode,
                };
            }
            let frames = [0, 3, 6, 10, 15, 21, 28, 39];
            let (before, after, facing) = match name {
                "start" => (Standing, Walking, straight),
                "stop" => (Walking, Standing, straight),
                "speedup" => (Walking, Running, straight),
                "slowdown" => (Running, Walking, straight),
                "turn" => (Standing, Standing, Vec2::NEG_X),
                "turn-right" => (Standing, Standing, Vec2::X),
                "corner" => (Walking, Walking, Vec2::X),
                "corner-left" => (Walking, Walking, Vec2::NEG_X),
                "reverse" => (Walking, Walking, Vec2::Y),
                _ => panic!("unknown canoe movement for the character reviewer: {name}"),
            };
            return Self { before, after, approach: straight, facing, frames, from: mode, to: mode };
        }
        let transition = [0, 2, 4, 7, 10, 14, 19, 26];
        let approach = if name == "turn-back" { Vec2::X } else { straight };
        let (before, after, facing, frames) = match name {
            "turn" => (Standing, Standing, Vec2::NEG_X, [0, 3, 6, 10, 15, 20, 29, 58]),
            "turn-back" => (Standing, Standing, Vec2::NEG_X, [0, 5, 13, 18, 22, 29, 38, 61]),
            "walk" => (Walking, Walking, straight, [0, 5, 9, 14, 18, 23, 28, 32]),
            "run" => (Running, Running, straight, [0, 3, 6, 9, 12, 15, 18, 21]),
            "start" => (Standing, Running, straight, transition),
            "speedup" => (Walking, Running, straight, transition),
            "slowdown" => (Running, Walking, straight, transition),
            "stop" => (Running, Standing, straight, [0, 2, 4, 7, 10, 13, 16, 30]),
            "corner" => (Running, Running, Vec2::X, transition),
            "reverse" => (Running, Running, Vec2::Y, [0, 3, 6, 9, 12, 15, 19, 24]),
            _ => panic!("unknown field movement for the character reviewer: {name}"),
        };
        Self { before, after, approach, facing, frames, from: mode, to: mode }
    }

    fn sample(self, kind: CharacterKind, ledge: bool) -> [Cell; 8] {
        let dt = GB_FRAME_DURATION_SECONDS as f32;
        let look = crate::npc_appearance::look(kind);
        let player = matches!(look.texture_key, "mn_player_m" | "mn_player_f" | "chris" | "kris");
        let base = if player { PLAYER_PRESENTATION_SCALE } else { 1. };
        let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
        let mut cycle = Cycle::default();
        let mut ride = if self.from == Mode::Foot && self.to == Mode::Bike {
            Ride::ready(1)
        } else {
            Ride::default()
        };
        let mut history = TrainerMotion::default();
        let mut playback = StridePlayback::default();
        let mut cells = [Cell::default(); 8];
        let mut foot = Vec2::ZERO;
        // Arrive at the change of input with the blade in the water.
        let warmup = match self.from {
            Mode::Canoe if self.approach.x != 0. => 12,
            Mode::Canoe if self.before == Walking && self.facing.x != 0. => 12,
            Mode::Canoe => 19,
            // Request the half turn just before the quarter turn settles.
            Mode::Foot if self.approach != Vec2::NEG_Y => 26,
            _ => 42,
        };
        let mut departure = [Frame::default(); 2];
        let mut bank = None;
        for tick in 1..=warmup + self.frames[7] {
            let (gait, heading, mode) = if tick <= warmup {
                (self.before, self.approach, self.from)
            } else {
                (self.after, self.facing, self.to)
            };
            let mounted = mode != Mode::Foot;
            let scale = base * match mode {
                Mode::Bike => crate::bicycle::frame_scale(kind),
                Mode::Canoe => 1.,
                Mode::Foot => look.height / REFERENCE_HEIGHT,
            };
            let stride = if mounted { 1. } else { stride_scale(kind) };
            // The shell holds the previous gait through a 16-tick ledge
            // crossing even for the rider, who normally travels faster.
            let step = tick.saturating_sub(warmup);
            let distance = match gait {
                _ if ledge && (1..=16).contains(&step) => 0.125,
                Standing => 0.,
                Walking => 0.125,
                Running => 0.25,
            };
            foot += heading * distance;
            let previous = motion;
            let hop = (ledge && (1..16).contains(&step)).then(|| {
                let p = step as f32 / 16.;
                (p, 4. * p * (1. - p))
            });
            let gait = Some(if hop.is_some() { self.before } else { gait });
            if mode == Mode::Bike {
                ride.ledge(hop.map(|(p, _)| p), dt);
            }
            let travel = match mode {
                Mode::Bike => Travel::Bike {
                    ride: &mut ride,
                    wheels: &mut playback,
                    gait,
                    reduced: false,
                },
                Mode::Canoe => Travel::Canoe { gait },
                Mode::Foot => Travel::Foot { gait, width: look.width },
            };
            motion.advance_with_stride(foot, Some(heading), scale, dt, stride, travel);
            let time = tick.saturating_sub(warmup) as f32 * dt;
            let crossing = (self.from != self.to && time > 0. && time < PaddleStroke::TRANSFER_TIME)
                .then_some(time / PaddleStroke::TRANSFER_TIME);
            let afloat = (mode == Mode::Canoe).then(|| cycle.advance(&motion, dt, false, crossing));
            if tick == warmup && self.to == Mode::Foot {
                bank = afloat.map(|stroke| Bank::new(&motion, 0., stroke));
            }
            let (pose, phase) = if mounted {
                (None, motion.phase)
            } else {
                history.ledge(hop.map(|(p, _)| p), dt);
                let pose = history.advance(&previous, &motion, Some(heading), Default::default(), 0., dt);
                (Some(pose), playback.sample(&previous, &motion, dt))
            };
            let frame = Frame {
                phase,
                contact: motion.phase,
                run: motion.run_weight,
                weight: motion.walk_weight,
                pose,
                afloat,
                ride: (mode == Mode::Bike).then_some(ride),
                hop,
            };
            if tick <= warmup {
                departure = [departure[1], frame];
            }
            if let Some(i) = self.frames.iter().position(|&frame| tick == warmup + frame) {
                cells[i] = Cell {
                    seconds: time,
                    yaw: motion.yaw,
                    frame,
                    landing: bank.zip(crossing).map(|(start, t)| start.sample(&motion, 0., base, t)),
                    boarding: crossing.filter(|_| mode == Mode::Canoe),
                    departure: (self.from != self.to && tick > warmup).then_some(departure),
                };
            }
        }
        cells
    }
}
