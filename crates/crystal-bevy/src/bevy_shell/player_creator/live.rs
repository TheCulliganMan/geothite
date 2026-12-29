//! Layer the actual dressed player over the dock. The LCD underneath retains
//! the classic art for F3 and the small field, canoe, bike and throw previews.

use bevy::prelude::{Assets, Color, Commands, Image, Sprite, Transform, Vec2};
use crystal_core::player_appearance::PlayerAppearance;
use crystal_runtime::RuntimeShellSnapshot;
use crystal_voxel_view::TrainerPortrait;

use super::{Designer, screen, studio};
use crate::bevy_shell::battle_panel::Panel;
use crate::bevy_shell::{
    BevyRuntimeShell, FieldCommandMarker, PLAYER_GENDER_FEMALE, PLAYFIELD_LEFT, PLAYFIELD_TOP,
    PRESENTED_FULLSCREEN_BASE_Z, RenderedTilesetArt, SOURCE_TILE_SIZE, TILE_SIZE,
    TitleScreenMarker, VISIBLE_GENDER_FADE_IN_FRAMES, VisibleGenderSelection, VisiblePlayerGender,
    VisibleTrainerCardPage, northstar_field, player_field, visible_gender_label,
    visible_gender_selected_gender,
};

struct Preview {
    look: PlayerAppearance,
    face: bool,
}

impl Preview {
    fn draft(designer: Designer, base: Option<&str>) -> Option<Self> {
        if designer.panel == studio::Panel::Code {
            return None;
        }
        Some(Self {
            look: designer.preview(),
            face: designer.panel == studio::Panel::Look && designer.page(base).0 == 1,
        })
    }

    fn present(
        self,
        commands: &mut Commands,
        art: &mut RenderedTilesetArt,
        images: &mut Assets<Image>,
        female: bool,
        fade: Option<u8>,
    ) {
        let source = if female { "mn_player_f" } else { "mn_player_m" };
        let style = player_field::style(self.look);
        let Some(model) = TrainerPortrait::new(source, Some(style), self.face) else { return };
        let background = art.portraits.dock.get_or_insert_with(|| {
            let mut dock = Panel::new(55, 56);
            screen::dock_backdrop(|x, y, ink| dock.rect(x, y, 1, 1, ink));
            dock.texture(images, &mut None)
        });
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        let z = if fade.is_some() { PRESENTED_FULLSCREEN_BASE_Z } else { 4.2 };
        let size = Vec2::new(55., 56.) * scale;
        let mut panel = commands.spawn((
            Sprite { image: background.clone(), custom_size: Some(size), ..Sprite::default() },
            Transform::from_xyz(PLAYFIELD_LEFT + 31.5 * scale, PLAYFIELD_TOP - 47. * scale, z + 0.01),
        ));
        if fade.is_some() {
            panel.insert(TitleScreenMarker);
        } else {
            panel.insert(FieldCommandMarker);
        }
        panel.with_children(|parent| {
            parent.spawn((
                model,
                Sprite { custom_size: Some(Vec2::splat(size.x)), ..Sprite::default() },
                Transform::from_xyz(0., 0., 0.01),
            ));
            if let Some(frame) = fade.filter(|&n| n < VISIBLE_GENDER_FADE_IN_FRAMES) {
                let alpha = 1. - f32::from(frame) / f32::from(VISIBLE_GENDER_FADE_IN_FRAMES);
                parent.spawn((
                    Sprite::from_color(Color::srgba(1., 1., 1., alpha), size),
                    Transform::from_xyz(0., 0., 0.02),
                ));
            }
        });
    }
}

pub(in crate::bevy_shell) fn new_game(
    commands: &mut Commands,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    gender: &VisibleGenderSelection,
    naming: bool,
) {
    let Some(draft) = gender.designer.filter(|_| art.portraits.enabled) else { return };
    let selected = visible_gender_selected_gender(gender);
    let (preview, fade) = if naming {
        (Preview { look: draft.appearance, face: false }, VISIBLE_GENDER_FADE_IN_FRAMES)
    } else {
        let Some(preview) = Preview::draft(draft, Some(visible_gender_label(selected))) else {
            return;
        };
        (preview, gender.fade_counter)
    };
    preview.present(commands, art, images, selected == VisiblePlayerGender::Girl, Some(fade));
}

pub(in crate::bevy_shell) fn trainer_card(
    commands: &mut Commands,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
) {
    if !art.portraits.enabled {
        return;
    }
    let preview = match shell.trainer_card_page {
        VisibleTrainerCardPage::Designer(draft) => Preview::draft(draft, None),
        VisibleTrainerCardPage::Info => art.northstar_field.snapshot_portrait(
            &shell.asset_root, snapshot, northstar_field::Portrait::Card,
        ).map(|look| Preview { look, face: false }),
        _ => None,
    };
    if let Some(preview) = preview {
        let female = snapshot.trainer.player_gender == PLAYER_GENDER_FEMALE;
        preview.present(commands, art, images, female, None);
    }
}
