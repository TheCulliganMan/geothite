//! A live character over the scripted welcome. The window and palette
//! registers still control exactly how much of the portrait is exposed.

use bevy::prelude::{Assets, Color, Commands, Image, Rect, Sprite, Transform, Vec2};
use crystal_assets::AssetRoot;
use crystal_voxel_view::{PortraitStudio, TrainerPortrait};

use crate::RuntimeTrainerSnapshot;
use crate::bevy_shell::{
    PLAYER_GENDER_FEMALE, PLAYFIELD_LEFT, PLAYFIELD_TOP, PRESENTED_FULLSCREEN_BASE_Z,
    PokemonSpriteSide, RenderedTilesetArt, SOURCE_TILE_SIZE, SpriteFrame, TILE_SIZE,
    TitleScreenMarker, VisibleOakIntroSequence, menu_pokemon, northstar_cast, player_field,
    pokemon_frame_for_art, prepare_regional_species,
};

pub(in crate::bevy_shell) enum Subject {
    Trainer(TrainerPortrait),
    Partner(SpriteFrame),
}

impl Subject {
    pub(in crate::bevy_shell) fn resolve(
        art: &mut RenderedTilesetArt,
        root: &AssetRoot,
        intro: &VisibleOakIntroSequence,
        trainer: &RuntimeTrainerSnapshot,
        images: &mut Assets<Image>,
    ) -> Option<Self> {
        if !art.portraits.enabled {
            return None;
        }
        match intro.current_sprite.as_deref()? {
            "PLAYER" => {
                let source = if trainer.player_gender == PLAYER_GENDER_FEMALE {
                    "mn_player_f"
                } else {
                    "mn_player_m"
                };
                let style = player_field::style(trainer.player_appearance?);
                TrainerPortrait::new(source, Some(style), false).map(Self::Trainer)
            }
            northstar_cast::TAMARACK => {
                let card = TrainerPortrait::new("mn_prof_tamarack", None, false)?;
                Some(Self::Trainer(card.dialogue(-0.16, 0.)))
            }
            id if prepare_regional_species(root, id) => {
                let front = pokemon_frame_for_art(art, root, id, PokemonSpriteSide::Front, false, images)?;
                Some(Self::Partner(front))
            }
            _ => None,
        }
    }

    pub(in crate::bevy_shell) fn spawn(self, commands: &mut Commands, intro: &VisibleOakIntroSequence) {
        let (edge, source_size) = match &self {
            Self::Trainer(_) => (86., Vec2::splat(PortraitStudio::SIDE as f32)),
            Self::Partner(frame) => (67., frame.size),
        };
        let left = 80. - edge * 0.5;
        let top = 92. - edge;
        let cut = if intro.wipe_active {
            (f32::from(intro.wipe_window_x.saturating_sub(7)) - left).max(0.)
        } else {
            0.
        };
        if cut >= edge {
            return;
        }
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        let mut sprite = Sprite {
            custom_size: Some(Vec2::new(edge - cut, edge) * scale),
            color: Color::srgba(1., 1., 1., 1. - f32::from(intro.fade_alpha) / 255.),
            rect: (cut > 0.).then(|| {
                Rect::from_corners(Vec2::new(source_size.x * (cut / edge), 0.), source_size)
            }),
            ..Sprite::default()
        };
        let pose = Transform::from_xyz(
            PLAYFIELD_LEFT + (80. + cut * 0.5) * scale,
            PLAYFIELD_TOP - (top + edge * 0.5) * scale,
            PRESENTED_FULLSCREEN_BASE_Z + 0.01,
        );
        match self {
            Self::Trainer(card) => {
                commands.spawn((sprite, pose, TitleScreenMarker, card));
            }
            Self::Partner(frame) => {
                sprite.image = frame.handle;
                commands.spawn((sprite, pose, TitleScreenMarker, menu_pokemon::Portrait));
            }
        }
    }
}
