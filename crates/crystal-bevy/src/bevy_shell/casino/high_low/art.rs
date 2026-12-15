//! A pair of large index cards on a moonlit lake under the northern lights.

use std::f32::consts::PI;

use crate::bevy_shell::casino::{cards, center, label};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};

use super::{Call, Card, FLIP, Game};

const DEEP: Ink = [16, 18, 50];
const CORAL: Ink = [208, 41, 77];
const IVORY: Ink = [255, 251, 226];
const WIDTH: usize = 37;
const HEIGHT: usize = 50;

impl Game {
    pub(in crate::bevy_shell::casino) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        lcd.rect(0, 0, 160, 144, NIGHT);
        lake(&mut lcd);
        star(&mut lcd, 8, 7, GOLD);
        label(&mut lcd, 17, 4, "HIGH LOW", CREAM);
        if self.frame == FLIP {
            label(&mut lcd, 94, 4, &format!("COINS {coins:04}"), GOLD);
        } else {
            label(&mut lcd, 105, 4, "TURNING", GOLD);
        }
        // Show both ends of the ranking until the first real hand is dealt.
        let base = self.hand.as_ref().map_or(Card(0), |hand| hand.base);
        let next = self.hand.as_ref().and_then(|hand| hand.result);
        card(&mut lcd, 22, 29, Some(base));
        if let Some(hand) = &self.hand {
            let high = hand.call == Call::Higher;
            for dy in 0..6 {
                let y = if high { 27 + dy } else { 39 - dy };
                lcd.rect(80 - dy, y, 1 + 2 * dy, 1, NIGHT);
            }
            lcd.rect(78, 31, 5, 7, NIGHT);
            for i in 1..=3 {
                let x = 62 + usize::from(i) * 9;
                lcd.rect(x - 3, 84, 7, 7, DEEP);
                let color = if i == hand.number {
                    GOLD
                } else if i < hand.number {
                    MINT
                } else {
                    [70, 91, 143]
                };
                star(&mut lcd, x, 87, color);
            }
        }
        if self.frame < FLIP {
            let face = if self.frame < FLIP / 2 {
                None
            } else {
                next.map(|result| result.card)
            };
            flip(&mut lcd, face, self.frame);
        } else {
            let face = if self.hand.is_none() {
                Some(Card(51))
            } else {
                next.map(|result| result.card)
            };
            card(&mut lcd, 101, 29, face);
            if next.is_some_and(|result| result.paid > 0 && result.card.rank() != base.rank()) {
                for (x, y) in [(99, 32), (135, 25), (141, 75), (106, 83)] {
                    star(&mut lcd, x, y, GOLD);
                }
            }
        }
        let (first, second, buttons) = self.captions(coins);
        center(&mut lcd, 99, &first, CREAM);
        center(&mut lcd, 113, &second, GOLD);
        lcd.rect(0, 126, 160, 1, [88, 103, 147]);
        center(&mut lcd, 132, buttons, MINT);
        lcd.pixels()
    }
}

fn star(lcd: &mut Screen, x: usize, y: usize, ink: Ink) {
    lcd.rect(x - 3, y, 7, 1, ink);
    lcd.rect(x, y - 3, 1, 7, ink);
    lcd.rect(x - 1, y - 1, 3, 3, ink);
}

fn lake(lcd: &mut Screen) {
    for y in 15usize..93 {
        let ink = match y {
            15..=23 => DEEP,
            24..=33 => [33, 45, 102],
            34..=41 => [53, 74, 135],
            42..=49 => [104, 91, 163],
            50..=55 => [205, 110, 151],
            56..=63 => [255, 169, 122],
            _ => [40, 71, 123],
        };
        lcd.rect(0, y, 160, 1, ink);
    }
    for x in 0usize..160 {
        let phase = x as f32 * 0.07;
        let ribbon = (35.0 + 6.0 * phase.sin() + 4.0 * (phase * 2.1).cos()) as usize;
        let height = 7 + x * 43 % 6;
        for dy in 0..height {
            let ink = match dy {
                0 => [116, 245, 200],
                1..=2 => [38, 190, 169],
                3..=5 => [32, 133, 150],
                _ => [36, 80, 121],
            };
            lcd.rect(x, ribbon - dy, 1, 1, ink);
        }
        if (x * 17).is_multiple_of(13) {
            lcd.rect(x, 17 + (x * 7) % 24, 1, 1, CREAM);
        }
        let ridge = (4.0 + 2.5 * (phase * 2.0).sin()) as usize;
        lcd.rect(x, 63 - ridge, 1, ridge + 1, [90, 75, 125]);
        let shore = 2 + (x * 13 % 7) / 2;
        lcd.rect(x, 67 - shore, 1, shore, [37, 42, 85]);
    }
    for y in 0usize..25 {
        let radius = (156 - y.abs_diff(12).pow(2)).isqrt();
        lcd.rect(
            80 - radius,
            21 + y,
            2 * radius + 1,
            1,
            if y < 17 { IVORY } else { GOLD },
        );
    }
    for i in 0..55 {
        let x = 2 + i * 31 % 148;
        let y = 68 + i * 7 % 25;
        lcd.rect(x, y, 2 + i % 8, 1, [59, 116, 158]);
    }
    for y in 0..14 {
        let width = 9 - y / 2;
        lcd.rect(
            79 - width + y * 5 % 4,
            68 + y,
            2 * width,
            1,
            if y % 3 == 1 { CREAM } else { [227, 121, 144] },
        );
    }
    for (x, h) in [
        (5usize, 42usize),
        (15, 29),
        (63, 15),
        (93, 19),
        (145, 32),
        (155, 46),
    ] {
        for k in 0..h {
            let width = (k % 7 + k) / 6;
            let left = x - width.min(x);
            lcd.rect(left, 69 - h + k, (2 * width + 1).min(160 - left), 1, DEEP);
        }
    }
    lcd.rect(0, 14, 160, 1, GOLD);
    lcd.rect(0, 93, 160, 1, GOLD);
}

fn card(lcd: &mut Screen, x: usize, y: usize, face: Option<Card>) {
    for (offset, ink) in [(0, DEEP), (1, GOLD), (2, IVORY)] {
        let width = WIDTH - 2 * offset;
        let height = HEIGHT - 2 * offset;
        lcd.rect(x + offset + 2, y + offset, width - 4, height, ink);
        lcd.rect(x + offset, y + offset + 2, width, height - 4, ink);
    }
    if let Some(face) = face {
        let ink = if face.suit() < 2 { CORAL } else { NIGHT };
        cards::pip(lcd, x + 5, y + 5, face.suit(), ink);
        cards::pip(lcd, x + 25, y + 38, face.suit(), ink);
        let scale = if face.rank() == 10 { 2 } else { 3 };
        let left = x + 19 - scale * face.name().len() * 3;
        lcd.scaled_text(left, y + 25 - scale * 7 / 2, face.name(), ink, scale)
            .expect("centered rank fits the card");
        for d in 0..3 {
            lcd.rect(x + 24, y + 6 + d * 2, 7 - d * 2, 1, GOLD);
            lcd.rect(x + 6 + d * 2, y + 42 - d * 2, 7 - d * 2, 1, GOLD);
        }
        return;
    }
    for j in 3..HEIGHT - 3 {
        for i in 3..WIDTH - 3 {
            let radius = i.abs_diff(18) * 3 + j.abs_diff(25) * 2;
            let ink = match radius {
                0..=24 => DEEP,
                25..=28 => GOLD,
                29..=33 => [51, 74, 145],
                34..=36 => MINT,
                _ if (i + j).is_multiple_of(6) || i % 6 == j % 6 => [40, 146, 162],
                _ => [38, 77, 135],
            };
            lcd.rect(x + i, y + j, 1, 1, ink);
        }
    }
    star(lcd, x + 18, y + 25, GOLD);
    for d in [11, 39] {
        lcd.rect(x + 17, y + d - 1, 3, 3, IVORY);
    }
}

fn flip(lcd: &mut Screen, face: Option<Card>, frame: usize) {
    let angle = PI * frame as f32 / FLIP as f32;
    let width = ((WIDTH as f32 * angle.cos().abs()).round() as usize).max(1);
    let top = 29 - (angle.sin() * 6.0) as usize;
    let mut sprite = Screen::new(true);
    card(&mut sprite, 0, 0, face);
    for row in 0..HEIGHT {
        for col in 0..width {
            let source = 4 * (row * 160 + (2 * col + 1) * WIDTH / (2 * width));
            if sprite.pixels[source + 3] != 0 {
                let dest = 4 * ((top + row) * 160 + 101 + (WIDTH - width) / 2 + col);
                lcd.pixels[dest..dest + 4].copy_from_slice(&sprite.pixels[source..source + 4]);
            }
        }
    }
}
