//! Backgrounds and navigation cues for the Northstar menus on the 160×144 LCD.
//! The existing renderers still supply the labels, icons and cursor positions.

use bevy::prelude::{Color, Sprite, Transform, Vec2};

use super::northstar_journal::glyph;
use super::{TILE_SIZE, field_window_center};

type Ink = [u8; 3];
const NIGHT: Ink = [23, 34, 59];
const MINT: Ink = [130, 231, 203];
const PAPER: Ink = [255, 248, 225];
const STRIPE: Ink = [238, 232, 209];
const GOLD: Ink = [255, 201, 100];

// Options and battle party menus use sprites instead of the field's LCD buffer.
// Both draw the highlight between their background and the live cursor glyphs.
pub(super) fn highlight(left: f32, top: f32, width: f32, height: f32) -> (Sprite, Transform) {
    let (x, y) = field_window_center(left, top, width, height);
    let [r, g, b] = GOLD;
    (
        Sprite::from_color(
            Color::srgb_u8(r, g, b),
            Vec2::new(width, height) * TILE_SIZE,
        ),
        Transform::from_xyz(x, y, 3.5),
    )
}

fn band(pixels: &mut [u8], left: usize, top: usize, width: usize, height: usize, ink: Ink) {
    let [red, green, blue] = ink;
    for row in pixels
        .as_chunks_mut::<640>()
        .0
        .iter_mut()
        .skip(top)
        .take(height)
    {
        row.as_chunks_mut::<4>().0[left..left + width].fill([red, green, blue, 255]);
    }
}

fn caption(pixels: &mut [u8], x: usize, y: usize, text: &str, color: Ink) {
    for (index, byte) in text.bytes().enumerate() {
        for (row, bits) in glyph(byte).into_iter().enumerate() {
            for col in 0..5 {
                if bits & (16 >> col) != 0 {
                    let offset = ((y + row) * 160 + x + index * 6 + col) * 4;
                    pixels[offset..offset + 3].copy_from_slice(&color);
                }
            }
        }
    }
}

fn paper(row: usize) -> Ink {
    if row.is_multiple_of(2) { PAPER } else { STRIPE }
}

fn party_row(row: usize, selected: usize, moving: Option<usize>) -> Ink {
    if selected == row {
        GOLD
    } else if moving == Some(row) {
        MINT
    } else {
        paper(row)
    }
}

pub(super) fn party(pixels: &mut [u8], slots: usize, selected: usize, moving: Option<usize>) {
    // The bobbing icons occupy columns 8–23 and start four pixels above each name.
    // Give them a continuous rail to avoid cutting a sprite across two highlights.
    band(pixels, 0, 0, 160, 8, NIGHT);
    caption(pixels, 28, 0, "PARTY", PAPER);
    for slot in 0..6 {
        let ink = if slot == selected && slot < slots {
            GOLD
        } else if slot < slots {
            MINT
        } else {
            [65, 86, 103]
        };
        band(pixels, 100 + slot * 10, 2, 7, 4, ink);
    }
    // CANCEL uses just one line even with a full party. Preserve the actual
    // HP colors, status symbols and opaque font ink already drawn on white.
    let rows = pixels.as_chunks_mut::<640>().0;
    for (line, pixels) in rows[8..112].iter_mut().enumerate() {
        let row = line / 16;
        let color = if line < slots * 16 + 8 {
            party_row(row, selected, moving)
        } else {
            PAPER
        };
        for (x, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            if pixel[..3] == [255; 3] {
                let rail = (8..24).contains(&x) && row < slots;
                pixel[..3].copy_from_slice(if rail { &STRIPE } else { &color });
            }
        }
    }
}

pub(super) fn pack_row(row: usize, selected: usize, count: usize) -> Ink {
    if row == selected {
        GOLD
    } else if row < count {
        paper(row)
    } else {
        PAPER
    }
}

pub(super) fn pack_header(pixels: &mut [u8], pocket: usize, first: usize, count: usize) {
    // The item list starts at y=16. Leave the actual backpack and its label intact.
    band(pixels, 40, 8, 120, 8, NIGHT);
    caption(pixels, 44, 8, &format!("< {}/4 >", pocket + 1), MINT);
    if first > 0 {
        caption(pixels, 96, 8, "^", GOLD);
    }
    let end = (first + 5).min(count);
    if count == 0 {
        caption(pixels, 108, 8, "EMPTY", PAPER);
    } else if first < end && end <= 999 {
        let range = format!("{}-{end}", first + 1);
        caption(pixels, 108, 8, &range, PAPER);
    }
    // CANCEL is selectable below the last item.
    if first + 5 <= count {
        caption(pixels, 151, 8, "v", GOLD);
    }
}

pub(super) fn action(pixels: &mut [u8], left: usize, row: usize, width: usize) {
    band(pixels, left * 8, row * 8, width * 8, 8, GOLD);
}

#[cfg(test)]
mod tests {
    use super::{GOLD, MINT, NIGHT, action, pack_header, pack_row, party};

    #[test]
    fn party_focus_distinguishes_switch_source_and_preserves_hp_ink_and_prompt() {
        let mut pixels = vec![255; 160 * 144 * 4];
        let hp = (16 * 160 + 104) * 4;
        pixels[hp..hp + 3].copy_from_slice(&[200, 80, 0]);
        party(&mut pixels, 6, 5, Some(0));
        assert_eq!(pixels[hp..hp + 3], [200, 80, 0]);
        assert_eq!(pixels[8 * 640..8 * 640 + 3], MINT);
        assert_eq!(pixels[88 * 640..88 * 640 + 3], GOLD);
        assert!(pixels[112 * 640..].iter().all(|byte| *byte == 255));
    }

    #[test]
    fn pack_selection_follows_the_scrolled_list_through_cancel() {
        let mut pixels = vec![255; 160 * 144 * 4];
        pack_header(&mut pixels, 3, 2, 6);
        assert_eq!(pixels[8 * 640 + 160..8 * 640 + 163], NIGHT);
        assert!(pixels[16 * 640..].iter().all(|byte| *byte == 255));
        assert_eq!(pack_row(6, 6, 6), GOLD);
        assert_ne!(pack_row(5, 6, 6), GOLD);
        action(&mut pixels, 14, 10, 5);
        let start = 80 * 640 + 112 * 4;
        assert_eq!(pixels[start..start + 3], GOLD);
        assert_eq!(pixels[start + 5 * 32], 255);
    }
}
