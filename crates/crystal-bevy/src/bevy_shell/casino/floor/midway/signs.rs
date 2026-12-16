//! Backlit illustrations on the cabinet selectors.
use super::super::super::portraits::CAST;
use super::{BLUE, CREAM, Cabinet, GOLD, INK, MINT, NEON, NIGHT, PINK, SKY, Screen};

pub(super) fn paint(lcd: &mut Screen, x: usize, y: usize, game: Cabinet, phase: usize) {
    let sky = match game {
        Cabinet::LoobitLock => [[133, 54, 96], [224, 79, 76], [251, 144, 77], GOLD],
        Cabinet::PartyRush => [[89, 167, 221], [175, 224, 252], [227, 249, 255], [159, 208, 238]],
        Cabinet::Pinball => [[16, 34, 86], [28, 84, 137], [26, 142, 159], [60, 210, 188]],
        Cabinet::Pachinko => [[33, 31, 91], [67, 49, 135], [116, 73, 159], [238, 123, 130]],
        _ => unreachable!("only Midway games have marquee illustrations"),
    };
    for (i, ink) in sky.into_iter().enumerate() {
        lcd.rect(x + 5, y + 3 + i * 4, 59, 4, ink);
    }
    let cx = x + 34;
    match game {
        Cabinet::LoobitLock => drums(lcd, cx, y),
        Cabinet::PartyRush => {
            let top = y as i32 + 3;
            for (u, index) in [(cx - 19, 1), (cx, 0), (cx + 19, 2)] {
                CAST[index].paint(lcd, u + 1, top, top..top + 16);
            }
            return;
        }
        Cabinet::Pinball => flippers(lcd, cx, y, phase),
        Cabinet::Pachinko => bells(lcd, cx, y, phase),
        _ => unreachable!(),
    }
    for (dx, dy) in [(9, 7), (59, 12)] {
        let color = if phase % 4 < 2 { CREAM } else { GOLD };
        lcd.rect(x + dx - 1, y + dy, 3, 1, color);
        lcd.rect(x + dx, y + dy - 2, 1, 5, color);
        lcd.rect(x + dx, y + dy, 1, 1, [255; 3]);
    }
}

fn drums(lcd: &mut Screen, cx: usize, y: usize) {
    const LOOBIT: [&str; 13] = [
        ".....#.....",
        "...##b##...",
        "..#bhbbb#..",
        ".#bbbbbbb#.",
        ".#wwwowww#.",
        ".#w#ooo#w#.",
        ".#ooobooo#.",
        "#boww#ooo*#",
        "#bowwoooo*#",
        ".#oooooo*#.",
        "..#*****#..",
        "..#b###b#..",
        "..##...##..",
    ];
    lcd.rect(cx - 22, y + 2, 45, 17, [97, 37, 44]);
    for left in [cx - 21, cx - 6, cx + 9] {
        lcd.rect(left, y + 2, 13, 17, GOLD);
        lcd.rect(left, y + 3, 13, 15, [255, 193, 127]);
        lcd.rect(left, y + 5, 13, 11, [255, 253, 224]);
        for (row, line) in LOOBIT.iter().enumerate() {
            for (col, pixel) in line.bytes().enumerate() {
                let ink = match pixel {
                    b'#' => [15, 21, 50],
                    b'b' => [43, 81, 135],
                    b'w' => [255; 3],
                    b'h' => [115, 163, 206],
                    b'o' => [153, 223, 249],
                    b'*' => [54, 171, 202],
                    _ => continue,
                };
                lcd.rect(left + 1 + col, y + 4 + row, 1, 1, ink);
            }
        }
    }
}

fn flippers(lcd: &mut Screen, cx: usize, y: usize, phase: usize) {
    for i in 0..57 {
        let h = 3 + (i + phase / 2).abs_diff(9) % 19 / 3;
        let x = cx + i - 28;
        lcd.rect(x, y + h, 1, 2, [34, 170, 167]);
        lcd.rect(x, y + h + 2, 1, 1, MINT);
        let peak = 5 + (i * 5 % 13) / 2;
        lcd.rect(x, y + 19 - peak, 1, peak, [24, 56, 97]);
        lcd.rect(x, y + 15, 1, 4, NIGHT);
    }
    for (x, ink) in [(cx - 14, PINK), (cx, GOLD), (cx + 14, NEON)] {
        for (i, r) in [2, 3, 4, 4, 4, 4, 4, 3, 2].into_iter().enumerate() {
            lcd.rect(x - r, y + 3 + i, r * 2 + 1, 1, INK);
            if i > 0 && i < 8 {
                lcd.rect(x + 1 - r, y + 3 + i, r * 2 - 1, 1, ink);
            }
        }
        lcd.rect(x - 2, y + 6, 5, 3, NIGHT);
        lcd.rect(x - 1, y + 5, 3, 5, NIGHT);
        lcd.rect(x - 1, y + 7, 3, 1, CREAM);
        lcd.rect(x, y + 6, 1, 3, CREAM);
    }
    for i in 0..14 {
        let v = y + 11 + i / 3;
        for (u, body, accent) in [(cx - 19 + i, PINK, NEON), (cx + 19 - i, BLUE, SKY)] {
            lcd.rect(u, v - 1, 1, 5, NIGHT);
            lcd.rect(u, v, 1, 3, body);
            lcd.rect(u, v, 1, 1, accent);
        }
    }
    for x in [cx - 20, cx + 20] {
        lcd.rect(x - 1, y + 10, 3, 5, INK);
        lcd.rect(x - 2, y + 11, 5, 3, INK);
        lcd.rect(x - 1, y + 11, 3, 3, CREAM);
        lcd.rect(x, y + 12, 1, 1, BLUE);
    }
    lcd.rect(cx - 2, y + 14, 6, 4, BLUE);
    lcd.rect(cx - 1, y + 13, 4, 6, BLUE);
    lcd.rect(cx - 2, y + 14, 5, 3, SKY);
    lcd.rect(cx - 1, y + 13, 3, 5, SKY);
    lcd.rect(cx - 1, y + 14, 2, 2, [255; 3]);
}

fn bells(lcd: &mut Screen, cx: usize, y: usize, phase: usize) {
    for row in 0..4 {
        for col in 0..9 {
            let x = cx + col * 6 + 3 * (row % 2) - 25;
            let v = y + 4 + row * 4;
            lcd.rect(x, v, 2, 3, NIGHT);
            lcd.rect(x, v, 2, 2, SKY);
            lcd.rect(x, v, 1, 1, CREAM);
        }
    }
    for (i, u) in [cx - 16, cx, cx + 16].into_iter().enumerate() {
        let top = y + if i == 1 { 5 } else { 3 };
        for (row, r) in [1, 1, 3, 4, 4, 4, 4, 5, 6, 6, 6, 1, 0].into_iter().enumerate() {
            lcd.rect(u - r, top + row, r * 2 + 1, 1, INK);
            if r > 1 && row != 10 {
                lcd.rect(u + 1 - r, top + row, r * 2 - 1, 1, [207, 80, 39]);
                lcd.rect(u + 1 - r, top + row, r + 1, 1, GOLD);
                lcd.rect(u + 2 - r, top + row, 1, 1, CREAM);
            }
        }
        lcd.rect(u - 4, top + 8, 9, 1, CREAM);
        lcd.rect(u, top + 11, 1, 1, GOLD);
    }
    let u = if phase % 8 < 4 { cx - 8 } else { cx + 8 };
    let v = y + 4 + phase % 4 * 3;
    lcd.rect(u - 1, v, 3, 5, INK);
    lcd.rect(u - 2, v + 1, 5, 3, INK);
    lcd.rect(u - 1, v + 1, 3, 3, PINK);
    lcd.rect(u - 1, v + 1, 2, 1, CREAM);
}
