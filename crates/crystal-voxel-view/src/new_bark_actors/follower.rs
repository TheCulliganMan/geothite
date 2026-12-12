//! A companion notices a stationary trainer turning back. All observations are
//! in map space, and all gestures layer onto the current skin's sampled pose.

use std::f32::consts::PI;

use bevy::prelude::{Quat, Transform, Vec2};
use crystal_render_api::{VisualActorId, VisualWorldFrame};

use super::Motion;
use crate::regional_species;
use crate::species_rig::{Species, SpeciesRig};

enum Gesture {
    Regional,
    Heads(Vec<usize>),
    WholeBody { height: f32, bank: f32 },
}

impl Gesture {
    fn for_rig(rig: &SpeciesRig) -> Self {
        if crate::is_regional_species(rig.species.name()) {
            return Self::Regional;
        }
        // Only turn actual head pivots. Their children (jaw, ears, antennae)
        // already follow. Several skeletons have numbered, independent heads.
        let mut heads = Vec::new();
        for (index, joint) in rig.joints.iter().enumerate() {
            let name = joint.name.rsplit('/').next().unwrap_or_default();
            let is_head = name == "head"
                || name
                    .strip_prefix("head_")
                    .is_some_and(|suffix| suffix.parse::<u8>().is_ok());
            if !is_head {
                continue;
            }
            // A generated legacy skeleton can reserve a neck without binding
            // any geometry to it. In that case use the whole-body response.
            if matches!(rig.species, Species::Procedural(_))
                && !rig
                    .joint_indices
                    .iter()
                    .any(|ids| usize::from(ids[0]) == index)
            {
                continue;
            }
            heads.push(index);
        }
        if !heads.is_empty() {
            return Self::Heads(heads);
        }
        // A shell, orb or glyph has no neck to nod. Keep the bank small
        // enough that the lower edge clears the floor throughout its lift.
        let (lo, hi) = rig.neutral_bounds;
        let height = hi.y - lo.y;
        let half_width = lo.x.abs().max(hi.x.abs());
        Self::WholeBody {
            height,
            bank: (0.055 * height).atan2(half_width).min(0.18),
        }
    }
}

struct Look {
    trainer: Vec2,
    companion: Vec2,
    facing: Vec2,
    towards: Vec2,
}

impl Look {
    fn sample(frame: &VisualWorldFrame, companion: Vec2) -> Option<Self> {
        let player = frame
            .actors
            .iter()
            .find(|a| a.id == VisualActorId::Player)?;
        let trainer = super::world_foot(frame, player);
        Some(Self {
            trainer,
            companion,
            facing: player.facing?.try_normalize()?,
            towards: (companion - trainer).try_normalize()?,
        })
    }

    fn looking_back(&self) -> bool {
        self.facing.dot(self.towards) > 0.75
    }
}

pub(super) struct Attention {
    gesture: Gesture,
    previous: Option<Look>,
    elapsed: Option<f32>,
    gaze: f32,
}

impl Attention {
    pub(super) fn new(rig: &SpeciesRig) -> Self {
        Self {
            gesture: Gesture::for_rig(rig),
            previous: None,
            elapsed: None,
            gaze: 0.,
        }
    }

    fn observe(&mut self, sample: Option<Look>, motion: &Motion, dt: f32) {
        let mut target = 0.;
        if let (Some(now), Some(last)) = (&sample, &self.previous)
            && now.trainer.abs_diff_eq(last.trainer, 0.01)
            && now.companion.abs_diff_eq(last.companion, 0.01)
            && motion.still_for > 0.12
        {
            // An edge, never an idle timer. A brief lead-in lets movement
            // cancel a turn on the way through before the reply starts.
            if now.looking_back() && !last.looking_back() && now.facing.dot(last.facing) < 0.9 {
                self.elapsed = Some(0.);
            } else if let Some(t) = &mut self.elapsed {
                *t += dt;
                if *t >= 1.1 || !now.looking_back() && *t <= 0.12 {
                    self.elapsed = None;
                }
            }
            // At a corner the trail tangent may no longer point directly at
            // the trainer. Let the eyes find them without moving the feet.
            let angle = super::facing_yaw(-now.towards) - motion.yaw;
            target = angle.sin() * 0.34;
        } else {
            self.elapsed = None;
        }
        self.gaze += (target - self.gaze) * (1. - (-9. * dt).exp());
        self.previous = sample;
    }

    pub(super) fn animate(
        &mut self,
        frame: Option<&VisualWorldFrame>,
        motion: &Motion,
        dt: f32,
        swimming: bool,
        pose: &mut [Transform],
    ) {
        let Some(frame) = frame else {
            // Reduced motion must never replay a look made while disabled.
            self.previous = None;
            self.elapsed = None;
            self.gaze = 0.;
            return;
        };
        self.observe(Look::sample(frame, motion.last_world_foot), motion, dt);
        let t = self.elapsed.unwrap_or_default();
        let turn = (motion.turn_lead + self.gaze).clamp(-0.55, 0.55);
        if t == 0. && turn == 0. {
            return;
        }
        let pulse = |start: f32, end: f32| {
            let phase = ((t - start) / (end - start)).clamp(0., 1.);
            (PI * phase).sin().powi(2)
        };
        // Lift the chin, dip in recognition, then ease back into the
        // ongoing idle. Overlapping pulses keep the two beats connected.
        let perk = pulse(0.12, 0.60);
        let nod = pulse(0.40, 0.91);
        let release = pulse(0.72, 1.10);
        let pitch = -0.17 * perk + 0.21 * nod - 0.05 * release;
        match &self.gesture {
            Gesture::Regional => {
                if turn != 0. {
                    regional_species::look_into_turn(pose, turn, motion.walk_weight);
                }
                if t > 0. {
                    regional_species::nod(pose, pitch, -0.10 * perk, 0.14 * (perk - nod));
                }
            }
            Gesture::Heads(heads) => {
                let rotation = Quat::from_rotation_y(0.64 * turn)
                    * Quat::from_rotation_x(pitch)
                    * Quat::from_rotation_z(0.16 * perk - 0.05 * release);
                for &index in heads {
                    pose[index].rotation = (rotation * pose[index].rotation).normalize();
                }
            }
            Gesture::WholeBody { height, bank } => {
                let lift = perk + 0.45 * nod;
                let depth = if swimming { 0.018 } else { 0.075 };
                pose[0].translation.y += height * depth * lift;
                pose[0].rotation =
                    Quat::from_rotation_z(bank * (perk - 0.45 * nod)) * pose[0].rotation;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species_rig;
    use crystal_render_api::VisualActor;

    fn frame() -> VisualWorldFrame {
        VisualWorldFrame {
            tile_size: Vec2::splat(8.),
            actors: vec![VisualActor {
                id: VisualActorId::Player,
                source_id: "chris".into(),
                model_palette: None,
                texture: Default::default(),
                center: Vec2::X * 16.,
                size: Vec2::splat(16.),
                facing: Some(Vec2::NEG_X),
                flip_x: false,
                above_priority: false,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn pokemon_follow_turn_back_gets_one_reply_then_rejoins_the_current_idle() {
        let regional = regional_species::tests::fixture("kindlit");
        for rig in [
            &regional,
            species_rig::for_species("PIKACHU").expect("headed rig"),
            species_rig::for_species("DODRIO").expect("three independent heads"),
            species_rig::for_species("UNOWN_Z").expect("floating glyph"),
        ] {
            let mut frame = frame();
            let motion = Motion::new(Vec2::ZERO, Vec2::X);
            let mut attention = Attention::new(rig);
            let mut idle = vec![Transform::IDENTITY; rig.joints.len()];
            let mut pose = idle.clone();
            for tick in 0..180 {
                if tick == 10 || tick == 140 {
                    frame.actors[0].facing = Some(Vec2::X);
                } else if tick == 20 || tick == 150 {
                    frame.actors[0].facing = Some(Vec2::NEG_X);
                }
                // Scrolling alongside the response must not cancel the nod.
                frame.center.y += 1.;
                frame.actors[0].center.y += 1.;
                rig.sample_locomotion(tick as f32 / 60., 0., 0., &mut idle);
                pose.copy_from_slice(&idle);
                attention.animate(Some(&frame), &motion, 1. / 60., false, &mut pose);
                if tick == 42 || tick == 172 {
                    match &attention.gesture {
                        Gesture::Regional => {
                            assert_ne!(pose[regional_species::HEAD], idle[regional_species::HEAD]);
                            assert_ne!(
                                pose[regional_species::CREST],
                                idle[regional_species::CREST]
                            );
                            assert_eq!(
                                pose[regional_species::LEFT_FOOT],
                                idle[regional_species::LEFT_FOOT]
                            );
                        }
                        Gesture::Heads(heads) => {
                            for &index in heads {
                                assert!(
                                    pose[index].rotation.angle_between(idle[index].rotation) > 0.1
                                );
                            }
                            assert_eq!(pose[0], idle[0]);
                        }
                        Gesture::WholeBody { height, .. } => {
                            assert!(pose[0].translation.y > idle[0].translation.y + height * 0.05);
                        }
                    }
                } else if tick < 20 || (90..150).contains(&tick) {
                    assert_eq!(pose, idle, "spawn or repeated reply at tick {tick}");
                }
            }
        }
    }

    #[test]
    fn pokemon_follow_ignores_moving_turns_teleports_and_reduced_motion() {
        let rig = species_rig::for_species("PIKACHU").expect("headed rig");
        let motion = Motion::new(Vec2::ZERO, Vec2::X);
        let mut attention = Attention::new(rig);
        let mut frame = frame();
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for offset in [1., 320.] {
            frame.actors[0].facing = Some(Vec2::X);
            attention.animate(Some(&frame), &motion, 0.1, false, &mut pose);
            frame.actors[0].facing = Some(Vec2::NEG_X);
            frame.actors[0].center.x += offset;
            attention.animate(Some(&frame), &motion, 0.1, false, &mut pose);
            assert!(attention.elapsed.is_none());
        }
        frame.actors[0].facing = Some(Vec2::X);
        attention.animate(Some(&frame), &motion, 0.1, false, &mut pose);
        frame.actors[0].facing = Some(Vec2::NEG_X);
        attention.animate(Some(&frame), &motion, 0.1, false, &mut pose);
        assert!(attention.elapsed.is_some());
        attention.animate(None, &motion, 0.1, false, &mut pose);
        attention.animate(Some(&frame), &motion, 0.1, false, &mut pose);
        assert!(attention.elapsed.is_none());
        assert!(pose.iter().all(|p| *p == Transform::IDENTITY));
    }
}
