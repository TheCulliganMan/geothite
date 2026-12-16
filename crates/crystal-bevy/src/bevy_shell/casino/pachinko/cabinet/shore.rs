//! Moonlit North Shore on the recessed glass behind the pegs.

use super::{BLACK, COPPER, CREAM, GOLD, Ink, Screen, WHITE};

const PINE: Ink = [14, 24, 53];
const BASALT: Ink = [40, 40, 81];
const FOAM: Ink = [90, 163, 187];

pub(super) fn paint(lcd: &mut Screen, time: usize) {
    let mut top = 16;
    let mut sky = [12, 19, 60];
    for (bottom, next) in [
        (33, [39, 49, 113]),
        (49, [117, 70, 153]),
        (59, [214, 97, 140]),
        (68, [255, 176, 118]),
    ] {
        for y in top..bottom {
            lcd.rect(6, y, 109, 1, mix(sky, next, (y - top) * 255 / (bottom - top)));
        }
        top = bottom;
        sky = next;
    }
    aurora(lcd, time);
    for (x, y) in [
        (8, 20), (17, 23), (24, 18), (30, 26), (39, 22), (49, 28), (76, 24),
        (85, 19), (110, 21), (109, 38), (68, 48), (28, 44), (32, 39), (41, 46),
        (70, 31), (87, 41), (19, 39), (75, 18), (86, 33), (50, 19),
    ] {
        lcd.rect(x, y, 1, 1, CREAM);
    }
    for (x, y) in [(21, 26), (44, 19), (77, 30), (105, 42)] {
        lcd.rect(x - 1, y, 3, 1, [119, 202, 242]);
        lcd.rect(x, y - 1, 1, 3, [119, 202, 242]);
        lcd.rect(x, y, 1, 1, WHITE);
    }
    moon(lcd);
    for (x, y, length) in [
        (31, 45, 8), (26, 46, 15), (43, 46, 4), (70, 42, 14), (75, 41, 6),
        (82, 40, 15), (94, 39, 13), (101, 38, 10), (30, 56, 21), (45, 55, 9),
        (65, 53, 14), (80, 54, 11),
    ] {
        lcd.rect(x, y, length, 1, [142, 87, 160]);
        lcd.rect(x + length / 3, y, length / 3, 1, [224, 134, 177]);
    }
    headlands(lcd);
    lake(lcd, time);
    lighthouse(lcd, time);
}

fn mix(base: Ink, light: Ink, strength: usize) -> Ink {
    std::array::from_fn(|i| {
        ((usize::from(base[i]) * (255 - strength) + usize::from(light[i]) * strength) / 255) as u8
    })
}

// Transparent light on the glass lets the sky show through.
fn tint(lcd: &mut Screen, x: usize, y: usize, ink: Ink, strength: usize) {
    let start = (160 * y + x) * 4;
    let base = std::array::from_fn(|i| lcd.pixels[start + i]);
    lcd.rect(x, y, 1, 1, mix(base, ink, strength));
}

fn aurora(lcd: &mut Screen, time: usize) {
    // The two folds travel at different speeds. Veins of light fade upward.
    for x in 6usize..115 {
        let phase = (x as f32 + time as f32 * 0.09) * 0.104;
        let crest = (29. + 5. * phase.sin() - 2. * (phase * 2.2).sin()) as usize;
        let drift = (30. + 7. * (phase * 0.73 + 1.1).sin()) as usize;
        for (bottom, color, intensity) in [
            (drift, [154, 105, 255], 131),
            (crest, [44, 244, 211], 197),
        ] {
            let height = 9 + (x * 11 % 7);
            for row in 0..height.min(bottom - 15) {
                let fade = (height - row) * (height - row) * intensity / (height * height);
                tint(lcd, x, bottom - row, color, fade);
            }
            tint(lcd, x, bottom + 1, color, intensity / 3);
        }
    }
}

fn moon(lcd: &mut Screen) {
    // A bright crescent and blue earthshine soften into the same halo.
    for x in 85usize..113 {
        for y in 16usize..44 {
            let r2 = x.abs_diff(99).pow(2) + y.abs_diff(30).pow(2);
            if r2 <= 196 {
                tint(lcd, x, y, [255, 191, 154], (196 - r2) * 2 / 3);
            }
            if r2 <= 66 {
                let shade = x.abs_diff(103).pow(2) + y.abs_diff(27).pow(2);
                let ink = match (r2, shade) {
                    (_, 0..=53) => [98, 91, 160],
                    (_, 54..=64) => [234, 156, 155],
                    (58.., _) => [255, 199, 136],
                    (_, _) => CREAM,
                };
                lcd.rect(x, y, 1, 1, ink);
            }
        }
    }
    for (x, y, width) in [(94, 33, 2), (97, 35, 3), (95, 30, 1), (101, 36, 2)] {
        lcd.rect(x, y, width, 1, [255, 220, 166]);
    }
}

fn headlands(lcd: &mut Screen) {
    for x in 6usize..115 {
        let rough = (x / 3 + x / 8) % 3;
        let far = 57 + x.abs_diff(84).min(x.abs_diff(34)).min(14) / 2 + rough;
        lcd.rect(x, far, 1, 70 - far, [103, 66, 130]);
        lcd.rect(x, far, 1, 1, [174, 100, 148]);
        let near = 66 + rough - x.abs_diff(61) / 5;
        lcd.rect(x, near, 1, 70 - near, [53, 53, 103]);
        let coast = 69 - x.abs_diff(60) / 10;
        lcd.rect(x, coast, 1, 70 - coast, BASALT);
    }
    for (x, h) in [
        (31, 12), (39, 8), (43, 6), (49, 4), (75, 5), (81, 7), (85, 9),
        (90, 16), (94, 11), (100, 13), (105, 18), (111, 26),
    ] {
        pine(lcd, x, 70, h);
    }
    lcd.rect(79, 69, 36, 1, PINE);
    lcd.rect(88, 70, 27, 1, PINE);
}

fn pine(lcd: &mut Screen, x: usize, base: usize, height: usize) {
    lcd.rect(x, base - height, 1, height, PINE);
    for row in 2..height - 1 {
        let half = (1 + row / 5 - usize::from(row % 4 == 0)).min(4);
        let y = base - height + row;
        lcd.rect(x - half, y, half * 2 + 1, 1, PINE);
        if half > 1 && row % 4 == 2 {
            lcd.rect(x - half, y, 2, 1, [46, 68, 107]);
        }
    }
}

fn lake(lcd: &mut Screen, time: usize) {
    for y in 70usize..99 {
        let depth = y - 70;
        let water = mix([62, 102, 157], [14, 32, 72], depth.min(21) * 12);
        lcd.rect(6, y, 109, 1, water);
        for wave in 0..6 {
            let offset = (y * 17 + wave * 19 + time / (5 + wave % 3)) % 99;
            let ink = match (wave + y) % 3 {
                0 => [52, 126, 161],
                1 => [33, 66, 115],
                _ => [27, 47, 92],
            };
            lcd.rect(6 + offset, y, 3 + (wave * y) % 7, 1, ink);
        }
        // Broken ribbons of light under the lantern, sunset and moon.
        for (center, color) in [(17, [255, 154, 77]), (57, [235, 126, 181]), (98, CREAM)] {
            let phase = time / 6 + center + y * 11;
            let x = center + phase % 7 - 3;
            let half = 2 + (phase * 7 % 5) + depth / 12;
            let glow = mix(water, color, 130 - depth * 3);
            lcd.rect(x - half, y, 2 * half + 1, 1, glow);
            if phase % 3 != 1 {
                lcd.rect(x - half / 2, y, half, 1, mix(glow, color, 170 - depth * 4));
            }
        }
    }
    lcd.rect(32, 70, 47, 1, [206, 126, 174]);
    lcd.rect(81, 70, 34, 1, PINE);
    lcd.rect(95, 71, 20, 1, BASALT);
    for (x, y, width) in [(43, 77, 6), (48, 80, 4), (89, 78, 8), (103, 81, 3), (99, 90, 6)] {
        lcd.rect(x, y, width, 1, FOAM);
    }
}

fn lighthouse(lcd: &mut Screen, time: usize) {
    // A flared sweeping beam and a hot core at the lantern.
    let sweep = (time / 2) % 84;
    let length = 54 + sweep.min(84 - sweep);
    for dx in 0..length {
        let spread = 2 + dx / 9;
        let axis = 34 - dx / 18;
        for row in 0..=2 * spread {
            let edge = 1 + spread - row.abs_diff(spread);
            let strength = 220 * (length - dx) * edge / length / (spread + 1);
            tint(lcd, 16 + dx, axis + row - spread, [255, 220, 117], strength);
        }
    }
    for (x, top, width) in [(6, 57, 13), (19, 60, 4), (23, 64, 6), (29, 68, 4), (33, 73, 3)] {
        lcd.rect(x, top, width, 80 - top, PINE);
        lcd.rect(x, top, width, 2, [120, 66, 97]);
        lcd.rect(x + width - 2, top + 1, 2, 78 - top, [57, 53, 94]);
        lcd.rect(x + width - 1, top + 1, 1, 3, [188, 98, 96]);
        lcd.rect(x, top + 3, 1, 76 - top, BASALT);
    }
    for (x, y, width) in [(6, 80, 13), (23, 80, 15), (18, 82, 10), (32, 81, 8)] {
        lcd.rect(x, y, width, 1, FOAM);
    }
    pine(lcd, 26, 65, 10);
    pine(lcd, 31, 69, 15);

    // Ochre masonry with a slate foundation, lit windows and an iron balcony.
    for y in 39..57 {
        let taper = (y - 39) / 7;
        lcd.rect(10 - taper, y, 6 + taper * 2, 1, [145, 79, 78]);
        lcd.rect(10 - taper, y, 4 + taper, 1, [227, 148, 85]);
        lcd.rect(10 - taper, y, 1, 1, [255, 216, 143]);
        lcd.rect(15 + taper, y, 1, 1, [77, 46, 73]);
    }
    for y in [41, 47, 53] {
        lcd.rect(11, y, 2, 3, BLACK);
        lcd.rect(11, y + 1, 1, 2, GOLD);
        lcd.rect(10, y + 3, 4, 1, COPPER);
    }
    lcd.rect(8, 57, 10, 1, [94, 52, 68]);
    lcd.rect(13, 24, 1, 5, BLACK);
    lcd.rect(13, 24, 1, 1, GOLD);
    for row in 0..5 {
        lcd.rect(13 - row, 27 + row, 1 + row * 2, 1, [182, 50, 67]);
        lcd.rect(13 - row, 27 + row, 1 + row, 1, [248, 94, 64]);
        lcd.rect(13 - row, 27 + row, 1, 1, GOLD);
    }
    lcd.rect(8, 31, 11, 1, BLACK);
    lcd.rect(9, 32, 9, 5, BLACK);
    lcd.rect(10, 32, 7, 5, GOLD);
    lcd.rect(11, 32, 1, 5, COPPER);
    lcd.rect(13, 33, 4, 3, CREAM);
    lcd.rect(14, 34, 6, 1, WHITE);
    lcd.rect(7, 36, 13, 1, BLACK);
    lcd.rect(7, 38, 13, 1, BLACK);
    for x in [7, 9, 12, 15, 17, 19] {
        lcd.rect(x, 37, 1, 1, BLACK);
    }
    lcd.rect(9, 39, 8, 1, [79, 46, 64]);
}
