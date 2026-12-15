//! Ivory faces with a narrow index, miniature courts and a woven star back.

use super::{CARD_TICKS, Card};
use crate::bevy_shell::casino::{cards, label};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};

pub(in crate::bevy_shell::casino) const WIDTH: usize = 25;
pub(in crate::bevy_shell::casino) const HEIGHT: usize = 33;
pub(in crate::bevy_shell::casino) const PINE: Ink = [9, 53, 59];
pub(in crate::bevy_shell::casino) const BRASS: Ink = [202, 126, 57];
const IVORY: Ink = [255, 252, 232];
const RED: Ink = [199, 34, 64];
const INDIGO: Ink = [44, 69, 124];

pub(in crate::bevy_shell::casino) fn sparkle(lcd: &mut Screen, x: usize, y: usize) {
    for (dy, width) in [0, 0, 1, 3, 1, 0, 0].into_iter().enumerate() {
        lcd.rect(x - width, y + dy - 3, width * 2 + 1, 1, GOLD);
    }
    lcd.rect(x, y - 1, 1, 3, CREAM);
}

pub(in crate::bevy_shell::casino) fn paint(
    lcd: &mut Screen,
    x: usize,
    y: usize,
    face: Option<Card>,
) {
    lcd.rect(x + 2, y + 2, WIDTH, HEIGHT, PINE);
    lcd.rect(x + 1, y, WIDTH - 2, HEIGHT, NIGHT);
    lcd.rect(x, y + 1, WIDTH, HEIGHT - 2, NIGHT);
    lcd.rect(x + 1, y + 1, WIDTH - 2, HEIGHT - 2, IVORY);
    lcd.rect(x + 1, y + HEIGHT - 2, WIDTH - 2, 1, [228, 190, 142]);
    let Some(card) = face else {
        for row in 2..HEIGHT - 2 {
            for col in 2..WIDTH - 2 {
                let radius = col.abs_diff(12) + row.abs_diff(16);
                let ink = match radius {
                    0..=6 => NIGHT,
                    7 => GOLD,
                    _ if (col + row).is_multiple_of(4) || col % 4 == row % 4 => [72, 126, 164],
                    _ => INDIGO,
                };
                lcd.rect(x + col, y + row, 1, 1, ink);
            }
        }
        sparkle(lcd, x + 12, y + 16);
        return;
    };
    let ink = if card.suit() < 2 { RED } else { NIGHT };
    if card.rank() == 10 {
        lcd.rect(x + 2, y + 4, 1, 7, ink);
        lcd.rect(x + 1, y + 5, 1, 1, ink);
        lcd.rect(x + 1, y + 10, 3, 1, ink);
        lcd.rect(x + 5, y + 4, 3, 7, ink);
        lcd.rect(x + 6, y + 5, 1, 5, IVORY);
    } else {
        label(lcd, x + 2, y + 4, card.name(), ink);
    }
    cards::pip(lcd, x + 1, y + 13, card.suit(), ink);
    match card.rank() {
        1 => {
            for (row, bits) in cards::SUITS[card.suit()].into_iter().enumerate() {
                for col in 0..7 {
                    if bits & (64 >> col) != 0 {
                        lcd.rect(x + 9 + col * 2, y + 9 + row * 2, 2, 2, ink);
                    }
                }
            }
            sparkle(lcd, x + 15, y + 16);
        }
        2..=10 => spots(lcd, x, y, card, ink),
        rank => court(lcd, x + 9, y + 4, rank, ink),
    }
}

fn spots(lcd: &mut Screen, x: usize, y: usize, card: Card, ink: Ink) {
    // Compact variants keep the two columns legible on the tens.
    const PIPS: [[u8; 5]; 4] = [
        [10, 31, 31, 14, 4],
        [4, 14, 31, 14, 4],
        [4, 14, 31, 21, 4],
        [4, 14, 31, 31, 4],
    ];
    let rank = card.rank();
    let mut dot = |dx: usize, dy: usize| {
        for (row, bits) in PIPS[card.suit()].into_iter().enumerate() {
            for col in 0..5 {
                if bits & (16 >> col) != 0 {
                    lcd.rect(x + dx + col - 2, y + dy + row - 2, 1, 1, ink);
                }
            }
        }
    };
    if rank <= 3 {
        dot(16, 6);
        dot(16, 26);
    } else {
        for col in [11, 20] {
            dot(col, 5);
            dot(col, 27);
            match rank {
                6..=8 => dot(col, 16),
                9.. => {
                    dot(col, 12);
                    dot(col, 20);
                }
                _ => {}
            }
        }
    }
    match rank {
        3 | 5 | 9 => dot(15, 16),
        7 => dot(15, 11),
        8 | 10 => {
            dot(15, 9);
            dot(15, 23);
        }
        _ => {}
    }
}

fn court(lcd: &mut Screen, x: usize, y: usize, rank: u8, ink: Ink) {
    let robe = if ink == RED { INDIGO } else { RED };
    lcd.rect(x, y + 1, 14, 24, BRASS);
    lcd.rect(x + 1, y + 2, 12, 22, [255, 221, 145]);
    lcd.rect(x + 2, y + 6, 10, 13, NIGHT);
    lcd.rect(x + 4, y + 6, 7, 9, CREAM);
    for dx in [5, 9] {
        lcd.rect(x + dx, y + 9, 1, 2, NIGHT);
    }
    lcd.rect(x + 6, y + 13, 3, 1, RED);
    if rank == 11 {
        lcd.rect(x + 2, y + 3, 8, 4, robe);
        lcd.rect(x + 1, y + 5, 11, 2, robe);
        lcd.rect(x + 8, y + 1, 3, 4, NIGHT);
        lcd.rect(x + 10, y, 3, 3, MINT);
    } else {
        for dx in [2, 6, 10] {
            lcd.rect(x + dx, y, 3, 6, NIGHT);
            lcd.rect(x + dx + 1, y + 1, 1, 5, GOLD);
        }
        lcd.rect(x + 2, y + 4, 11, 3, GOLD);
        lcd.rect(x + 6, y + 4, 3, 2, robe);
    }
    lcd.rect(x + 1, y + 18, 12, 6, robe);
    lcd.rect(x + 3, y + 16, 8, 4, ink);
    for offset in 0..5 {
        lcd.rect(x + 2 + offset, y + 17 + offset, 2, 1, GOLD);
        lcd.rect(x + 10 - offset, y + 17 + offset, 2, 1, GOLD);
    }
    if rank == 13 {
        lcd.rect(x + 4, y + 14, 7, 3, NIGHT);
        lcd.rect(x + 5, y + 16, 5, 2, NIGHT);
    }
}

pub(in crate::bevy_shell::casino) fn flip(
    lcd: &mut Screen,
    x: usize,
    y: usize,
    face: Option<Card>,
    frame: usize,
) {
    let mut sprite = Screen::new(true);
    paint(&mut sprite, 0, 0, face);
    let half = CARD_TICKS / 2;
    let width = (WIDTH * frame.abs_diff(half) / half).max(1);
    for row in 0..HEIGHT {
        for col in 0..width {
            let source = 4 * (160 * row + (2 * col + 1) * WIDTH / (2 * width));
            let dest = 4 * (160 * (y + row) + x + (WIDTH - width) / 2 + col);
            if sprite.pixels[source + 3] != 0 {
                lcd.pixels[dest..dest + 4].copy_from_slice(&sprite.pixels[source..source + 4]);
            }
        }
    }
}
