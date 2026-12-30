//! The same dressed, articulated person as the field or battle. Camera
//! framing lives on the presentation root so it cannot alter the world pose.

use bevy::prelude::{
    Component, DetectChangesMut, Entity, Handle, Image, Quat, Transform, Vec3, Visibility,
};
use crystal_render_api::PlayerStyle;

use super::{LAYER, PortraitStudio, Stage};
use crate::new_bark_actors::{ModeledActor, character_meshes::CharacterKind};
use crate::northstar_people::Model;
use crate::open_people;
use crate::open_people_skin::Person;

/// An authenticated regional cast identity and the composition of its panel.
#[derive(Component, Clone, Copy)]
pub struct TrainerPortrait {
    model: Model,
    style: Option<PlayerStyle>,
    close_up: bool,
    speaker: bool,
    turn: f32,
    lean: f32,
}

impl TrainerPortrait {
    /// Resolve a known source and its rig before omitting the packed portrait.
    /// Returns `None` if either is unavailable.
    pub fn new(source: &str, style: Option<PlayerStyle>, close_up: bool) -> Option<Self> {
        let model = Model::find(source)?;
        open_people::get(model.look().base)?;
        Some(Self {
            model,
            style,
            close_up,
            speaker: false,
            turn: if close_up { 0.11 } else { -0.32 },
            lean: 0.,
        })
    }

    /// Pose for the speaker's current page. Angles are radians toward the
    /// listener and about the camera axis respectively.
    pub fn dialogue(mut self, turn: f32, lean: f32) -> Self {
        self.speaker = true;
        self.turn = turn;
        self.lean = lean;
        self
    }

    fn framing(self, t: f32) -> Transform {
        // The wardrobe is authored in a shared bind space. Keep boots visible
        // in long shots and use the eye line as the pivot in talking shots.
        let (focus, scale, pitch) = if self.close_up {
            (Vec3::new(0., 2.92, 0.12), 1.01, 0.044)
        } else {
            (Vec3::new(0., 1.94, 0.), 0.53, 0.071)
        };
        let scale = Vec3::new(self.model.look().width, 1., 1.) * scale;
        let turn = if self.speaker {
            self.turn
        } else {
            self.turn + (1.04 * t).sin() * if self.close_up { 0.14 } else { 0.39 }
        };
        let rotation = Quat::from_rotation_z(self.lean)
            * Quat::from_rotation_x(pitch)
            * Quat::from_rotation_y(turn);
        Transform { translation: -(rotation * (scale * focus)), rotation, scale }
    }
}

pub(super) struct Actor {
    pub(super) root: Entity,
    card: TrainerPortrait,
    person: Person,
    seconds: f32,
}

impl PortraitStudio<'_, '_> {
    /// Draw a dressed trainer, retaining the skin while a page turns or
    /// individual letters are revealed. No simulation clocks are advanced.
    pub fn show_trainer(&mut self, card: TrainerPortrait, printing: bool) -> Handle<Image> {
        let stage = self.state.stage.get_or_insert_with(|| {
            Stage::open(&mut self.commands, &mut self.images)
        });
        for old in [stage.subject.take(), stage.alternate.take()].into_iter().flatten() {
            self.commands.entity(old.root).despawn();
        }
        if stage.trainer.as_ref().is_some_and(|actor| {
            actor.card.model != card.model || actor.card.style != card.style
        }) && let Some(old) = stage.trainer.take()
        {
            self.commands.entity(old.root).despawn();
        }
        let still = self.reduced.as_deref().is_some_and(|motion| motion.0);
        if let Some(actor) = &mut stage.trainer {
            let dt = if still { 0. } else { self.time.delta_secs().min(0.1) };
            actor.seconds = if still { 0. } else { actor.seconds + dt };
            let follow = if still { 1. } else { 1. - (-dt * 10.).exp() };
            actor.card.turn += (card.turn - actor.card.turn) * follow;
            actor.card.lean += (card.lean - actor.card.lean) * follow;
            actor.card.close_up = card.close_up;
            actor.card.speaker = card.speaker;
            if let Ok(mut root) = self.transforms.get_mut(actor.root) {
                root.set_if_neq(actor.card.framing(actor.seconds));
            }
            let person = &mut actor.person;
            person.still_face = still;
            if card.speaker && !still {
                person.trainer_pose.get_or_insert_default().converse(printing, dt);
            } else {
                person.trainer_pose = None;
            }
            person.update(0., 0., actor.seconds, &mut self.transforms);
        } else {
            let base = card.model.look().base;
            let rig = open_people::get(base).expect("portrait validated its static rig");
            let root = self.commands.spawn((
                card.framing(0.), Visibility::Inherited, ModeledActor,
            )).id();
            self.commands.entity(stage.root).add_child(root);
            let person = self.people.people_gpu.spawn_on_layer(
                base, CharacterKind::Northstar(card.model), rig.clone(), root,
                false, false, None, card.style, LAYER, self.paint.presentation(), &mut self.commands,
                &mut self.meshes, &mut self.materials, &mut self.images, &mut self.binds,
            );
            stage.trainer = Some(Actor { root, card, person, seconds: 0. });
        }
        stage.target.clone()
    }
}
