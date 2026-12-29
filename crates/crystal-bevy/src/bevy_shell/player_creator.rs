//! A draft belongs to the new-game prompt or the open trainer card. Only
//! confirmation changes the trainer. Cycling and shuffle never consume game RNG.

mod code;
#[cfg(feature = "voxel-view")]
pub(super) mod live;
mod name;
mod screen;
mod studio;
#[cfg(test)]
mod tests;

use anyhow::Result;
use bevy::prelude::{ButtonInput, KeyCode};
use crystal_core::player_appearance::PlayerAppearance;

use super::{
    BevyRuntimeShell, GameButton, VisibleTrainerCardPage, northstar_field, startup_policy,
};
use super::{
    confirm_visible_gender_selection, mark_runtime_presentation_dirty, mark_runtime_snapshot_dirty,
    move_visible_gender_selection, record_visible_runtime_action, run_bevy_nonadvancing_action,
};

pub(super) use name::name_screen;
pub(super) use screen::card;

pub(super) const BACK: &str = "battle-player:designed";
const FRONT: &str = "player:designed";

/// Retain only the current pair. Animated reveals and battle pans reuse the
/// same handles, but must drop the old silhouette after a change of outfit.
pub(super) fn portrait_id(
    art: &mut super::RenderedTilesetArt,
    images: &mut super::Assets<super::Image>,
    design: Option<PlayerAppearance>,
    female: bool,
    back: bool,
) -> &'static str {
    let Some(appearance) = design else {
        return match (female, back) {
            (true, true) => "battle-player:kris_back",
            (false, true) => "battle-player:chris_back",
            (true, false) => "player:kris",
            (false, false) => "player:chris",
        };
    };
    if art.player_portrait_design != Some(appearance) {
        art.intro_cache.remove(&super::IntroArtKey {
            asset_id: format!("battle-sliding:{BACK}"),
        });
        for (asset_id, rear) in [(FRONT, false), (BACK, true)] {
            let frame = screen::portrait_frame(appearance, rear, images);
            art.intro_cache.insert(
                super::IntroArtKey {
                    asset_id: asset_id.into(),
                },
                frame,
            );
        }
        art.player_portrait_design = Some(appearance);
    }
    if back { BACK } else { FRONT }
}

pub(super) fn battle_id(
    art: &mut super::RenderedTilesetArt,
    root: &crystal_assets::AssetRoot,
    images: &mut super::Assets<super::Image>,
    snapshot: &super::RuntimeShellSnapshot,
) -> &'static str {
    let female = snapshot.trainer.player_gender == super::PLAYER_GENDER_FEMALE;
    let design =
        art.northstar_field
            .snapshot_portrait(root, snapshot, northstar_field::Portrait::Back);
    portrait_id(art, images, design, female, true)
}

pub(super) use studio::Designer;
use studio::Edit;

pub(super) fn can_open(shell: &BevyRuntimeShell) -> bool {
    shell.trainer_card_open
        && shell.trainer_card_page == VisibleTrainerCardPage::Info
        && startup_policy::is_minnesota(&shell.runtime)
}

pub(super) fn open(shell: &mut BevyRuntimeShell) -> Result<()> {
    let trainer = shell.shell.session().state();
    let mut draft = Designer::for_base(trainer.player_gender == super::PLAYER_GENDER_FEMALE);
    if let Some(appearance) = trainer.player_appearance {
        draft.appearance = appearance;
        draft.original = appearance;
    }
    shell.trainer_card_page = VisibleTrainerCardPage::Designer(draft);
    mark_runtime_presentation_dirty(shell);
    record_visible_runtime_action(shell, "player:edit")
}

pub(super) fn active(shell: &BevyRuntimeShell) -> bool {
    shell
        .pending_gender_selection
        .as_ref()
        .is_some_and(|prompt| prompt.designer.is_some())
        || (shell.trainer_card_open
            && matches!(shell.trainer_card_page, VisibleTrainerCardPage::Designer(_)))
}

pub(super) fn apply_keys(keys: &ButtonInput<KeyCode>, shell: &mut BevyRuntimeShell) {
    for (key, button) in [
        (KeyCode::KeyX, GameButton::B),
        (KeyCode::KeyZ, GameButton::A),
        (KeyCode::Enter, GameButton::Start),
        (KeyCode::ShiftRight, GameButton::Select),
        (KeyCode::ArrowUp, GameButton::Up),
        (KeyCode::ArrowDown, GameButton::Down),
        (KeyCode::ArrowLeft, GameButton::Left),
        (KeyCode::ArrowRight, GameButton::Right),
    ] {
        if keys.just_pressed(key) {
            run_bevy_nonadvancing_action(shell, |shell| press(shell, button));
            break;
        }
    }
}

pub(super) fn press(shell: &mut BevyRuntimeShell, button: GameButton) -> Result<()> {
    let (mut draft, creating) = if let Some(prompt) = &shell.pending_gender_selection {
        if prompt.confirmed {
            return Ok(());
        }
        let Some(draft) = prompt.designer else {
            return Ok(());
        };
        (draft, true)
    } else if let VisibleTrainerCardPage::Designer(draft) = shell.trainer_card_page {
        (draft, false)
    } else {
        return Ok(());
    };
    match draft.input(button, creating) {
        Edit::ChangeBase(delta) => {
            move_visible_gender_selection(shell, delta)?;
            if let Some(prompt) = &mut shell.pending_gender_selection {
                draft.rebase(
                    prompt.definition.values[prompt.selected_index] == super::PLAYER_GENDER_FEMALE,
                );
                prompt.designer = Some(draft);
            }
            mark_runtime_presentation_dirty(shell);
            return Ok(());
        }
        Edit::Apply if creating => return confirm_visible_gender_selection(shell),
        Edit::Reset => {
            if let Some(prompt) = &mut shell.pending_gender_selection {
                prompt.selected_index = prompt.definition.default_option - 1;
                draft = Designer::for_base(
                    prompt.definition.values[prompt.selected_index] == super::PLAYER_GENDER_FEMALE,
                );
            }
        }
        Edit::Cancel | Edit::Apply => {
            let action = if button == GameButton::B {
                "player:cancel"
            } else {
                shell.shell.set_player_appearance(Some(draft.appearance))?;
                mark_runtime_snapshot_dirty(shell);
                "player:apply"
            };
            shell.trainer_card_page = VisibleTrainerCardPage::Info;
            mark_runtime_presentation_dirty(shell);
            return record_visible_runtime_action(shell, action);
        }
        Edit::Preview => (),
    }
    if let Some(prompt) = &mut shell.pending_gender_selection {
        prompt.designer = Some(draft);
    } else {
        shell.trainer_card_page = VisibleTrainerCardPage::Designer(draft);
    }
    mark_runtime_presentation_dirty(shell);
    record_visible_runtime_action(shell, format!("player:design:{button:?}"))
}
