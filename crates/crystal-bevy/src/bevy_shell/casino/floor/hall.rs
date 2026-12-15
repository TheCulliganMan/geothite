//! The Starlight skyline and Aurora lakeshore above the gaming tables.
use super::{CREAM, GOLD, INK, Ink, MINT, RUBY, Screen, center};

const BRASS: Ink = [203, 120, 62];
const WINE: Ink = [104, 29, 60];
const TEAL: Ink = [24, 87, 100];
const CYAN: Ink = [53, 168, 184];

pub(super) fn room(lcd: &mut Screen, aurora: bool, phase: usize, title: &str) {
    let (dark, light, trim, gleam) = if aurora {
        ([30, 42, 78], [41, 65, 95], CYAN, MINT)
    } else {
        ([80, 22, 50], WINE, BRASS, GOLD)
    };
    lcd.rect(0, 0, 160, 144, dark);
    if aurora {
        lake(lcd, phase);
    } else {
        city(lcd);
    }
    // Diamond carpet, brass rails down the two outside aisles and the
    // center runner. Keep the light pattern anchored while the cursor moves.
    for row in 0..19 {
        let y = 34 + row * 4;
        for x in (4 + 4 * (row % 2)..157).step_by(8) {
            lcd.rect(x - 2, y, 5, 1, light);
            lcd.rect(x - 1, y - 1, 3, 3, light);
            lcd.rect(x, y - 2, 1, 5, light);
            lcd.rect(x, y, 1, 1, dark);
        }
    }
    for x in [2, 79, 156] {
        lcd.rect(x, 31, 2, 77, INK);
        for y in (33..107).step_by(9) {
            lcd.rect(x, y, 2, 5, trim);
            lcd.rect(x - 1, y + 2, 4, 1, trim);
            lcd.rect(x, y + 1, 1, 2, gleam);
        }
    }
    lcd.rect(0, 29, 160, 4, INK);
    lcd.rect(0, 30, 160, 1, trim);
    for x in (1..160).step_by(6) {
        lcd.rect(x, 30, 2, 1, gleam);
    }
    let left = if aurora { 33 } else { 24 };
    let width = 160 - 2 * left;
    for side in [left - 8, left + width] {
        for i in 0..3 {
            let x = if side < left { side + 2 * i } else { side };
            lcd.rect(x, 9 + 4 * i, 8 - 2 * i, 3, INK);
            lcd.rect(x, 9 + 4 * i, 8 - 2 * i, 2, trim);
            lcd.rect(x, 9 + 4 * i, 7 - 2 * i, 1, gleam);
        }
    }
    let sign = if aurora { TEAL } else { RUBY };
    for (margin, top, ink) in [
        (5, 2, trim),
        (2, 4, gleam),
        (0, 7, trim),
        (1, 8, sign),
        (4, 6, sign),
        (5, 8, INK),
    ] {
        lcd.rect(left + margin, top, width - 2 * margin, 30 - 2 * top, ink);
    }
    for x in (left + 6..left + width - 4).step_by(5) {
        let on = (x / 5 + phase).is_multiple_of(3);
        for y in [5, 23] {
            lcd.rect(x, y, 2, 2, if on { CREAM } else { gleam });
        }
    }
    center(lcd, 12, title, sign);
    center(lcd, 11, title, CREAM);
    for x in [left + 2, 157 - left] {
        lcd.rect(x, 11, 1, 8, gleam);
        lcd.rect(x - 1, 14, 3, 2, CREAM);
    }
}

fn city(lcd: &mut Screen) {
    for (y, ink) in [
        [42, 31, 81],
        [84, 39, 97],
        [139, 55, 105],
        [218, 85, 100],
        [250, 142, 94],
    ]
    .into_iter()
    .enumerate()
    {
        lcd.rect(0, 6 * y, 160, 6, ink);
    }
    for (x, y) in [
        (1, 7),
        (8, 3),
        (19, 2),
        (29, 1),
        (135, 2),
        (149, 5),
        (156, 1),
    ] {
        lcd.rect(x, y, 1, 1, CREAM);
    }
    for (x, top, w) in [
        (0, 13, 5),
        (5, 8, 7),
        (12, 19, 5),
        (17, 12, 8),
        (135, 16, 6),
        (141, 8, 8),
        (149, 16, 6),
        (155, 10, 5),
    ] {
        lcd.rect(x, top, w, 29 - top, INK);
        lcd.rect(x + 1, top - 2, w - 2, 2, WINE);
        lcd.rect(x + w / 2, top - 5, 1, 3, INK);
        lcd.rect(x + w / 2, top - 5, 1, 1, GOLD);
        for v in (top + 1..28).step_by(3) {
            for u in (x + 1..x + w - 1).step_by(2) {
                lcd.rect(
                    u,
                    v,
                    1,
                    2,
                    [GOLD, BRASS, WINE, RUBY, CREAM][(u * v + x) % 5],
                );
            }
        }
    }
}

fn lake(lcd: &mut Screen, phase: usize) {
    lcd.rect(0, 0, 160, 30, [40, 33, 83]);
    for x in 0..160 {
        let wave = (x + phase) as f32 / 11.0;
        let y = (9.0 + wave.sin() * 4.0 + (wave * 2.0).sin() * 2.0) as usize;
        lcd.rect(x, y - 2, 1, 22 - y, [48, 74, 122]);
        lcd.rect(x, y, 1, 4 + x % 3, [32, 127, 140]);
        lcd.rect(x, y + 2, 1, 2, CYAN);
        if x % 4 != 0 {
            lcd.rect(x, y + 3, 1, 1, MINT);
        }
        if (x * 7) % 19 == 1 {
            lcd.rect(x, (y - 2) / 2, 1, 1, CREAM);
        }
    }
    lcd.rect(0, 21, 160, 8, TEAL);
    for row in 0..4 {
        lcd.rect(142 - row, 22 + row * 2, 6 + row, 1, CYAN);
        lcd.rect(144 + row % 2, 22 + row * 2, 2, 1, MINT);
    }
    for (y, edge) in [3, 1, 1, 0, 0, 0, 0, 0, 1, 1, 3].into_iter().enumerate() {
        lcd.rect(140 + edge, y + 3, 11 - 2 * edge, 1, CREAM);
    }
    for (x, h) in [
        (3, 10),
        (9, 17),
        (16, 12),
        (23, 9),
        (131, 12),
        (137, 8),
        (150, 9),
        (156, 16),
    ] {
        for k in 0..h {
            let r = (k / 4 + usize::from(k % 4 == 3)).min(3);
            lcd.rect(x - r, 24 - h + k, 2 * r + 1, 1, INK);
        }
        lcd.rect(x - 2, 25, 5, 1, INK);
    }
}
