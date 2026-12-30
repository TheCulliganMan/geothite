//! Brief changes of attention in the field. Sample the player once relative
//! to the creature's feet. Only the current render pose is modified.

use std::f32::consts::{PI, TAU};

use bevy::prelude::{Quat, Transform, Vec2};
use crystal_render_api::{VisualActor, VisualActorId, VisualWorldFrame};

use super::trainer_motion::LookAt;
use super::{
    CreatureScale, Motion, actor_ground_point, facing_yaw, player_eye_height, resolved_footing_height,
};
use crate::footing::tile_at_visual_point;
use crate::profile::{CellShape, SolidKind, shape_for_source_on_map};
use crate::regional_species::{
    self, BRUSH, CREST, EYE_TRACKS, EYES, Gait, HEAD, JAW, LEFT_BROW, RIGHT_BROW, RIGHT_CREST,
};
use crate::species_rig::{SpeciesRig, studio::Focus};

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn pulse(t: f32, start: f32, peak: f32, end: f32) -> f32 {
    ease((t - start) / (peak - start)) * ease((end - t) / (end - peak))
}

#[derive(Clone, Copy)]
pub(super) struct Visitor {
    bearing: f32,
    cells: f32,
    lift: f32,
    strength: f32,
    mutual: f32,
}

impl Visitor {
    pub(super) fn nearby(
        frame: &VisualWorldFrame,
        player: &VisualActor,
        foot: Vec2,
        head: f32,
        heights: &[f32],
    ) -> Option<Self> {
        let end = actor_ground_point(frame, player);
        let delta = end - foot;
        let cell = frame.tile_size.min_element();
        let distance = delta.length();
        if !(0.48..7.8).contains(&(distance / cell)) {
            return None;
        }
        let support = resolved_footing_height(frame, end, heights)?;
        let eye = support + player_eye_height(player) * cell * 2.;
        let count = (distance / (cell * 0.48)).ceil() as i32;
        // Short visual ray above the actual terrain. A tall occupied plot
        // or a raised bank in the way prevents a look through the wall.
        for i in 1..count {
            let t = i as f32 / count as f32;
            let sample = foot + delta * t;
            let ground = resolved_footing_height(frame, sample, heights)?;
            if ground > head + (eye - head) * t + 0.16 * cell {
                return None;
            }
            if distance * t < cell * 0.87 || distance * (1. - t) < cell * 0.87 {
                continue;
            }
            if !open_column(frame, sample) {
                return None;
            }
        }
        let mutual = player.facing.map_or(0., |forward| {
            ease((-forward.dot(delta) / distance - 0.52) / 0.43)
        });
        Some(Self {
            bearing: facing_yaw(delta),
            cells: distance / cell,
            lift: (eye - head).atan2(distance).clamp(-0.33, 0.59),
            strength: ease((7.8 - distance / cell) / 3.7),
            mutual,
        })
    }
}

/// Return one nearby creature's greeting. Reuse its clear sight line
/// and its own attention span, including the pause before a second look.
#[derive(Default)]
pub(super) struct Greeting {
    priority: f32,
    bearing: f32,
    pitch: f32,
    strength: f32,
}

impl Greeting {
    pub(super) fn consider(
        &mut self,
        visitor: Visitor,
        interest: &Interest,
        motion: &Motion,
        cover: f32,
    ) {
        let closeness = ease((6. - visitor.cells) / 2.5);
        let visible = 1. - ease((cover - 0.18) / 0.42);
        let engagement = visitor.mutual * closeness * visible * (1. - motion.walk_weight);
        let strength = engagement * interest.look.focus;
        // Stable while the creature turns its head. Do not switch between
        // two neighbours according to which is further through a nod.
        let priority = engagement / visitor.cells;
        if strength < 0.012 || priority <= self.priority {
            return;
        }
        self.priority = priority;
        self.bearing = visitor.bearing + PI;
        self.pitch = 0.66 * visitor.lift;
        self.strength = strength;
    }

    pub(super) fn reply(&self, motion: &Motion) -> LookAt {
        if self.strength == 0. {
            return LookAt::default();
        }
        let yaw = (self.bearing - motion.yaw + PI).rem_euclid(TAU) - PI;
        let rest = ease((motion.still_for - 0.10) / 0.23) * (1. - motion.walk_weight);
        let facing = ease((1.12 - yaw.abs()) / 0.41);
        LookAt {
            yaw: yaw.clamp(-0.53, 0.53),
            pitch: self.pitch,
            weight: self.strength * rest * facing,
        }
    }
}

#[derive(Default)]
struct Look {
    watching: bool,
    met: bool,
    age: f32,
    away: f32,
    eyes: Vec2,
    head: Vec2,
    focus: f32,
    tilt: f32,
}

pub(super) struct Interest {
    mode: Gait,
    studio: Option<Focus>,
    pub(super) height: f32,
    phase: f32,
    tempo: f32,
    look: Look,
}

/// Authored barriers block both a line of sight and a wing passing over a shoulder.
pub(super) fn open_column(frame: &VisualWorldFrame, sample: Vec2) -> bool {
    let Some(tile) = tile_at_visual_point(frame, sample) else { return false; };
    let Some(source) = super::source_at(frame, tile) else { return false; };
    let map = frame.scenery_map_at(tile.x, tile.y);
    let shape = shape_for_source_on_map(map, source);
    let high = matches!(shape, CellShape::RaisedTop { .. } | CellShape::Cutout { .. })
        && matches!(
            shape.solid_kind(),
            SolidKind::Building | SolidKind::Tree | SolidKind::Ship | SolidKind::Rock
        );
    !high && !matches!(shape, CellShape::FacadeBand { .. } | CellShape::Waterfall)
}

fn focus_height(rig: &SpeciesRig) -> Option<f32> {
    if let Some(studio) = &rig.studio {
        Some(studio.focus.height)
    } else {
        rig.joints.get(HEAD).map(|joint| joint.bind.translation.y)
    }
}

/// Keep the beak clear of the cap at the bottom of an idle beat. Rise
/// a little farther as the trainer passes under a wing on a reversal.
pub(super) fn cruising_height(
    rig: &SpeciesRig,
    frame: &VisualWorldFrame,
    player: &VisualActor,
    foot: Vec2,
    scale: CreatureScale,
) -> f32 {
    if regional_species::gait(rig.species.name()) != Some(Gait::Wing) {
        return 0.;
    }
    let Some(head) = focus_height(rig) else { return 0. };
    let Some(crown) = super::modeled_character_height(frame, player) else { return 0. };
    let base = if rig.studio.is_some() { rig.hover_clearance } else { 0.16 };
    let rise = crown + 0.075 * scale.square - (head + base) * scale.model;
    let cruise = rise.clamp(0.38 * scale.square, 1.56 * scale.square);
    // Measure separation on the map so that orbiting the camera can
    // never move the partner. The ground trail stays one square long.
    let gap = foot.distance(actor_ground_point(frame, player)) / scale.square;
    let clearance = (crown - cruise).clamp(0., 0.30 * scale.square);
    cruise + clearance * ease((1. - gap) / 0.62)
}

impl Interest {
    pub(super) fn new(id: VisualActorId, rig: &SpeciesRig) -> Option<Self> {
        let VisualActorId::Object(id) = id else {
            return None;
        };
        let name = rig.species.name();
        let mode = regional_species::gait(name)?;
        let studio = rig.studio.as_ref().map(|performance| performance.focus);
        if studio.is_none() && rig.joints.len() < EYES {
            return None;
        }
        let height = focus_height(rig)?;
        let hash = name.bytes().fold(id.wrapping_mul(0x9e37_79b9), |seed, byte| {
            seed.rotate_left(7).wrapping_add(u32::from(byte)).wrapping_mul(0x0100_0193)
        });
        let phase = (hash & 65535) as f32 / 65536.;
        let period = rig.clip(crate::species_rig::Clip::Idle).duration;
        let tempo = (period * 0.24).clamp(0.72, 1.46) * (0.92 + phase * 0.16);
        Some(Self {
            mode,
            studio,
            height,
            phase,
            tempo,
            look: Look::default(),
        })
    }

    pub(super) fn initial_phase(&self) -> f32 {
        self.phase
    }

    pub(super) fn settle(&mut self) {
        self.look = Look::default();
    }

    pub(super) fn advance(
        &mut self,
        target: Option<Visitor>,
        motion: &Motion,
        delta: f32,
        pose: &mut [Transform],
    ) {
        let dt = delta.clamp(0., 0.1);
        let look = &mut self.look;
        let mut point = Vec2::ZERO;
        let mut strength = 0.;
        let mut mutual = 0.;
        if let Some(visitor) = target {
            let offset = visitor.bearing - motion.yaw;
            let angle = offset.sin().atan2(offset.cos());
            // Ignore someone behind the creature. Attentive eyes lead,
            // while the head stays within a comfortable range of the neck.
            let view = ease((1.93 - angle.abs()) / 0.65);
            strength = visitor.strength * view * ease((motion.still_for - 0.09) / 0.24);
            point = Vec2::new(angle.clamp(-1.14, 1.14), visitor.lift);
            mutual = visitor.mutual;
        }
        if strength > 0.26 && !look.watching {
            look.watching = true;
            look.met = false;
            look.age = 0.;
        }
        if look.watching && !look.met && strength * mutual > 0.26 {
            look.met = true;
            // A partner often comes to rest behind the player. If the
            // player turns around later, offer the quiet second look once
            // without replaying the ear flick and nod on every pivot.
            if look.age > 2.72 {
                look.age = 3.2 + self.phase;
            }
        }
        if strength > 0.10 {
            look.away = 0.;
        } else {
            look.away += dt;
            if look.away > 0.81 {
                look.watching = false;
            }
        }
        look.age += dt / self.tempo;
        let t = look.age - 0.045 - self.phase * 0.127;
        let greet = if look.watching { strength } else { 0. };
        let look_back = pulse(t, 3.2 + self.phase, 3.52 + self.phase, 4.8 + self.phase);
        // A visitor receives a welcome once per approach. Remaining beside
        // a resting Pokémon lets it settle back into its own idle clip.
        let hold = ease(t / 0.087) * (1. - ease((t - 1.01 - self.phase * 0.76) / 0.76));
        let focus = greet * (hold + look_back * 0.67 * mutual);
        let ear = greet * (pulse(t, 0.08, 0.236, 0.48) - pulse(t, 0.29, 0.42, 0.59) * 0.56);
        let nod = greet * pulse(t, 0.44, 0.58, 0.82);
        let response = |speed: f32| 1. - (-speed * dt / self.tempo).exp();
        look.focus += (focus - look.focus) * response(12.);
        look.eyes += (point * focus - look.eyes) * response(29.);
        look.head += (point * focus - look.head) * response(6.9);
        let sign = if self.phase < 0.5 { -1. } else { 1. };
        let tilt = sign * pulse(t, 0.195, 0.46, 1.49) * greet * (0.57 + 0.43 * mutual);
        look.tilt += (tilt - look.tilt) * response(9.);
        let weight = (1. - motion.walk_weight) * (1. - motion.turn_lead.abs()).max(0.);
        if weight < 0.001 || look.focus + look.tilt.abs() + look.head.length() < 0.001 {
            return;
        }

        let (turn, cock, dip) = match self.mode {
            Gait::Wing => (0.49, 0.26, 0.075),
            Gait::Bound => (0.43, 0.175, 0.10),
            Gait::Hop => (0.34, 0.195, 0.134),
            Gait::Hover => (0.32, 0.18, 0.062),
            Gait::Step => (0.42, 0.119, 0.12),
            Gait::Swim | Gait::Slide => (0.23, 0.095, 0.043),
        };
        let yaw = weight * look.head.x * turn;
        let pitch = weight * (-look.head.y * turn * 0.83 + dip * nod);
        let tilt = weight * look.tilt * cock;
        let glance = Quat::from_rotation_y(yaw)
            * Quat::from_rotation_x(pitch)
            * Quat::from_rotation_z(tilt);
        let listen = weight * ear;
        if let Some(focus) = self.studio {
            focus.greet(pose, glance, listen);
            return;
        }
        regional_species::turn_head(pose, glance, Quat::from_rotation_z(-tilt * 0.39));
        let first = if sign > 0. { RIGHT_CREST } else { CREST };
        pose[first].rotation *= Quat::from_rotation_x(-0.19 * listen);
        let brow = if first == CREST { LEFT_BROW } else { RIGHT_BROW };
        pose[brow].translation.y += 0.013 * listen;
        pose[JAW].rotation *= Quat::from_rotation_x(nod * weight * 0.097);
        if matches!(self.mode, Gait::Bound | Gait::Hop | Gait::Step) {
            let swish = (t * 2.46 * TAU).sin() * pulse(t,0.13,0.39,1.24);
            pose[BRUSH].rotation *= Quat::from_rotation_y(weight * greet * swish * 0.26);
        }

        // Retain each socket's independent blink and pupil depth. A fast
        // eye shift is followed by a smaller correction as the head arrives.
        let gaze = look.eyes - look.head * 0.59;
        for [lid, pupil, _] in pose[EYES..].as_chunks_mut::<EYE_TRACKS>().0 {
            let radius = pupil.translation.z * lid.scale.y;
            let track = weight * look.focus;
            pupil.translation.x = pupil.translation.x * (1. - track)
                + radius * weight * (0.265 * gaze.x).clamp(-0.21, 0.21);
            pupil.translation.y = pupil.translation.y * (1. - track)
                + radius * weight * (0.32 * gaze.y).clamp(-0.135, 0.135);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec2;

    use super::{Greeting, Motion};

    #[test]
    fn a_greeting_yields_to_a_step_or_turn_away() {
        let mut motion = Motion::new(Vec2::ZERO, Vec2::NEG_Y);
        for pitch in [0.35, -0.14] {
            let greeting = Greeting { strength: 1., bearing: -0.22, pitch, priority: 1. };
            let subject = greeting.reply(&motion);
            assert_eq!(subject.weight, 1.);
            assert_eq!(subject.pitch, pitch);
            assert!((subject.yaw + 0.22).abs() < 0.0001);
            motion.still_for = 0.;
            assert_eq!(greeting.reply(&motion).weight, 0.);
            motion.still_for = 1.;
            let away = Motion::new(Vec2::ZERO, Vec2::Y);
            assert_eq!(greeting.reply(&away).weight, 0.);
        }
    }
}
