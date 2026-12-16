//! Five reels of Minnesota Pokémon. Winning rows light up before the next drop.
use super::super::portraits::CAST;
use super::cascade::{Cascade, DROP, FLASH, PAY, Wave};
use super::{CREAM, GOLD, Ink, MINT, Phase, Screen, glint, label, stop};

const NAVY: Ink = [17, 21, 55];
const STEEL: Ink = [48, 71, 118];
const SKY: Ink = [98, 201, 236];
const RED: Ink = [247, 61, 80];
const PAPER: Ink = [243, 249, 255];
const TOP: usize = 28;
const PITCH: usize = 20;

pub(super) fn paint(lcd: &mut Screen, cascade: &Cascade, phase: Phase, frame: usize, end: usize) {
    lcd.rect(0, 14, 160, 99, NAVY);
    label(lcd, 10, 16, "MATCH 3+", CREAM);
    label(lcd, 77, 16, "DROPS PAY", MINT);
    label(lcd, 137, 16, "2×", GOLD);
    glint(lcd, 67, 19, SKY);
    lcd.rect(9, 24, 142, 67, STEEL);
    lcd.rect(10, 25, 140, 65, SKY);
    lcd.rect(11, 26, 138, 63, NAVY);
    lcd.rect(18, 25, 124, 1, PAPER);
    lcd.rect(18, 89, 124, 1, [58, 134, 175]);
    for x in [4, 155] {
        lcd.rect(x - 2, 25, 5, 65, STEEL);
        lcd.rect(x - 1, 25, 2, 65, SKY);
        for i in 0..3 {
            let y = TOP + i * PITCH + 9;
            let body = if (i + frame / 5) % 3 == 0 { GOLD } else { RED };
            ball(lcd, x, y, body);
        }
    }
    for col in 0..5 {
        let center = 26 + col * 27;
        for row in 0..3 {
            let y = TOP + row * PITCH;
            lcd.rect(center - 13, y, 26, 19, [126, 161, 196]);
            lcd.rect(center - 12, y + 1, 24, 17, [210, 227, 248]);
            lcd.rect(center - 12, y + 3, 24, 12, PAPER);
            lcd.rect(center - 12, y + 6, 24, 7, [255; 3]);
            lcd.rect(center - 9, y + 17, 18, 1, [171, 197, 231]);
        }
        if phase == Phase::Betting {
            let grid = cascade.waves.last().map_or(&cascade.before, |wave| &wave.grid);
            for (y, row) in grid.iter().enumerate() {
                portrait(lcd, center, top(y), row[col]);
            }
        } else if frame < stop(4) {
            let span = stop(col);
            let remaining = span.saturating_sub(frame);
            let offset = 7 * PITCH * remaining * remaining / (span * span);
            for row in -7..3 {
                let y = top(0) + row * PITCH as i32 + offset as i32;
                let symbol = match row {
                    -7..=-5 => cascade.before[(row + 7) as usize][col],
                    0..=2 => cascade.waves[0].grid[row as usize][col],
                    _ => ((col + (-row) as usize) % CAST.len()) as u8,
                };
                portrait(lcd, center, y, symbol);
            }
        } else {
            let (index, age) = cascade.current(frame);
            let wave = &cascade.waves[index];
            if age >= FLASH {
                drop_column(lcd, center, col, wave, &cascade.waves[index + 1], age - FLASH);
                continue;
            }
            for (y, row) in wave.grid.iter().enumerate() {
                if wave.hit(col, y) {
                    let rim = if age / 4 % 2 == 0 { GOLD } else { MINT };
                    let row = TOP + y * PITCH;
                    lcd.rect(center - 13, row, 26, 19, rim);
                    lcd.rect(center - 12, row + 1, 24, 17, [215, 128, 47]);
                    lcd.rect(center - 11, row + 2, 22, 15, [255, 241, 157]);
                    for x in [center - 13, center + 9] {
                        for edge in [row, row + 18] {
                            lcd.rect(x, edge, 4, 1, CREAM);
                        }
                    }
                    for x in [center - 11, center + 10] {
                        glint(lcd, x, row + 9, rim);
                        lcd.rect(x, row + 8, 1, 3, [255; 3]);
                    }
                    if age + 6 >= FLASH && index + 1 < cascade.waves.len() {
                        let d = age + 7 - FLASH;
                        glint(lcd, center - d, TOP + y * PITCH + 10 - d, CREAM);
                        glint(lcd, center + d, TOP + y * PITCH + 10 + d, rim);
                        continue;
                    }
                    let lift = [0, 1, 2, 1, 0][(age / 3) % 5];
                    portrait(lcd, center, top(y) - lift, wave.grid[y][col]);
                    continue;
                }
                portrait(lcd, center, top(y), row[col]);
            }
        }
    }
    for (i, x) in [29, 80, 131].into_iter().enumerate() {
        let count = i + 3;
        let hit = matches!(phase, Phase::Settled(1..)) && frame == end && cascade.matched(count);
        lcd.rect(x - 24, 93, 48, 19, if hit { GOLD } else { STEEL });
        lcd.rect(x - 22, 93, 44, 1, if hit { CREAM } else { SKY });
        lcd.rect(x - 23, 94, 46, 17, NAVY);
        lcd.rect(x - 23, 94, 46, 8, if hit { [165, 57, 64] } else { [34, 53, 90] });
        for j in 0..count {
            ball(lcd, x + 8 * j - 4 * (count - 1), 98, if hit { GOLD } else { RED });
        }
        let pay = format!("{}×", PAY[i]);
        label(lcd, x - pay.chars().count() * 3, 103, &pay, GOLD);
        if hit {
            for u in [x - 17, x + 17] {
                glint(lcd, u, 106, CREAM);
            }
        }
    }
}

fn ball(lcd: &mut Screen, x: usize, y: usize, body: Ink) {
    lcd.rect(x - 3, y - 2, 7, 5, NAVY);
    lcd.rect(x - 2, y - 3, 5, 7, NAVY);
    lcd.rect(x - 1, y - 2, 3, 1, body);
    lcd.rect(x - 2, y - 1, 5, 1, body);
    lcd.rect(x - 2, y - 1, 1, 1, CREAM);
    lcd.rect(x - 2, y + 1, 5, 1, PAPER);
    lcd.rect(x - 1, y + 2, 3, 1, SKY);
    lcd.rect(x, y, 1, 1, PAPER);
}

fn portrait(lcd: &mut Screen, center: usize, top: i32, symbol: u8) {
    CAST[usize::from(symbol)].paint(lcd, center, top, TOP as i32..(TOP + 3 * PITCH) as i32);
}

fn top(row: usize) -> i32 {
    (TOP + PITCH * row + 2) as i32
}

fn drop_column(lcd: &mut Screen, x: usize, col: usize, old: &Wave, next: &Wave, t: usize) {
    // Pack survivors against the bottom, retaining their original Y positions.
    // New portraits enter just above the glass and accelerate with the old ones.
    let mut starts = [0; 3];
    let mut missing = 3;
    for y in (0..3).rev() {
        if !old.hit(col, y) {
            missing -= 1;
            starts[missing] = top(y);
        }
    }
    for y in 0..missing {
        starts[y] = top(y) - (missing * PITCH) as i32;
    }
    for (y, start) in starts.into_iter().enumerate() {
        let fall = (top(y) - start) * (t * t) as i32 / (DROP * DROP) as i32;
        portrait(lcd, x, start + fall, next.grid[y][col]);
    }
}
