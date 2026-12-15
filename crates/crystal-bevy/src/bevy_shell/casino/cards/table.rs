//! Felt, engraved backs and player-visible faces for the Minnesota card table.

use crate::bevy_shell::northstar_lcd::{self, CREAM, GOLD, Ink, MINT, NIGHT, Screen};
use crate::bevy_shell::{VisibleCardFlip, VisibleCardFlipAnimation as Animation};

use super::super::{center, label};
use super::SUITS;

pub(super) const RUBY: Ink = [173, 34, 54];
const SHADOW: Ink = [9, 51, 55];
const BRASS: Ink = [199, 129, 57];
const VIOLET: Ink = [65, 52, 128];
const LILAC: Ink = [113, 97, 182];

pub(super) fn ink(suit: usize) -> Ink {
    if suit < 2 { RUBY } else { NIGHT }
}

fn star(lcd: &mut Screen, x: usize, y: usize) {
    lcd.rect(x - 4, y, 9, 1, GOLD);
    lcd.rect(x, y - 4, 1, 9, GOLD);
    lcd.rect(x - 1, y - 1, 3, 3, GOLD);
    lcd.rect(x, y, 1, 1, CREAM);
}

pub(super) fn felt(lcd: &mut Screen) {
    lcd.rect(0, 0, 160, 144, NIGHT);
    star(lcd, 8, 7);
    for y in [14, 113] {
        lcd.rect(0, y, 160, 1, GOLD);
    }
    // Soft pools of lamplight over a green baize weave.
    for y in 15_usize..113 {
        for x in 0_usize..160 {
            let radius = x.abs_diff(80).pow(2) + y.abs_diff(64).pow(2);
            let fiber = (7 * x + 13 * y + x * y) % 17;
            let shade = (26 - (radius / 342).min(26) + fiber / 5) as u8;
            lcd.rect(x, y, 1, 1, [11, 70 + 2 * shade, 76 + shade]);
        }
    }
    for x in [0, 157] {
        lcd.rect(x, 15, 3, 98, [106, 43, 48]);
        lcd.rect(x + 1, 15, 1, 98, BRASS);
        for y in (23..112).step_by(21) {
            lcd.rect(x, y, 3, 3, GOLD);
            lcd.rect(x + 1, y + 1, 1, 1, CREAM);
        }
    }
}

fn chips(lcd: &mut Screen, x: usize, y: usize, count: usize, ink: Ink) {
    lcd.rect(x - 8, y - 2, 21, 6, SHADOW);
    for i in 0..count {
        let row = y - 3 * i;
        lcd.rect(x - 10, row - 5, 21, 5, NIGHT);
        lcd.rect(x - 8, row - 7, 17, 8, NIGHT);
        lcd.rect(x - 9, row - 5, 19, 4, ink);
        lcd.rect(x - 7, row - 6, 15, 6, ink);
        for u in [x - 8, x - 1, x + 6] {
            lcd.rect(u, row - 4, 3, 3, CREAM);
        }
        lcd.rect(x - 6, row - 7, 13, 4, CREAM);
        lcd.rect(x - 4, row - 6, 9, 2, ink);
    }
}

pub(super) fn fan(lcd: &mut Screen) {
    for (x, tilt, face, corner) in [(53, -1, 16, 35), (107, 1, 23, 119)] {
        card(lcd, x, 58, tilt, 19, Some(face));
        // Set these small indices upright on the exposed corners. Tilting
        // one-pixel type breaks the strokes at this resolution.
        let suit = usize::from(face % 4);
        label(lcd, corner + 1, 40, &(face / 4 + 1).to_string(), ink(suit));
        super::pip(lcd, corner, 48, suit, ink(suit));
    }
    card(lcd, 80, 52, 0, 19, None);
    for (x, y) in [(28, 38), (42, 25), (117, 25), (132, 38)] {
        star(lcd, x, y);
    }
    for (x, y, count, color) in [
        (19, 82, 6, RUBY),
        (33, 88, 3, BRASS),
        (140, 79, 4, BRASS),
        (128, 88, 5, RUBY),
    ] {
        chips(lcd, x, y, count, color);
    }
}

pub(super) fn deal(lcd: &mut Screen, game: &VisibleCardFlip) {
    center(lcd, 20, &format!("ROUND {}/12", game.round + 1), CREAM);
    for x in [14, 145] {
        star(lcd, x, 50);
        star(lcd, x, 77);
    }
    for side in 0..2 {
        let chosen = side == game.which_card;
        let mut x = 47 + 66 * side as i32;
        let mut y = 70;
        match game.animation {
            Animation::WaitStake => {
                x = 78 + side as i32 * 4;
                y = 61 - side as i32 * 3;
            }
            Animation::Deal { frame } => {
                let elapsed = (i32::from(frame) - 15 * side as i32).clamp(0, 24);
                let left = 24 - elapsed;
                x += (78 + side as i32 * 4 - x) * left * left / 576;
                y -= (9 + 3 * side as i32 + elapsed) * left / 24;
            }
            Animation::Cycle { .. } if chosen => {
                y -= 6;
                for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    let u = (x + dx * 23) as usize;
                    let v = (y + dy * 30) as usize;
                    lcd.rect(u - if dx > 0 { 6 } else { 0 }, v, 8, 2, GOLD);
                    lcd.rect(u, v - if dy > 0 { 6 } else { 0 }, 2, 8, GOLD);
                }
                label(lcd, x as usize - 3, 102, "^", GOLD);
            }
            Animation::SelectFlash { frame } => {
                let t = i32::from(frame);
                if chosen {
                    x += (30 - x) * t * t / 529;
                    y -= 6 + t * (35 - t) / 30;
                } else {
                    y += t * t / 2;
                }
            }
            _ => {}
        }
        card(lcd, x, y, 0, 19, None);
    }
}

pub(super) fn show(lcd: &mut Screen, game: &VisibleCardFlip) {
    let round = format!("{}/12", game.round + 1);
    label(lcd, 30 - round.len() * 3, 19, &round, CREAM);
    let half_width = match game.animation {
        Animation::Turn { frame } => {
            let t = f32::from(frame) / 23.0 * std::f32::consts::PI;
            (19.0 * t.cos().abs()).round().max(1.0) as i32
        }
        _ => 19,
    };
    card(lcd, 30, 56, 0, half_width, super::drawn(game));
    let side = if game.which_card == 0 {
        "LEFT"
    } else {
        "RIGHT"
    };
    label(lcd, 30 - side.len() * 3, 89, side, MINT);
    label(lcd, 9, 101, "STAKE 3", CREAM);
    if let Animation::Payout { remaining, .. } = game.animation {
        for i in 0..4 {
            let tick = usize::from(remaining) + i * 7;
            star(lcd, [9, 51][i % 2], 32 + tick * 3 % 52);
        }
    }
}

// Inverse sample at native pixel centers. A quarter-slope tilt fans the two
// outside cards, and the changing projected half-width turns a single card.
fn card(lcd: &mut Screen, x: i32, y: i32, tilt: i32, half_width: i32, face: Option<u8>) {
    let rank = face
        .filter(|_| tilt == 0)
        .map(|id| northstar_lcd::letter(char::from(b'1' + id / 4)));
    for py in (y - 33).max(15)..=(y + 35).min(112) {
        for px in (x - 26).max(3)..=(x + 28).min(156) {
            let u = px - x + tilt * (py - y) / 4;
            let v = py - y - tilt * (px - x) / 4;
            let outline = |a: i32, b: i32| {
                a.abs() <= half_width && b.abs() <= 26 && a.abs() + b.abs() <= half_width + 24
            };
            let color = if outline(u, v) {
                if u.abs() == half_width || v.abs() == 26 || u.abs() + v.abs() == half_width + 24 {
                    NIGHT
                } else if v == 25 || u == half_width - 1 {
                    [208, 184, 165]
                } else if let Some(id) = face {
                    front(u * 19 / half_width, v, id, rank)
                } else {
                    back(u * 19 / half_width, v)
                }
            } else if outline(u - 2, v - 3) {
                SHADOW
            } else {
                continue;
            };
            lcd.rect(px as usize, py as usize, 1, 1, color);
        }
    }
}

fn back(u: i32, v: i32) -> Ink {
    let (x, y) = (u.abs(), v.abs());
    let edge = (16 - x).min(23 - y);
    let diamond = 4 * x + 3 * y;
    if edge < 0 {
        CREAM
    } else if edge == 0 {
        NIGHT
    } else if edge == 1 || (49..54).contains(&diamond) {
        GOLD
    } else if x.max(y) <= 1 {
        CREAM
    } else if 4 * x + y <= 13 || 3 * y + x <= 10 || (x - y).abs() <= 1 && x + y < 12 {
        if u + v < 0 { CREAM } else { GOLD }
    } else if diamond < 49 {
        NIGHT
    } else if (x + y) % 6 == 0 || (x - y) % 6 == 0 {
        LILAC
    } else {
        VIOLET
    }
}

fn front(u: i32, v: i32, face: u8, digit: Option<[u8; 7]>) -> Ink {
    let (x, y) = if v <= 0 { (u, v) } else { (-u, -v) };
    let suit = usize::from(face % 4);
    let rank = face / 4 + 1;
    let pip = |dx: i32, dy: i32| {
        dx.abs() <= 3 && dy.abs() <= 3 && SUITS[suit][(dy + 3) as usize] & (64 >> (dx + 3)) != 0
    };
    let corner = digit.is_some_and(|glyph| {
        pip(x + 13, y + 11)
            || ((-15..=-11).contains(&x)
                && (-22..=-16).contains(&y)
                && glyph[(y + 22) as usize] & (16 >> (x + 15)) != 0)
    });
    let column = if rank >= 4 { 5 } else { 0 };
    let outer = rank >= 2 && pip(x.abs() - column, y + 13);
    let middle = (rank % 2 == 1 && pip(u, v)) || (rank == 6 && pip(u.abs() - 5, v));
    if corner || outer || middle {
        ink(suit)
    } else {
        CREAM
    }
}
