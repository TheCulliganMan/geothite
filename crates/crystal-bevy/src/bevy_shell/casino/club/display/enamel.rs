//! Brass marquee, ribbons and cloisonné badges at the prize desk.
use super::{
    BLACK, BLUE, BRASS, CREAM, GOLD, INK, Ink, LAMPS, MINT, MUTED, PINK, Screen, VIOLET, WHITE,
};

pub(super) fn marquee(lcd: &mut Screen, accent: Ink, step: usize, page: usize) {
    lcd.rect(0, 0, 160, 144, BLACK);
    lcd.rect(0, 19, 160, 100, INK);
    lcd.rect(0, 19, 160, 12, BLUE);
    lcd.rect(0, 31, 160, 1, VIOLET);
    lcd.rect(0, 0, 160, 18, VIOLET);
    lcd.rect(0, 0, 160, 1, accent);
    for row in 0..15 {
        let cut = row.min(14 - row).min(4);
        lcd.rect(24 - cut, 1 + row, 112 + cut * 2, 1, BLUE);
        lcd.rect(28 - cut, 1 + row, 104 + cut * 2, 1, BLACK);
    }
    for i in 0..5 {
        let x = 51 + i * 12;
        lcd.rect(x, 15, 10, 3, BLACK);
        lcd.rect(x + 1, 16, 8, 1, LAMPS[i]);
        if page == i {
            lcd.rect(x + 1, 15, 8, 3, accent);
            lcd.rect(x + 2, 15, 6, 1, WHITE);
        }
    }
    for side in [false, true] {
        let reflect = |x: usize| if side { 159 - x } else { x };
        for row in 0usize..9 {
            let x = 6 + row.abs_diff(4);
            for dx in 0..3 {
                let color = if dx == 0 { CREAM } else { accent };
                lcd.rect(reflect(x + dx), 4 + row, 1, 1, color);
            }
        }
        for i in 0..6 {
            let color = if (i + step).is_multiple_of(3) {
                WHITE
            } else {
                accent
            };
            let x = reflect(1 + (i % 2) * 15);
            lcd.rect(x, 2 + (i / 2) * 5, 2, 2, color);
        }
        for i in 0..7 {
            let lit = (i + step).is_multiple_of(4);
            lcd.rect(reflect(2 + i * 6), 15, 2, 1, if lit { WHITE } else { INK });
        }
    }
}

pub(super) fn brackets(lcd: &mut Screen, x: usize, y: usize, color: Ink, step: usize) {
    for side in [x - 14, x + 14] {
        let start = if side < x { side } else { side - 5 };
        for edge in [y - 11, y + 10] {
            let ink = if step % 5 == 1 { WHITE } else { color };
            lcd.rect(start, edge, 7, 2, ink);
            lcd.rect(side, if edge < y { edge } else { edge - 4 }, 2, 6, ink);
        }
    }
}

pub(super) fn cup(lcd: &mut Screen, x: usize, y: usize, rim: Ink, step: usize) {
    for left in [x - 10, x + 5] {
        lcd.rect(left, y - 6, 6, 6, rim);
        lcd.rect(left + 1, y - 5, 4, 4, INK);
        lcd.rect(left + 2, y, 5, 1, BRASS);
    }
    for (row, r) in [6, 6, 5, 5, 5, 5, 5, 4, 3, 2, 1, 1, 1, 2, 4]
        .into_iter()
        .enumerate()
    {
        let top = y + row - 8;
        lcd.rect(x - r, top, r * 2 + 1, 1, rim);
        lcd.rect(x + r, top, 1, 1, BRASS);
        lcd.rect(x - r + 1, top, 1, 1, CREAM);
    }
    lcd.rect(x - 5, y + 7, 11, 1, BRASS);
    lcd.rect(x - 6, y + 8, 13, 2, VIOLET);
    lcd.rect(x - 3, y + 8, 7, 1, rim);
    lcd.rect(x - 5, y - 8, 11, 1, WHITE);
    lcd.rect(x, y - 6, 1, 5, WHITE);
    lcd.rect(x - 1, y - 4, 3, 1, WHITE);
    let right = if step / 3 % 2 == 0 { x + 9 } else { x - 10 };
    let light = if step % 3 == 1 { rim } else { WHITE };
    lcd.rect(right - 2, y - 9, 5, 1, light);
    lcd.rect(right, y - 11, 1, 5, light);
}

pub(super) fn medal(lcd: &mut Screen, x: usize, y: usize, i: usize, lit: bool) {
    // Sunrise, four corners, bell, cascade, crown, two peaks, book, trophy.
    const CRESTS: [[u8; 7]; 8] = [
        [8, 42, 28, 62, 127, 0, 62],
        [99, 99, 0, 8, 0, 99, 99],
        [8, 28, 62, 62, 62, 127, 8],
        [42, 42, 42, 0, 42, 28, 8],
        [8, 73, 107, 127, 62, 0, 62],
        [0, 34, 119, 85, 127, 127, 0],
        [0, 119, 85, 85, 119, 8, 0],
        [62, 127, 93, 62, 8, 8, 62],
    ];
    let (rim, face, ribbon, gloss) = if lit {
        (GOLD, [108, 44, 71], LAMPS[i % 5], WHITE)
    } else {
        (VIOLET, BLACK, BLUE, MUTED)
    };
    for t in 0..4 {
        for left in [x - 6 - t, x + 2 + t] {
            lcd.rect(left, y + 6 + t, 5, 1, ribbon);
        }
    }
    for row in 0usize..17 {
        let r = 8 - row.abs_diff(8).saturating_sub(4);
        lcd.rect(x - r, y + row - 8, 2 * r + 1, 1, rim);
        if (2..15).contains(&row) {
            lcd.rect(x - r + 2, y + row - 8, 2 * r - 3, 1, face);
        }
        if row < 8 {
            lcd.rect(x - r, y + row - 8, 1, 1, gloss);
        }
    }
    for (v, row) in CRESTS[i].into_iter().enumerate() {
        for u in 0..7 {
            if row & (64 >> u) != 0 {
                lcd.rect(x + u - 3, y + v - 3, 1, 1, gloss);
            }
        }
    }
}

pub(super) fn item(lcd: &mut Screen, x: usize, y: usize, i: usize) {
    match i {
        0 => {
            for (dx, dy) in [(4, 4), (4, 10), (10, 4), (10, 10), (7, 7)] {
                for (row, r) in [0, 1, 2, 3, 2, 1, 0].into_iter().enumerate() {
                    let x = x + dx - 7;
                    let y = y + dy + row - 10;
                    lcd.rect(x - r, y, 2 * r + 1, 1, GOLD);
                    lcd.rect(x - r, y, r + 1, 1, CREAM);
                    lcd.rect(x + r, y, 1, 1, BRASS);
                }
            }
        }
        1 => {
            lcd.rect(x - 1, y - 8, 2, 3, BRASS);
            lcd.rect(x + 1, y - 8, 4, 2, MINT);
            lcd.rect(x - 6, y - 5, 12, 4, PINK);
            lcd.rect(x - 3, y - 1, 6, 6, CREAM);
            lcd.rect(x + 2, y, 1, 1, BRASS);
            lcd.rect(x - 1, y + 2, 1, 1, BRASS);
            lcd.rect(x - 5, y + 4, 10, 3, PINK);
            lcd.rect(x - 4, y + 6, 8, 1, BRASS);
            lcd.rect(x - 4, y - 4, 2, 1, WHITE);
        }
        _ => {
            for (v, r) in [1, 2, 3, 4, 4, 5, 5, 6, 6, 6, 6, 6, 5, 4, 2]
                .into_iter()
                .enumerate()
            {
                lcd.rect(x - r, y + v - 7, 2 * r + 1, 1, CREAM);
                lcd.rect(x + r, y + v - 7, 1, 1, GOLD);
            }
            lcd.rect(x - 3, y - 4, 2, 3, WHITE);
            lcd.rect(x + 2, y - 2, 3, 3, PINK);
            lcd.rect(x - 4, y + 1, 3, 3, PINK);
            lcd.rect(x + 1, y + 4, 2, 2, PINK);
        }
    }
}
