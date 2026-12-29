//! Frame only the explicit speaker already selected by the dialogue owner.
//! A name mentioned in the text or a nearby actor cannot become the subject.

use bevy::prelude::{Assets, Commands, Image, Sprite, Transform, Vec2};
use crystal_render_api::northstar_cast::FAMILY_MOM_LOOKS;
use crystal_runtime::RuntimeShellSnapshot;
use crystal_voxel_view::TrainerPortrait;

use super::{Illustration, Reaction, portrait};
use crate::bevy_shell::northstar_window::Scene;
use crate::bevy_shell::{
    BevyRuntimeShell, PLAYFIELD_LEFT, PLAYFIELD_TOP, RenderedTilesetArt, SOURCE_TILE_SIZE,
    SceneDialogMarker, TILE_SIZE, northstar_models,
};

impl Illustration {
    pub(super) fn model(
        self,
        commands: &mut Commands,
        snapshot: &RuntimeShellSnapshot,
        shell: &BevyRuntimeShell,
        art: &mut RenderedTilesetArt,
        images: &mut Assets<Image>,
    ) -> bool {
        let asset;
        let (source, name, reaction, scene) = match self {
            Self::Tamarack => ("mn_prof_tamarack", "TAMARACK", Reaction::Warm, Some(Scene::Station)),
            Self::Mom(skin) => {
                let source = FAMILY_MOM_LOOKS.iter().find(|d| d.skin == skin[1])
                    .map_or("mn_resident_mom", |d| d.source);
                (source, "MOM", Reaction::Warm, Some(Scene::Kitchen))
            }
            Self::Visitor(name, id, reaction) => {
                let source = match name {
                    "IVY" => "mn_story_ivy",
                    "JO" => "mn_story_jo",
                    "ELLIS" => "mn_local_dispatcher",
                    _ => id.strip_prefix("battle-trainer:").unwrap_or(id),
                };
                (source, name, reaction, None)
            }
            Self::Trainer(index, reaction, _) => {
                let Some(trainer) = snapshot.trainers.get(index) else { return false };
                asset = shell.runtime.trainer_portrait(&trainer.trainer_id, &trainer.trainer_class);
                let source = northstar_models::opponent(&trainer.trainer_id, &asset);
                (source, trainer.name.as_str(), reaction, None)
            }
            Self::Memory(_) | Self::Partner(_) | Self::Speaker(_) => return false,
        };
        let Some(card) = TrainerPortrait::new(source, None, scene != Some(Scene::Station)) else {
            return false;
        };
        let windows = &mut art.northstar_windows;
        let (x, y, edge) = if let Some(scene) = scene {
            commands.spawn((windows.scene(scene, images), SceneDialogMarker));
            commands.spawn((windows.speaker(name, images), SceneDialogMarker));
            if scene == Scene::Station { (80., 42., 75.) } else { (76., 48., 96.) }
        } else {
            let map = &snapshot.overworld.map_name;
            // The outline and plate stay fixed while the lips move. Classic
            // open/closed-mouth plates stay in their own image slots.
            let key = match self {
                Self::Trainer(index, reaction, _) => Self::Trainer(index, reaction, false),
                _ => self,
            };
            let plate = &mut windows.portrait_plate;
            if let Some((place, actor, sprite, pose)) = plate
                && place == map && *actor == key && images.contains(&sprite.image)
            {
                commands.spawn((sprite.clone(), *pose, SceneDialogMarker));
            } else {
                let (sprite, pose) = portrait::backdrop(snapshot, name, reaction)
                    .sprite(images, &mut None, 4., 20., 3.9);
                *plate = Some((map.clone(), key, sprite.clone(), pose));
                commands.spawn((sprite, pose, SceneDialogMarker));
            }
            (35., 51., 56.)
        };
        let (turn, lean) = match reaction {
            Reaction::Listening => (0.18, 0.),
            Reaction::Question => (0.23, -0.066),
            Reaction::Emphasis => (0.055, 0.025),
            Reaction::Warm => (0.14, -0.036),
            Reaction::Concern => (0.27, 0.048),
            Reaction::Resolve => (0.08, 0.),
        };
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        commands.spawn((
            card.dialogue(turn, lean),
            Sprite { custom_size: Some(Vec2::splat(edge * scale)), ..Sprite::default() },
            Transform::from_xyz(PLAYFIELD_LEFT + x * scale, PLAYFIELD_TOP - y * scale, 3.91),
            self,
            SceneDialogMarker,
        ));
        true
    }
}
