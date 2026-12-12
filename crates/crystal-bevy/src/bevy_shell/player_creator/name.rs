//! The name page shares the editor's preview, including the field sprites.
use anyhow::{Result, ensure};
use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use crystal_core::player_appearance::PlayerAppearance;

use super::screen;
use crate::bevy_shell::boot_font::BootFont;
use crate::bevy_shell::northstar_lcd::{CINNAMON, CREAM, GOLD, LAKE};
use crate::bevy_shell::northstar_name::{self, Layout};
use crate::bevy_shell::{self, PendingNameInput, SpriteFrame};

/// Draws the live name and selectable keys with the pack's mixed-case font.
pub(in crate::bevy_shell) fn name_screen(
    root: &AssetRoot,
    input: &PendingNameInput,
    appearance: PlayerAppearance,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let count = input.value.chars().count();
    ensure!(
        count <= input.max_length && input.max_length <= bevy_shell::VISIBLE_NAME_ENTRY_MAX_LENGTH,
        "trainer name exceeds the editor's character limit"
    );
    let font = BootFont::load(root)?;
    let action = bevy_shell::visible_name_input_action(input);
    let mut lcd = screen::paper("CREATE PLAYER", "NAME")?;
    screen::preview(&mut lcd, appearance, 0);
    if count == 0 && action == Some(3) {
        lcd.rect(63, 18, 94, 15, CINNAMON);
        lcd.text(71, 22, "NAME REQUIRED", CREAM)?;
    } else {
        lcd.rect(63, 18, 94, 15, LAKE);
        lcd.text(67, 22, "YOUR NAME", CREAM)?;
        lcd.text(135, 22, &format!("{count}/{}", input.max_length), GOLD)?;
    }
    lcd.rect(63, 33, 94, 19, [255; 3]);
    northstar_name::slots(&mut lcd, &font, input, 110, 36)?;
    northstar_name::keyboard(&mut lcd, &font, input, Layout::Creator)?;
    Ok(bevy_shell::trainer_card_sprite_frame(lcd.pixels(), images))
}
