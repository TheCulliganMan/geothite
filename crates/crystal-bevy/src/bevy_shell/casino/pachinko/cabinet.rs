//! Copper rails, a lighthouse on the North Shore and a bank of brass bells.

mod shore;

use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, Screen};

use super::super::{label, rolling, trim::Finish};
use super::board::{self, Contact};
use super::{Game, Shot};

const BLACK: Ink = [19, 15, 40];
const ENAMEL: Ink = [30, 34, 66];
const SLATE: Ink = [45, 68, 109];
const STEEL: Ink = [79, 122, 156];
const TEAL: Ink = [25, 83, 98];
const SEA: Ink = [68, 188, 189];
const COPPER: Ink = [173, 87, 55];
const WINE: Ink = [94, 36, 55];
const RED: Ink = [246, 66, 83];
const WHITE: Ink = [255, 255, 244];

impl Game {
    pub(in crate::bevy_shell::casino) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        let shot = self.shot.as_ref();
        let running = shot.filter(|shot| shot.running());
        let time = running.map_or(0, |shot| shot.elapsed);
        let lit = self.visible_bells();
        let finish = shot.filter(|shot| shot.elapsed >= shot.track.frames.len() - 1);
        let jackpot = finish.is_some_and(|shot| shot.bonus);
        lcd.rect(0, 0, 160, 144, BLACK);
        Finish::Harbor.heading(&mut lcd, "PACHINKO", coins, running.map(|_| 1));
        shore::paint(&mut lcd, time);
        rails(&mut lcd, time, jackpot);
        meters(&mut lcd, self, lit, time, jackpot);
        gates(&mut lcd, finish.and_then(|shot| shot.track.gate), time);
        pins(&mut lcd, lit, running);
        launcher(&mut lcd, self);
        if let Some(shot) = shot {
            if shot.running() || shot.track.gate.is_some() {
                ball(&mut lcd, shot);
            }
        } else {
            let (x, y) = board::START;
            rolling::paint(&mut lcd, usize::from(x), usize::from(y), 0);
        }
        let (status, actions) = self.prompts(coins);
        Finish::Harbor.console(&mut lcd, 118, &status, actions);
        lcd.pixels()
    }
}

fn rails(lcd: &mut Screen, time: usize, jackpot: bool) {
    for y in [14, 116] {
        lcd.rect(0, y, 160, 2, WINE);
        lcd.rect(0, y, 160, 1, COPPER);
        for x in [3, 44, 82, 124] {
            lcd.rect(x, y, 19, 1, GOLD);
            lcd.rect(x + 2, y, 6, 1, CREAM);
        }
    }
    for x in [0, 115] {
        for (dx, ink) in [COPPER, WINE, BLACK, BLACK, WINE, GOLD].into_iter().enumerate() {
            lcd.rect(x + dx, 16, 1, 100, ink);
        }
        for i in 0..12 {
            let y = 18 + i * 8;
            let phase = (i + 4 - (time / 4) % 4) % 4;
            let glow = match (jackpot, phase) {
                (true, _) | (_, 0) => CREAM,
                (_, 1) => GOLD,
                _ => RED,
            };
            lcd.rect(x + 1, y, 4, 4, BLACK);
            lcd.rect(x + 2, y, 2, 4, COPPER);
            lcd.rect(x + 2, y + 1, 2, 2, glow);
            lcd.rect(x + 2, y + 1, 1, 1, CREAM);
            lcd.rect(x + 5, y - 1, 1, 4, CREAM);
            lcd.rect(x + 1, y + 5, 4, 1, COPPER);
        }
    }
}

fn spark(lcd: &mut Screen, x: usize, y: usize, age: usize) {
    let reach = 3 + age / 2;
    if age < 3 {
        lcd.rect(x - reach, y, reach * 2 + 1, 1, GOLD);
        lcd.rect(x, y - reach, 1, reach * 2 + 1, GOLD);
        lcd.rect(x - 1, y - 1, 3, 3, WHITE);
    }
    for side in [x - reach, x + reach] {
        lcd.rect(side, y - reach + 1, 1, 1, CREAM);
        lcd.rect(side, y + reach - 1, 1, 1, GOLD);
    }
}

fn meters(lcd: &mut Screen, game: &Game, lit: u8, time: usize, jackpot: bool) {
    lcd.rect(121, 16, 39, 100, BLACK);
    for (y, height) in [(17, 35), (54, 28), (84, 31)] {
        lcd.rect(122, y, 37, height, COPPER);
        lcd.rect(122, y, 37, 1, GOLD);
        lcd.rect(123, y + 1, 35, height - 2, ENAMEL);
        lcd.rect(123, y + 1, 35, 10, SLATE);
        lcd.rect(124, y + 1, 33, 1, STEEL);
        lcd.rect(124, y + 11, 33, 1, BLACK);
        lcd.rect(126, y, 9, 1, CREAM);
        for x in [122, 157] {
            lcd.rect(x, y, 2, 2, BLACK);
            lcd.rect(x, y + height - 2, 2, 2, BLACK);
        }
    }
    for (y, text, x) in [(20, "BELLS", 126), (57, "AIM", 132), (87, "POWER", 126)] {
        label(lcd, x, y + 1, text, BLACK);
        label(lcd, x, y, text, if y == 20 { GOLD } else { MINT });
    }
    for (i, x) in [129, 140, 151].into_iter().enumerate() {
        let on = lit & (1 << i) != 0 || (jackpot && time != 0);
        let (rim, body, shade) = if on { (CREAM, GOLD, COPPER) } else { (SEA, TEAL, SLATE) };
        for (dy, half) in [0, 1, 2, 2, 2, 3, 4, 4].into_iter().enumerate() {
            lcd.rect(x - half - 1, 30 + dy, 2 * half + 3, 2, BLACK);
            lcd.rect(x - half, 30 + dy, 2 * half + 1, 1, body);
            lcd.rect(x + half, 30 + dy, 1, 1, shade);
            lcd.rect(x - half, 30 + dy, 1, 1, rim);
        }
        lcd.rect(x - 4, 36, 8, 1, rim);
        lcd.rect(x - 1, 38, 3, 1, shade);
        lcd.rect(x, 38, 1, 1, rim);
    }
    for x in [125, 148] {
        lcd.rect(x, 44, 8, 1, COPPER);
        lcd.rect(x + 2, 44, 4, 1, GOLD);
    }
    label(lcd, 135, 41, &format!("+{}", super::BONUS), if jackpot { WHITE } else { GOLD });
    let aim = game.aim_label();
    label(lcd, 141 - aim.len() * 3, 66, &aim, WHITE);
    for row in 0..3 {
        lcd.rect(128 - row, 67 + row, 1, 5 - 2 * row, if game.aim < 0 { GOLD } else { SEA });
        lcd.rect(152 + row, 67 + row, 1, 5 - 2 * row, if game.aim > 0 { GOLD } else { SEA });
    }
    lcd.rect(125, 74, 31, 6, BLACK);
    for i in 0..9 {
        let x = 128 + i * 3;
        let selected = i == (game.aim + 4) as usize;
        lcd.rect(x, 76, 1, 3, if i == 4 { MINT } else { STEEL });
        if selected {
            lcd.rect(x - 1, 75, 3, 3, GOLD);
            lcd.rect(x, 75, 1, 4, CREAM);
        }
    }
    for (i, color) in [SEA, MINT, GOLD, [255, 136, 66], RED].into_iter().enumerate() {
        let x = 126 + i * 6;
        let height = 4 + 3 * i;
        let on = i < usize::from(game.power);
        lcd.rect(x, 113 - height, 5, height, BLACK);
        for step in 0..=i {
            let y = 110 - step * 3;
            lcd.rect(x, y, 5, 2, if on { color } else { SLATE });
            lcd.rect(x, y, 1, 2, if on { CREAM } else { STEEL });
        }
        lcd.rect(x, 113 - height, 5, 1, if on { WHITE } else { STEEL });
    }
    label(lcd, 127, 97, &game.power.to_string(), GOLD);
}

fn gates(lcd: &mut Screen, landed: Option<usize>, time: usize) {
    for (i, amount) in board::GATES.into_iter().enumerate() {
        let x = usize::from(board::LEFT) + i * usize::from(board::WIDTH);
        let (name, ink, field) = match amount {
            0 => ("X", [232, 118, 140], BLACK),
            1 => ("1", MINT, TEAL),
            2 => ("2", MINT, ENAMEL),
            _ => ("5", GOLD, WINE),
        };
        let winner = landed == Some(i) && (time / 4).is_multiple_of(2);
        lcd.rect(x, 99, 12, 17, BLACK);
        lcd.rect(x + 2, 100, 9, 15, if winner { ink } else { field });
        lcd.rect(x + 2, 100, 9, 1, if winner { WHITE } else { SLATE });
        lcd.rect(x + 2, 105, 9, 1, if winner { WHITE } else { ink });
        lcd.rect(x + 3, 115, 7, 1, if winner { WHITE } else { field });
        if amount != 0 {
            lcd.rect(x + 4, 101, 5, 1, ink);
            lcd.rect(x + 5, 102, 3, 1, ink);
            lcd.rect(x + 6, 103, 1, 1, ink);
        }
        label(lcd, x + 4, 107, name, if winner { BLACK } else { ink });
    }
    for i in 0..=board::GATES.len() {
        let x = usize::from(board::LEFT) + i * usize::from(board::WIDTH);
        let y = usize::from(board::MOUTH);
        lcd.rect(x - 1, y, 3, 20, BLACK);
        lcd.rect(x - 1, y, 1, 9, COPPER);
        lcd.rect(x, y, 1, 9, GOLD);
        lcd.rect(x, y + 3, 1, 3, WHITE);
        lcd.rect(x, y + 10, 1, 9, WINE);
        bolt(lcd, x, y);
    }
}

fn bolt(lcd: &mut Screen, x: usize, y: usize) {
    lcd.rect(x - 2, y - 1, 5, 4, BLACK);
    lcd.rect(x - 1, y - 2, 3, 6, BLACK);
    lcd.rect(x - 1, y - 1, 3, 4, TEAL);
    lcd.rect(x - 1, y - 1, 3, 2, MINT);
    lcd.rect(x - 1, y - 1, 2, 1, WHITE);
    lcd.rect(x + 1, y, 1, 1, SEA);
    lcd.rect(x, y + 1, 2, 1, STEEL);
    lcd.rect(x, y + 2, 1, 1, SEA);
}

fn pins(lcd: &mut Screen, lit: u8, running: Option<&Shot>) {
    for &(x, y) in board::PINS {
        bolt(lcd, usize::from(x), usize::from(y));
    }
    let mut ringing = [None; 3];
    if let Some(shot) = running {
        let end = shot.index();
        for (offset, frame) in shot.track.frames[..=end].iter().rev().take(13).enumerate() {
            let age = shot.elapsed - end + offset;
            if age >= 13 {
                break;
            }
            match frame.contact {
                Some(Contact::Pin(i)) if age < 6 => {
                    let (x, y) = board::PINS[i];
                    spark(lcd, usize::from(x), usize::from(y), age);
                }
                Some(Contact::Bell(i)) if ringing[i].is_none() => ringing[i] = Some(age),
                Some(Contact::Divider(i)) if age < 6 => {
                    let x = usize::from(board::LEFT) + i * usize::from(board::WIDTH);
                    spark(lcd, x, usize::from(board::MOUTH), age);
                }
                _ => {}
            }
        }
    }
    for (i, (x, y)) in board::BELLS.into_iter().enumerate() {
        bell(lcd, usize::from(x), usize::from(y), lit & (1 << i) != 0, ringing[i]);
    }
}

fn bell(lcd: &mut Screen, x: usize, y: usize, on: bool, age: Option<usize>) {
    let (rim, body, shadow) = if on {
        (WHITE, [255, 228, 70], [240, 123, 40])
    } else {
        (GOLD, [223, 121, 48], [148, 53, 54])
    };
    let swing = age.map_or(0, |tick| [1, -1, 1, -1, 0][tick / 3]);
    let lip = x.checked_add_signed(swing).expect("bell inside playfield");
    lcd.rect(x - 2, y - 6, 5, 4, BLACK);
    lcd.rect(x - 1, y - 5, 3, 2, rim);
    lcd.rect(x - 4, y - 3, 9, 7, BLACK);
    lcd.rect(x - 3, y - 4, 7, 6, BLACK);
    lcd.rect(x - 2, y - 3, 5, 6, shadow);
    lcd.rect(x - 3, y - 2, 7, 5, shadow);
    lcd.rect(x - 2, y - 3, 4, 1, rim);
    lcd.rect(x - 3, y - 2, 5, 4, body);
    lcd.rect(x - 2, y - 2, 2, 3, rim);
    lcd.rect(x - 2, y - 2, 1, 2, CREAM);
    lcd.rect(x + 3, y - 1, 1, 2, body);
    lcd.rect(lip - 5, y + 1, 11, 4, BLACK);
    lcd.rect(lip - 3, y + 1, 7, 1, shadow);
    lcd.rect(lip - 4, y + 2, 9, 2, shadow);
    lcd.rect(lip - 4, y + 2, 9, 1, rim);
    lcd.rect(lip - 4, y + 3, 6, 1, body);
    lcd.rect(lip - 2, y + 4, 5, 3, BLACK);
    lcd.rect(lip - 1, y + 4, 3, 2, shadow);
    lcd.rect(lip - 1, y + 4, 2, 1, rim);
    if on {
        lcd.rect(x - 6, y - 3, 1, 3, CREAM);
        lcd.rect(x + 6, y - 3, 1, 3, CREAM);
        lcd.rect(x - 7, y - 2, 1, 1, GOLD);
        lcd.rect(x + 7, y - 2, 1, 1, GOLD);
    }
    if let Some(tick) = age {
        let reach = 6 + tick / 4;
        for side in [x - reach, x + reach] {
            lcd.rect(side, y - 2, 1, 4, GOLD);
            lcd.rect(side - 1, y - 5, 3, 1, CREAM);
            lcd.rect(side, y - 6, 1, 3, WHITE);
            lcd.rect(side, y + 4, 1, 1, CREAM);
        }
    }
}

fn launcher(lcd: &mut Screen, game: &Game) {
    lcd.rect(51, 16, 19, 3, BLACK);
    lcd.rect(53, 16, 15, 2, STEEL);
    lcd.rect(54, 16, 13, 1, MINT);
    for x in [52, 68] {
        lcd.rect(x, 16, 1, 2, GOLD);
    }
    for row in 0..5 {
        let x = 60 + i32::from(game.aim) * row / 3;
        let y = 18 + row as usize;
        let left = x as usize - 4;
        lcd.rect(left - 1, y, 11, 1, BLACK);
        lcd.rect(left, y, 9, 1, WINE);
        lcd.rect(left, y, 6, 1, COPPER);
        lcd.rect(left + 1, y, 3, 1, GOLD);
        lcd.rect(left + 2, y, 1, 1, CREAM);
        lcd.rect(left + 7, y, 1, 1, GOLD);
    }
    if game.shot.is_none() {
        for point in board::guide(game.aim, game.power) {
            lcd.rect(usize::from(point.x), usize::from(point.y) + 1, 2, 2, BLACK);
            lcd.rect(usize::from(point.x), usize::from(point.y), 2, 2, CREAM);
        }
    }
}

fn ball(lcd: &mut Screen, shot: &Shot) {
    let index = shot.index();
    if shot.elapsed == index {
        for (i, color) in [COPPER, RED, GOLD].into_iter().enumerate() {
            if let Some(k) = index.checked_sub(6 - i * 2) {
                let frame = shot.track.frames[k];
                lcd.rect(usize::from(frame.x) - 1, usize::from(frame.y) - 1, 2, 2, color);
            }
        }
    }
    let point = shot.current();
    rolling::paint(lcd, usize::from(point.x), usize::from(point.y), point.angle);
}
