//! Ink, index marks and lakeshore illustrations for the Minnesota field guide.
use anyhow::{Result, ensure};
use crystal_core::world::encounters::TimeOfDay;

use super::keepsakes_tactics;
use super::northstar_lcd::{self, CREAM, GOLD, Ink, LAKE, MINT, NIGHT, Screen};

pub(super) const PAPER: Ink = [255, 248, 225];

pub(super) fn icon(lcd: &mut Screen, x: usize, y: usize, rows: [u8; 7], ink: Ink) {
    for (dy, bits) in rows.into_iter().enumerate() {
        for dx in 0..7 {
            if bits & (64 >> dx) != 0 {
                lcd.rect(x + dx, y + dy, 1, 1, ink);
            }
        }
    }
}

pub(super) fn masthead(lcd: &mut Screen, title: &str, right: &str) -> Result<()> {
    lcd.rect(0, 0, 160, 14, NIGHT);
    lcd.rect(0, 14, 160, 1, GOLD);
    icon(lcd, 6, 4, [8, 42, 28, 127, 28, 42, 8], GOLD);
    lcd.rect(9, 3, 1, 9, GOLD);
    lcd.rect(9, 7, 1, 1, CREAM);
    lcd.text(18, 4, title, CREAM)?;
    lcd.text(155 - right.len() * 6, 4, right, MINT)
}

pub(super) fn ball(lcd: &mut Screen, x: usize, y: usize) {
    icon(lcd, x, y, [28, 62, 127, 127, 127, 62, 28], NIGHT);
    icon(lcd, x, y, [0, 28, 54, 0, 0, 0, 0], [255, 97, 66]);
    icon(lcd, x, y, [0, 8, 0, 8, 54, 28, 0], PAPER);
}

/// Keep full-height caps, a dark keyline against the daylight sky, and two
/// pixels of tracking even on ten-letter names.
pub(super) fn name(lcd: &mut Screen, name: &str) -> Result<()> {
    let length = name.chars().count();
    ensure!((1..=10).contains(&length), "invalid regional name: {name}");
    // Omit duplicate interior columns first so the outer stems stay bold.
    let columns: &[u8] = match length {
        10 => &[0, 0, 1, 2, 3, 4, 4],
        9 => &[0, 0, 1, 2, 2, 3, 4, 4],
        8 => &[0, 0, 1, 1, 2, 3, 3, 4, 4],
        _ => &[0, 0, 1, 1, 2, 2, 3, 3, 4, 4],
    };
    let pitch = columns.len() + 2;
    for (pad, ink) in [(1, NIGHT), (0, CREAM)] {
        for (i, c) in name.chars().enumerate() {
            for (y, bits) in northstar_lcd::letter(c).into_iter().enumerate() {
                for (col, &source) in columns.iter().enumerate() {
                    if bits & (16 >> source) != 0 {
                        lcd.rect(
                            6 + i * pitch + col - pad,
                            31 + 2 * y - pad,
                            1 + 2 * pad,
                            2 + 2 * pad,
                            ink,
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

pub(super) fn kind(lcd: &mut Screen, x: usize, y: usize, name: &str) -> Result<()> {
    let (ink, rows) = keepsakes_tactics::type_icon(name);
    icon(lcd, x, y, rows, ink);
    lcd.text(x + 10, y, name, ink)
}

pub(super) fn focus(lcd: &mut Screen, y: usize, h: usize) {
    lcd.rect(0, y, 160, h, LAKE);
    lcd.rect(0, y, 3, h, GOLD);
}

/// HP, attack, defense, special attack, special defense, speed in guide order.
pub(super) fn stat_color(index: usize) -> Ink {
    match index {
        0 => MINT,
        1 | 3 => [255, 143, 102],
        2 | 4 => [117, 201, 254],
        _ => GOLD,
    }
}

pub(super) fn meter(lcd: &mut Screen, y: usize, value: usize, capacity: usize, ink: Ink) {
    let width = (value * 76).div_ceil(capacity.max(1)).min(76);
    lcd.rect(76, y, 78, 7, NIGHT);
    lcd.rect(77, y + 1, width, 5, ink);
    for tick in [19, 38, 57] {
        lcd.rect(77 + tick, y, 1, 7, NIGHT);
    }
}

/// The Pokégear clock and field guide share the same water, sky and sun.
pub(super) fn shore(lcd: &mut Screen, time: TimeOfDay, portrait: bool) {
    if lcd.pixels.is_empty() {
        return;
    }
    super::northstar_gear::shore(lcd, time, false);
    // Extend the water to the near bank below the portrait.
    lcd.pixels.copy_within(62 * 640..68 * 640, 68 * 640);
    if !portrait {
        return;
    }
    bank(lcd);
}

pub(super) fn bank(lcd: &mut Screen) {
    for (y, half, color) in [
        (68, 19, LAKE),
        (69, 25, MINT),
        (70, 28, LAKE),
        (71, 31, LAKE),
        (72, 33, NIGHT),
    ] {
        lcd.rect(126 - half, y, 2 * half, 1, color);
    }
    lcd.rect(0, 73, 160, 1, NIGHT);
    lcd.rect(110, 69, 32, 2, NIGHT);
}

pub(super) fn emblem(lcd: &mut Screen, x: usize, y: usize, name: &str) {
    let (ink, rows) = keepsakes_tactics::type_icon(name);
    lcd.rect(x - 1, y - 1, 9, 9, NIGHT);
    icon(lcd, x, y, rows, ink);
}

fn pine(lcd: &mut Screen, x: usize, y: usize, height: usize, ink: Ink) {
    lcd.rect(x, y - height, 1, height, ink);
    for tier in 1..=3 {
        let base = y - height + (height - 1) * tier / 3;
        for w in 1..=tier * height / 12 {
            lcd.rect(
                x - w,
                base - (tier * height / 12 - w) * 2,
                2 * w + 1,
                2,
                ink,
            );
        }
    }
}

// A small woodcut fills the unused paper below a short list.
pub(super) fn inlet(lcd: &mut Screen, top: usize) {
    let water = [187, 212, 187];
    let spruce = [118, 164, 151];
    lcd.rect(0, 124, 160, 5, water);
    for (x, h) in [
        (4, 14),
        (10, 9),
        (16, 12),
        (20, 7),
        (25, 6),
        (135, 7),
        (141, 10),
        (147, 14),
        (153, 9),
        (156, 13),
    ] {
        pine(lcd, x, 124, h.min(124 - top), spruce);
    }
    for (x, y, w) in [
        (22, 126, 19),
        (65, 127, 9),
        (83, 125, 13),
        (129, 127, 8),
        (103, 126, 20),
    ] {
        lcd.rect(x, y, w, 1, PAPER);
    }
    if top <= 107 {
        for (row, w) in [3, 5, 6, 7, 7, 8, 8, 8].into_iter().enumerate() {
            lcd.rect(105 - w, 116 + row, 2 * w, 1, [248, 194, 117]);
        }
        lcd.rect(101, 125, 9, 1, CREAM);
        lcd.rect(103, 127, 6, 1, CREAM);
        for (x, y) in [(40, 116), (54, 111), (66, 118)] {
            lcd.rect(x, y, 3, 1, spruce);
            lcd.rect(x + 3, y + 1, 2, 1, spruce);
            lcd.rect(x + 5, y, 3, 1, spruce);
        }
    }
}
