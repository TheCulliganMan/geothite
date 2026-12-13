//! The creator and field share one keyboard. Only the creator reserves a
//! column for the trainer preview. All coordinates are native LCD pixels.

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use crystal_core::models::{CaptureStorageLocation, Pokemon};

use super::boot_font::BootFont;
use super::northstar_lcd::{CREAM, GOLD, Ink, LAKE, MINT, NIGHT, Screen};
use super::{
    BevyRuntimeShell, NameEntryPokemonArt, PendingNameInput, RuntimeShellSnapshot, SpriteFrame,
};

const PAPER: Ink = [255, 248, 225];
const SHADOW: Ink = [180, 185, 173];
const LINE: Ink = [216, 218, 198];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Creator,
    Field,
}

/// A catch is still in battle until confirmation. Gifts and hatchlings
/// already occupy storage, which need not be the party cursor's slot.
pub(super) fn subject<'a>(
    shell: &BevyRuntimeShell,
    snapshot: &'a RuntimeShellSnapshot,
) -> Option<&'a Pokemon> {
    if shell.pending_standard_capture.is_some() {
        return Some(&snapshot.battle.as_ref()?.enemy_pokemon);
    }
    let index = if let Some(gift) = &shell.pending_gift_pokemon_nickname {
        match gift.location {
            CaptureStorageLocation::Party { slot } => slot,
            CaptureStorageLocation::Pc { box_index, slot } => {
                let pc = snapshot
                    .storage
                    .boxes
                    .iter()
                    .find(|pc| pc.index == box_index)?;
                return Some(&pc.slots.iter().find(|s| s.index == slot)?.pokemon);
            }
        }
    } else if let Some(egg) = &shell.pending_egg_hatch_nickname {
        egg.party_index
    } else {
        return None;
    };
    Some(
        &snapshot
            .party
            .slots
            .iter()
            .find(|s| s.index == index)?
            .pokemon,
    )
}

/// Display the actual name slots, including the insertion point at length zero.
pub(super) fn slots(
    lcd: &mut Screen,
    font: &BootFont,
    input: &PendingNameInput,
    center: usize,
    top: usize,
) -> Result<()> {
    let count = input.value.chars().count();
    ensure!(
        count <= input.max_length && (1..=10).contains(&input.max_length),
        "invalid name length"
    );
    let left = center - input.max_length * 6;
    let mut letters = input.value.chars();
    for index in 0..input.max_length {
        let x = left + 12 * index;
        if let Some(ch) = letters.next() {
            letter(lcd, font, ch, x + 2, top + 2)?;
            lcd.rect(x + 2, top + 12, 8, 1, LAKE);
        } else if index == count {
            lcd.rect(x + 1, top, 10, 12, GOLD);
            lcd.rect(x + 1, top + 11, 10, 2, NIGHT);
        } else {
            lcd.rect(x + 2, top + 11, 8, 2, SHADOW);
        }
    }
    Ok(())
}

fn letter(lcd: &mut Screen, font: &BootFont, ch: char, x: usize, y: usize) -> Result<()> {
    let tile = super::name_entry_char_tile(ch).context("unsupported name glyph")?;
    super::draw_time_set_font_tile_clipped(font, tile, x, y, None, &mut lcd.pixels)
}

fn keycap(lcd: &mut Screen, x: usize, y: usize, w: usize, h: usize, face: Ink, selected: bool) {
    let edge = if selected { NIGHT } else { SHADOW };
    lcd.rect(x + 1, y, w - 2, h, edge);
    lcd.rect(x, y + 1, w, h - 2, edge);
    let inset = usize::from(selected);
    let fill = if selected { GOLD } else { face };
    lcd.rect(x + 1, y + inset, w - 2, h - 2 - inset, fill);
    lcd.rect(x + inset, y + 1, w - 2 * inset, h - 3, fill);
}

pub(super) fn keyboard(
    lcd: &mut Screen,
    font: &BootFont,
    input: &PendingNameInput,
    layout: Layout,
) -> Result<()> {
    let (left, top, pitch, step) = match layout {
        Layout::Creator => (65, 55, 10, 14),
        Layout::Field => (8, 46, 16, 16),
    };
    let bottom = super::visible_name_input_bottom_row_index();
    let action = super::visible_name_input_action(input);
    for row in 0..bottom {
        let y = top + row * step;
        let keys = super::visible_name_input_row_chars(input.case, row);
        for (column, key) in keys.into_iter().enumerate() {
            let x = left + pitch * column;
            let selected = (input.cursor_row, input.cursor_column) == (row, column);
            if key.is_some() || selected {
                // Expand into the gutters so the focus border never touches
                // either stem of a seven-pixel capital in the compact grid.
                let pad = usize::from(selected);
                keycap(
                    lcd,
                    x - pad,
                    y,
                    pitch - 1 + 2 * pad,
                    step - 1,
                    [255; 3],
                    selected,
                );
            }
            if let Some(ch) = key {
                letter(lcd, font, ch, x + (pitch - 8) / 2, y + (step - 10) / 2)?;
            } else {
                // Blank cells are still reachable from a restored draft.
                lcd.rect(
                    x + pitch / 2 - 1,
                    y + step / 2 - 2,
                    2,
                    2,
                    if selected { NIGHT } else { LINE },
                );
            }
        }
    }

    let actions = super::visible_name_input_actions(input.case);
    for (index, label) in actions.into_iter().enumerate() {
        let width = 3 * pitch - 2;
        let x = left + index * 3 * pitch;
        let selected = action == Some(index + 1);
        let color = if index == 2 { MINT } else { LINE };
        keycap(lcd, x, 111, width, 16, color, selected);
        super::draw_time_set_text(font, label, x + (width - 24) / 2, 115, &mut lcd.pixels)?;
    }
    let blank = input.value.is_empty();
    let back = blank && layout == Layout::Creator;
    lcd.rect(0, 129, 160, 15, NIGHT);
    match action {
        Some(1) => shortcut(lcd, 5, "A", "CASE", MINT)?,
        Some(2) if blank => lcd.text(5, 133, "EMPTY", CREAM)?,
        Some(2) => shortcut(lcd, 5, "A/B", "DELETE", MINT)?,
        Some(3) if back => lcd.text(5, 133, "TYPE A NAME", CREAM)?,
        Some(3) => shortcut(lcd, 5, "A/START", "CONFIRM", MINT)?,
        _ if input.value.chars().count() == input.max_length => lcd.text(5, 133, "FULL", GOLD)?,
        _ => shortcut(lcd, 5, "A", "TYPE", MINT)?,
    }
    if back || (!blank && action != Some(2)) {
        let x = if action == Some(3) { 109 } else { 53 };
        shortcut(lcd, x, "B", if back { "BACK" } else { "DEL" }, GOLD)?;
    }
    if action != Some(3) {
        shortcut(lcd, 97, "START", "END", CREAM)?;
    }
    Ok(())
}

pub(super) fn shortcut(
    lcd: &mut Screen,
    x: usize,
    button: &str,
    label: &str,
    ink: Ink,
) -> Result<()> {
    let button = if cfg!(feature = "standalone") {
        match button {
            "A" => "X",
            "B" => "Z",
            "START" => "ENTER",
            "A/B" => "X/Z",
            "A/START" => "X/ENTER",
            _ => button,
        }
    } else {
        button
    };
    let width = button.len() * 6 + 4;
    lcd.rect(x + 1, 131, width - 2, 11, ink);
    lcd.rect(x, 132, width, 9, ink);
    lcd.text(x + 2, 133, button, NIGHT)?;
    lcd.text(x + width + 4, 133, label, ink)
}

/// Draw a rival, storage box or nickname without borrowing the trainer preview.
pub(super) fn field_screen(
    root: &AssetRoot,
    input: &PendingNameInput,
    pokemon: Option<&NameEntryPokemonArt>,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let font = BootFont::load(root)?;
    let mut lcd = Screen::new(true);
    lcd.rect(0, 0, 160, 144, PAPER);
    lcd.rect(0, 0, 160, 24, NIGHT);
    lcd.rect(0, 24, 160, 1, GOLD);
    let left = if pokemon.is_some() { 30 } else { 8 };
    if let Some((subject, prompt)) = input.label.split_once('\n') {
        lcd.text(left, 3, &subject.to_ascii_uppercase(), MINT)?;
        lcd.text(left, 14, prompt, CREAM)?;
    } else {
        lcd.text(left, 8, &input.label, CREAM)?;
    }
    let count = format!("{}/{}", input.value.chars().count(), input.max_length);
    lcd.text(
        153 - 6 * count.len(),
        if input.label.contains('\n') { 14 } else { 8 },
        &count,
        GOLD,
    )?;
    if let Some(mon) = pokemon {
        lcd.rect(6, 2, 20, 20, MINT);
        lcd.rect(7, 3, 18, 18, PAPER);
        let frames = super::load_party_icon_frame(root, &mon.icon_id, images)?;
        let icon = images
            .get(&frames[mon.frame].handle)
            .context("nickname icon")?;
        super::blit_sprite_frame_image(icon, 8, 4, 160, 144, &mut lcd.pixels);
        for frame in frames {
            images.remove(&frame.handle);
        }
        if let Some(gender) = mon.gender {
            lcd.rect(143, 1, 11, 10, MINT);
            letter(&mut lcd, &font, gender, 145, 2)?;
        }
    }
    lcd.rect(8, 26, 143, 18, [255; 3]);
    slots(&mut lcd, &font, input, 80, 28)?;
    keyboard(&mut lcd, &font, input, Layout::Field)?;
    Ok(super::trainer_card_sprite_frame(lcd.pixels(), images))
}
