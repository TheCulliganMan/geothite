//! The two southern rows share a neon midway. The little marquees use the
//! same motion clock as the other floors and never sample the game's RNG.
mod signs;

use super::super::trim::legend;
use super::{CREAM, Cabinet, Floor, GOLD, INK, Ink, MINT, Screen, center, label};
use crate::bevy_shell::northstar_lcd::comet;

pub(super) const NEON: Ink = [255, 158, 212];
const PINK: Ink = [250, 70, 137];
const SKY: Ink = [119, 231, 255];
const BLUE: Ink = [54, 106, 197];
const PURPLE: Ink = [96, 53, 153];
const NIGHT: Ink = [22, 14, 54];

pub(super) const BACK: &str = "A OR B   BACK TO GAMES";

pub(super) fn rules(game: Cabinet) -> [&'static str; 8] {
    match game {
        Cabinet::LoobitLock => [
            "SLOTS   ONE CENTER LINE",
            "UP/DOWN BET 1-5   A SPIN",
            "L/R PICK    A HOLD/UNDO",
            "HOLD UP TO TWO REELS",
            "DOWN FOR ONE FREE RESPIN",
            "B BANK THE LINE INSTEAD",
            "2 LOOBIT 2×  3 LOOBIT 18×",
            "OTHER TRIPLES PAY 6×",
        ],
        Cabinet::PartyRush => [
            "SLOTS   THREE PAYLINES",
            "UP/DOWN BET 1-5   A SPIN",
            "MATCH PKMN ACROSS A ROW",
            "3 PAY 3×    4 PAY 6×",
            "5 IN A ROW PAY 20×",
            "NEW PKMN FILL THE GAPS",
            "DROPS PAY DOUBLE",
            "UP TO FOUR WAVES TOTAL",
        ],
        Cabinet::Pinball => [
            "1 COIN BUYS THREE BALLS",
            "UP/DOWN TABLE  L/R POWER",
            "A FIRE   B/A FLIPPERS",
            "HIT 3 BUMPERS TO CATCH",
            "EVOLVE TO OPEN A BONUS",
            "SELECT BOOK  START PAUSE",
            "500 PTS/COIN  MAX 20",
            "3 STARS   10S AT 2×",
        ],
        Cabinet::Pachinko => [
            "1 COIN PER BALL",
            "L/R AIM   UP/DOWN POWER",
            "A LAUNCH   B LEAVE",
            "GATE PAYOUTS",
            "0  1  0  1  3  1  0  1  0",
            "LIGHT ALL THREE BELLS",
            "FOR 3 EXTRA COINS",
            "LIGHTS LAST BETWEEN SHOTS",
        ],
        _ => unreachable!("only Midway cabinets have rule cards"),
    }
}

pub(super) fn rule_card(lcd: &mut Screen, game: Cabinet, phase: usize) {
    room(lcd, phase, game.name());
    lcd.rect(0, 33, 160, 111, NIGHT);
    lcd.rect(1, 34, 158, 94, PURPLE);
    lcd.rect(2, 35, 156, 92, INK);
    for (row, line) in rules(game).into_iter().enumerate() {
        let color = match row {
            0 => GOLD,
            6 | 7 => MINT,
            _ => CREAM,
        };
        center(lcd, 39 + row * 11, line, color);
    }
    center(lcd, 133, BACK, NEON);
}

pub(super) fn room(lcd: &mut Screen, phase: usize, title: &str) {
    lcd.rect(0, 0, 160, 144, NIGHT);
    let dusk = [
        [37, 19, 81], [67, 32, 118], [112, 46, 145], [164, 54, 146],
        [209, 70, 140], [252, 107, 125], [255, 152, 116], GOLD,
    ];
    for (i, ink) in dusk.into_iter().enumerate() {
        lcd.rect(0, 4 * i, 160, 4, ink);
    }
    for x in [2, 8, 22, 28, 33, 126, 131, 137, 151, 157] {
        lcd.rect(x, (x * 11 + 3) % 10, 1, 1, CREAM);
    }
    for i in 0..32 {
        let h = 3 + i * 7 % 9;
        lcd.rect(i * 5, 32 - h, 5, h, [62, 26, 103]);
        lcd.rect(i * 5 + 1, 33 - h, 1, 2, NEON);
        lcd.rect(i * 5 + 3, 33 - h, 1, 2, GOLD);
        lcd.rect(i * 5, 31 - h / 2, 7.min(160 - i * 5), h / 2 + 1, NIGHT);
    }
    comet([0, 1, 2, 1][phase / 3 % 4], |x, y, ink| {
        lcd.rect(3 + x, 5 + y, 1, 1, ink);
    });
    wheel(lcd, 143, phase);
    for (inset, ink) in [NIGHT, PINK, NEON, INK].into_iter().enumerate() {
        let u = 32 + inset;
        lcd.rect(u, inset + 4, 160 - 2 * u, 24 - 2 * inset, ink);
        lcd.rect(u + 2, inset + 2, 156 - 2 * u, 28 - 2 * inset, ink);
        lcd.rect(u + 4, inset, 152 - 2 * u, 32 - 2 * inset, ink);
    }
    if title == Floor::Midway.title() {
        marquee(lcd);
    } else {
        center(lcd, 13, title, PINK);
        center(lcd, 12, title, CREAM);
    }
    for i in 0..15 {
        let bulb = if (phase + i).is_multiple_of(4) { CREAM } else { GOLD };
        for y in [1, 29] {
            lcd.rect(37 + i * 6, y, 2, 2, bulb);
        }
    }
    for x in [2, 79, 156] {
        lcd.rect(x, 33, 2, 72, [54, 30, 99]);
        for y in (35..106).step_by(6) {
            let glow = if (y / 6 + phase).is_multiple_of(5) { CREAM } else { PURPLE };
            lcd.rect(x, y, 2, 2, glow);
        }
    }
}

fn marquee(lcd: &mut Screen) {
    // Six wide, slanted letters with a hot pink extrusion under gold leaf.
    let letters = [
        [17, 27, 31, 21, 17, 17, 17], [31, 4, 4, 4, 4, 4, 31],
        [30, 17, 17, 17, 17, 17, 30], [17, 17, 17, 21, 31, 27, 17],
        [14, 17, 17, 31, 17, 17, 17], [17, 17, 17, 10, 4, 4, 4],
    ];
    for offset in [2, 1, 0] {
        for (i, glyph) in letters.iter().enumerate() {
            for (row, bits) in glyph.iter().enumerate() {
                let face = [CREAM, CREAM, [255, 236, 146], GOLD, GOLD, GOLD, [255, 164, 65]];
                let ink = [face[row], PINK, [158, 31, 104]][offset];
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        let x = 43 + i * 13 + col * 2 + (6 - row) / 3;
                        lcd.rect(x, 4 + row * 2 + offset, 3, 2, ink);
                    }
                }
            }
        }
    }
    for (i, letter) in ["A", "R", "C", "A", "D", "E"].into_iter().enumerate() {
        label(lcd, 57 + i * 8, 21, letter, SKY);
    }
    for i in 0..3 {
        let ink = [PINK, NEON, SKY][i];
        lcd.rect(39 + 2 * i, 22 + i * 2, 13 - i * 2, 1, ink);
        lcd.rect(108, 22 + i * 2, 13 - i * 2, 1, ink);
    }
}

fn wheel(lcd: &mut Screen, cx: usize, phase: usize) {
    for row in 0..13 {
        lcd.rect(cx - row / 2 - 1, 16 + row, 2, 1, INK);
        lcd.rect(cx + row / 2, 16 + row, 2, 1, INK);
    }
    for y in -11i32..=11 {
        for x in -11i32..=11 {
            let radius = x * x + y * y;
            let rim = match radius {
                97..=120 => SKY,
                0..=96 if x == 0 || y == 0 || x.abs() == y.abs() => BLUE,
                _ => continue,
            };
            lcd.rect((cx as i32 + x) as usize, (16 + y) as usize, 1, 1, rim);
        }
    }
    lcd.rect(cx - 2, 14, 5, 5, PINK);
    lcd.rect(cx - 1, 15, 3, 3, CREAM);
    for (i, (x, y)) in [
        (11, 5), (18, 8), (21, 15), (18, 22), (11, 25), (4, 22), (1, 15), (4, 8),
    ].into_iter().enumerate() {
        let car = [GOLD, PINK, MINT, NEON][(i + phase) % 4];
        lcd.rect(cx + x - 13, y, 5, 3, INK);
        lcd.rect(cx + x - 12, y, 3, 2, car);
        lcd.rect(cx + x - 12, y, 1, 1, CREAM);
    }
}

pub(super) fn cabinet(
    lcd: &mut Screen,
    x: usize,
    y: usize,
    game: Cabinet,
    active: bool,
    phase: usize,
) {
    let (edge, plate) = match game {
        Cabinet::LoobitLock => (GOLD, [99, 39, 48]),
        Cabinet::PartyRush => (SKY, [26, 57, 109]),
        Cabinet::Pinball => (MINT, [13, 62, 75]),
        Cabinet::Pachinko => (SKY, [31, 53, 107]),
        _ => unreachable!("only Midway games use a neon cabinet"),
    };
    let rim = if active { CREAM } else { edge };
    lcd.rect(x, y + 3, 69, 28, rim);
    lcd.rect(x + 2, y + 1, 65, 32, rim);
    lcd.rect(x + 4, y, 61, 34, rim);
    lcd.rect(x + 1, y + 4, 67, 27, INK);
    lcd.rect(x + 3, y + 2, 63, 30, INK);
    signs::paint(lcd, x, y, game, phase);
    for u in [x + 1, x + 65] {
        for i in 0..4 {
            let lit = active && (i + phase).is_multiple_of(3);
            lcd.rect(u, y + 5 + 4 * i, 3, 3, if lit { PINK } else { plate });
            lcd.rect(u + 1, y + 5 + 4 * i, 1, 2, if lit { CREAM } else { edge });
        }
    }
    let (base, text) = if active { (GOLD, INK) } else { (plate, CREAM) };
    lcd.rect(x + 1, y + 20, 67, 11, base);
    lcd.rect(x + 3, y + 31, 63, 1, base);
    lcd.rect(x + 2, y + 20, 65, 1, rim);
    if active {
        lcd.rect(x + 1, y + 21, 67, 4, [255, 227, 125]);
        for i in 0..5 {
            lcd.rect(x - 6 + i, y + 21 + i, 1, 9 - i * 2, CREAM);
            lcd.rect(x + 74 - i, y + 21 + i, 1, 9 - i * 2, CREAM);
        }
    }
    let left = x + 35 - game.name().len() * 3;
    label(lcd, left, y + 22, game.name(), text);
}

pub(super) fn controls(lcd: &mut Screen, coins: u16, min: u16, prompt: &str) {
    lcd.rect(0, 108, 160, 12, [58, 30, 89]);
    lcd.rect(0, 108, 160, 1, NEON);
    lcd.rect(0, 109, 160, 1, PURPLE);
    for (dx, ink) in [PINK, NEON, INK, SKY, BLUE].into_iter().enumerate() {
        for i in 0..10 {
            lcd.rect(79 + dx - i / 3, 110 + i, 1, 1, ink);
        }
    }
    lcd.rect(4, 112, 8, 6, GOLD);
    lcd.rect(5, 111, 6, 8, GOLD);
    lcd.rect(5, 112, 5, 5, [202, 94, 43]);
    lcd.rect(7, 112, 1, 5, CREAM);
    label(lcd, 16, 111, &format!("COINS {coins:04}"), GOLD);
    let cost = if coins < min { [255, 132, 135] } else { MINT };
    label(lcd, 95, 111, &format!("MIN BET {min}"), cost);
    legend(lcd, 123, prompt, CREAM);
    lcd.rect(0, 132, 160, 12, [36, 23, 71]);
    lcd.rect(0, 132, 160, 1, PURPLE);
    label(lcd, 5, 135, "START", NEON);
    label(lcd, 41, 135, "RULES", CREAM);
    label(lcd, 89, 135, "SELECT", SKY);
    label(lcd, 131, 135, "NEXT", CREAM);
}
