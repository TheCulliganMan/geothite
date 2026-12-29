//! Miniature gaming tables and their placards.
use super::{CREAM, Cabinet, Floor, GOLD, INK, Ink, MINT, NIGHT, RUBY, Screen, label, midway};
use crate::bevy_shell::casino::cards;

const BRASS: Ink = [208, 125, 50];
const WOOD: Ink = [115, 52, 43];
const FELT: Ink = [15, 117, 94];
const BAIZE: Ink = [30, 86, 125];
const IVORY: Ink = [255, 252, 223];

pub(super) fn draw(
    lcd: &mut Screen,
    x: usize,
    y: usize,
    game: Cabinet,
    active: bool,
    accent: Ink,
    phase: usize,
) {
    let trim = if active { accent } else { BRASS };
    match Floor::of(game) {
        Floor::Midway => return midway::cabinet(lcd, x, y, game, active, phase),
        Floor::Starlight => table(lcd, x, y, game, trim, FELT),
        Floor::Aurora => table(lcd, x, y, game, trim, BAIZE),
    }
    placard(lcd, x, y, game.name(), active, trim);
}

fn table(lcd: &mut Screen, x: usize, y: usize, game: Cabinet, trim: Ink, cloth: Ink) {
    // Rounded corners, wooden lip, padded rim and recessed felt.
    for (i, ink) in [INK, trim, WOOD, cloth].into_iter().enumerate() {
        let left = x + i;
        let width = 69 - i * 2;
        lcd.rect(left + 6, y + i + 1, width - 12, 23 - 2 * i, ink);
        lcd.rect(left + 3, y + i + 2, width - 6, 21 - 2 * i, ink);
        lcd.rect(left + 1, y + i + 4, width - 2, 17 - 2 * i, ink);
        lcd.rect(left, y + i + 7, width, 11 - 2 * i, ink);
    }
    for (u, h, chip) in [(x + 6, 3, RUBY), (x + 55, 2, NIGHT)] {
        for j in 0..h {
            let v = y + 16 - j * 3;
            lcd.rect(u, v, 8, 3, INK);
            lcd.rect(u, v, 8, 2, chip);
            lcd.rect(u + 1, v, 1, 2, CREAM);
            lcd.rect(u + 5, v, 1, 2, CREAM);
            lcd.rect(u + 1, v - 1, 6, 1, chip);
        }
        lcd.rect(u + 2, y + 18 - h * 3, 4, 1, IVORY);
    }
    match game {
        Cabinet::Slots => reels(lcd, x + 17, y),
        Cabinet::Blackjack => {
            card(lcd, x + 21, y + 3, "A", RUBY);
            card(lcd, x + 34, y + 1, "K", NIGHT);
        }
        Cabinet::Roulette => wheel(lcd, x + 34, y + 10),
        Cabinet::Dice => {
            die(lcd, x + 18, y + 4, true);
            die(lcd, x + 36, y + 2, false);
        }
        Cabinet::CardFlip => {
            card(lcd, x + 21, y + 2, "", BAIZE);
            card(lcd, x + 36, y + 2, "6", RUBY);
        }
        Cabinet::Poker => {
            for (i, rank) in ["A", "K", "Q", "J", "10"].into_iter().enumerate() {
                card(lcd, x + 14 + 7 * i, y + i.abs_diff(2) * 2, rank, RUBY);
            }
        }
        Cabinet::Baccarat => {
            card(lcd, x + 16, y + 2, "8", NIGHT);
            card(lcd, x + 40, y + 2, "9", RUBY);
            label(lcd, x + 32, y + 7, "V", GOLD);
        }
        Cabinet::HighLow => {
            card(lcd, x + 28, y + 1, "7", NIGHT);
            for i in 0..5 {
                lcd.rect(x + 21 - i, y + 5 + i, 2 * i + 1, 1, MINT);
                lcd.rect(x + 48 - i, y + 15 - i, 2 * i + 1, 1, GOLD);
            }
            lcd.rect(x + 20, y + 9, 3, 6, MINT);
            lcd.rect(x + 47, y + 6, 3, 6, GOLD);
        }
        Cabinet::LoobitLock | Cabinet::PartyRush | Cabinet::Pinball | Cabinet::Pachinko => {
            unreachable!("Midway machines have a cabinet instead of a felt table")
        }
    }
}

fn placard(lcd: &mut Screen, x: usize, y: usize, name: &str, active: bool, trim: Ink) {
    lcd.rect(x, y + 20, 69, 14, INK);
    lcd.rect(x + 1, y + 21, 67, 12, trim);
    lcd.rect(x + 2, y + 22, 65, 10, if active { trim } else { NIGHT });
    label(
        lcd,
        x + 35 - 3 * name.len(),
        y + 23,
        name,
        if active { INK } else { CREAM },
    );
    if active {
        for i in 0..4 {
            for px in [x - 4 + i, x + 72 - i] {
                lcd.rect(px, y + 23 + i, 1, 8 - 2 * i, IVORY);
            }
        }
        for px in [x + 6, x + 60] {
            lcd.rect(px, y + 5, 5, 1, IVORY);
            lcd.rect(px + 2, y + 3, 1, 5, IVORY);
        }
    }
}

fn card(lcd: &mut Screen, x: usize, y: usize, rank: &str, ink: Ink) {
    lcd.rect(x, y, 14, 20, INK);
    lcd.rect(x + 1, y + 1, 12, 18, IVORY);
    if rank.is_empty() {
        lcd.rect(x + 2, y + 2, 10, 16, [68, 54, 118]);
        for i in 0..4 {
            lcd.rect(x + 6 - i, y + 6 + i, 2 + 2 * i, 8 - 2 * i, GOLD);
        }
        return;
    }
    label(lcd, x + if rank == "10" { 1 } else { 2 }, y + 2, rank, ink);
    cards::pip(lcd, x + 5, y + 11, if ink == RUBY { 0 } else { 3 }, ink);
}

fn reels(lcd: &mut Screen, x: usize, y: usize) {
    lcd.rect(x, y + 2, 34, 18, INK);
    lcd.rect(x + 2, y, 30, 21, WOOD);
    lcd.rect(x + 1, y + 2, 32, 17, RUBY);
    lcd.rect(x + 3, y + 4, 28, 13, GOLD);
    lcd.rect(x + 4, y + 5, 26, 11, INK);
    for i in 0..3 {
        lcd.rect(x + 5 + 8 * i, y + 6, 7, 9, IVORY);
        label(lcd, x + 6 + 8 * i, y + 7, "7", RUBY);
    }
    lcd.rect(x + 34, y + 11, 3, 5, BRASS);
    lcd.rect(x + 36, y + 5, 1, 10, GOLD);
    lcd.rect(x + 35, y + 3, 3, 4, RUBY);
    lcd.rect(x + 35, y + 3, 2, 1, CREAM);
    for i in 0..7 {
        lcd.rect(x + 4 + 4 * i, y + 1, 2, 2, GOLD);
    }
}

fn die(lcd: &mut Screen, x: usize, y: usize, white: bool) {
    lcd.rect(x, y + 1, 15, 15, INK);
    lcd.rect(x + 1, y + 1, 13, 14, if white { BRASS } else { WOOD });
    lcd.rect(x + 1, y, 13, 13, if white { IVORY } else { RUBY });
    let pip = if white { INK } else { IVORY };
    for u in [x + 3, x + 10] {
        for v in [y + 2, y + 9] {
            lcd.rect(u, v, 2, 2, pip);
        }
    }
    if white {
        lcd.rect(x + 6, y + 5, 3, 3, RUBY);
    }
}

fn wheel(lcd: &mut Screen, x: usize, y: usize) {
    for v in -10i32..=10 {
        for u in -16i32..=16 {
            let r = 4 * u * u + 10 * v * v;
            let color = match r {
                0..=52 => GOLD,
                53..=190 => WOOD,
                191..=615 if u.abs() <= 3 && v < 0 => FELT,
                191..=615 => {
                    let sector = (v as f32 * 1.6).atan2(u as f32) * 6.0 / std::f32::consts::PI;
                    if sector.floor() as i32 % 2 == 0 {
                        RUBY
                    } else {
                        INK
                    }
                }
                616..=785 => GOLD,
                786..=940 => BRASS,
                941..=1024 => INK,
                _ => continue,
            };
            lcd.rect(
                (x as i32 + u) as usize,
                (y as i32 + v) as usize,
                1,
                1,
                color,
            );
        }
    }
    lcd.rect(x - 6, y, 13, 1, GOLD);
    lcd.rect(x, y - 4, 1, 9, IVORY);
    lcd.rect(x + 7, y - 6, 3, 3, IVORY);
}
