//! Painted glass beneath the pinball hardware. Each table uses the same
//! replay clock as the flippers and lamps.

use super::super::field::Layout;
use super::{Ink, Screen, blend, disk, line, pixel, star};

const SHADE: Ink = [15, 13, 36];
const AMBER: Ink = [255, 177, 67];

pub(super) fn paint(lcd: &mut Screen, layout: Layout, time: usize, active: bool) {
    match layout {
        Layout::Foundry => foundry(lcd, time, active),
        Layout::Garden => garden(lcd, time, active),
        Layout::Rapids => rapids(lcd, time, active),
        Layout::Forge => forge(lcd, time, active),
        Layout::Lake => unreachable!("the lake has its own aurora"),
    }
    lcd.rect(111, 36, 13, 96, SHADE);
}

fn wash(lcd: &mut Screen, top: usize, bottom: usize, from: Ink, to: Ink) {
    for y in top..bottom {
        let color = blend(from, to, 16 * (y - top) / (bottom - top));
        lcd.rect(0, y, 124, 1, color);
    }
}

fn foundry(lcd: &mut Screen, time: usize, active: bool) {
    wash(lcd, 0, 29, [42, 27, 83], [184, 71, 113]);
    wash(lcd, 29, 58, [184, 71, 113], [255, 152, 75]);
    wash(lcd, 58, 132, [119, 52, 74], SHADE);
    for (x, y, w) in [(9, 25, 23), (18, 24, 16), (52, 13, 21), (84, 31, 25), (59, 41, 18)] {
        lcd.rect(x, y, w, 1, [239, 118, 116]);
    }
    disk(lcd, (62, 33), 12, [239, 109, 83]);
    disk(lcd, (62, 33), 10, AMBER);
    for y in [34, 38, 41] {
        lcd.rect(50, y, 24, 1, [238, 114, 90]);
    }
    // A distant refinery in silhouette behind the lakefront mill.
    for i in 0..24 {
        let x = i * 5;
        let top = 48 + (i * 19) % 9;
        lcd.rect(x, top, 6, 63 - top, [119, 49, 77]);
        lcd.rect(x, top - i % 5, 2, 6, [119, 49, 77]);
    }
    for (x, top) in [(13, 32), (38, 22), (48, 28), (85, 19), (98, 28)] {
        for i in 0..6 {
            let age = ((time / 6 + 5 * i) % 30) as i32;
            let p = (x + age / 2, top - 2 - age / 3);
            let smoke = blend([67, 33, 68], [118, 66, 119], age as usize / 2);
            disk(lcd, p, 2 + age / 9, smoke);
            disk(lcd, (p.0, p.1 + 1), 1 + age / 11, [77, 40, 80]);
        }
        let (x, y) = (x as usize, top as usize);
        lcd.rect(x - 2, y, 5, 64 - y, SHADE);
        lcd.rect(x - 1, y, 2, 63 - y, [100, 43, 65]);
        lcd.rect(x + 2, y, 1, 60 - y, [209, 88, 61]);
        for dy in [0, 6, 13] {
            lcd.rect(x - 3, y + dy, 7, 2, SHADE);
            lcd.rect(x - 2, y + dy, 5, 1, [214, 83, 67]);
        }
        lcd.rect(x, y, 1, 1, AMBER);
    }
    for (x, y) in [(3, 51), (25, 57), (47, 53), (69, 51), (91, 54)] {
        lcd.rect(x, y, 22, 82 - y, [57, 28, 60]);
        for j in 0..22 {
            let rise = 1 + j / 2;
            lcd.rect(x + j, y - rise, 1, rise, SHADE);
            lcd.rect(x + j, y - rise, 1, 1, [178, 61, 56]);
        }
        for i in 0..5 {
            let glow = if (i + x + time / 13) % 6 == 0 { AMBER } else { [229, 85, 44] };
            lcd.rect(x + 2 + i * 4, y + 1, 2, 6, glow);
            lcd.rect(x + 2 + i * 4, y + 3, 2, 1, [128, 52, 52]);
        }
        lcd.rect(x, 64, 3, 18, SHADE);
        lcd.rect(x + 3, 66, 10, 16, SHADE);
        lcd.rect(x + 4, 68, 8, 11, [141, 47, 45]);
        lcd.rect(x + 5, 71, 6, 8, [226, 76, 28]);
        lcd.rect(x + 6, 74, 4, 5, AMBER);
    }
    // Trestle and broken reflections on the water below it.
    for i in 0..7 {
        let x = 2 + i * 16;
        for (a, b) in [(79, 89), (89, 79)] {
            line(lcd, (x, a), (x + 16, b), 0, SHADE);
        }
        lcd.rect(x as usize, 79, 2, 19, SHADE);
    }
    for y in [78, 89] {
        lcd.rect(0, y, 118, 3, SHADE);
        lcd.rect(0, y, 118, 1, [182, 73, 58]);
    }
    for i in 0..65 {
        let y = 92 + i * 19 % 37;
        let x = 8 + (i % 5) * 22 + (time / 7 + i * 3) % 7;
        lcd.rect(x, y, 2 + i % 7, 1, blend([212, 79, 57], SHADE, (y - 92) / 2));
    }
    embers(lcd, time, active, 78);
}

fn garden(lcd: &mut Screen, time: usize, active: bool) {
    wash(lcd, 0, 54, [114, 204, 189], [36, 132, 119]);
    wash(lcd, 54, 132, [36, 132, 119], [13, 37, 55]);
    for (x, w) in [(41, 8), (53, 3), (81, 14), (99, 4)] {
        for y in 0..78 {
            let color = blend([208, 233, 171], [31, 125, 113], 6 + y / 8);
            lcd.rect(x - y / 2, y, w, 1, color);
        }
    }
    // Curved stems meet the calyx just beneath each bloom.
    for (x, y, side) in [(17, 59, -1), (55, 30, 1), (95, 65, 1), (47, 98, -1)] {
        for j in 0..=132 - y {
            let dx = side * (j / 5 + j * j / 580);
            let u = x + dx;
            if (2..110).contains(&u) && y + j < 132 {
                lcd.rect(u as usize - 1, (y + j) as usize, 3, 1, [8, 70, 68]);
                pixel(lcd, (u - 1, y + j), [111, 183, 83]);
            }
        }
    }
    for (x, length) in [(9, 44), (19, 31), (32, 22), (72, 35), (93, 28), (104, 55)] {
        for y in 0..length {
            let u = x + ((y + x) % 20 - 10i32).abs() / 3;
            pixel(lcd, (u, y), [13, 81, 78]);
            if y % 7 != 0 {
                continue;
            }
            for side in [-1, 1] {
                for k in 0..8 {
                    let r = [0, 1, 2, 2, 3, 2, 1, 0][k as usize];
                    let point = (u + k * side, y + 1 + k / 2);
                    disk(lcd, point, r, [14, 91, 74]);
                    pixel(lcd, point, [102, 174, 81]);
                    pixel(lcd, (point.0, point.1 - r), [145, 207, 111]);
                }
            }
        }
    }
    for (x, y, size) in [(17, 59, 13), (55, 30, 17), (95, 65, 14), (47, 98, 19)] {
        orchid(lcd, x, y, size);
    }
    for i in 0..17 {
        let y = (time / 5 + i * 29) % 125;
        let x = 5 + i * 37 % 90 + (y % 26).abs_diff(13) / 2;
        lcd.rect(x, y, 2, 1, [253, 151, 180]);
        lcd.rect(x, y + 1, 1, 1, [182, 56, 118]);
        if active && i % 3 == 0 {
            star(lcd, (x as i32, y as i32 + 2), 1, [215, 246, 160]);
        }
    }
}

fn orchid(lcd: &mut Screen, x: i32, y: i32, size: i32) {
    // Three narrow sepals behind the wide, scalloped butterfly petals.
    for (dx, dy, width) in [(0, -9, 3), (-7, 7, 3), (7, 7, 3), (-9, -4, 5), (9, -4, 5)] {
        let reach = size * 3 / 4;
        for j in 0..=reach {
            let p = (x + dx * j / 10, y + dy * j / 10);
            let r = (j * (reach - j)).isqrt() * width / 6;
            disk(lcd, p, r + 1, [124, 25, 93]);
        }
        for j in 0..=reach {
            let p = (x + dx * j / 10, y + dy * j / 10);
            let r = (j * (reach - j)).isqrt() * width / 6;
            let pink = blend([150, 30, 123], [255, 134, 182], (j * 16 / reach) as usize);
            disk(lcd, p, r, pink);
            pixel(lcd, (p.0, p.1 - r), [255, 181, 199]);
        }
        line(lcd, (x, y), (x + dx * reach / 14, y + dy * reach / 14), 0, [254, 94, 152]);
    }
    disk(lcd, (x, y + 3), 4, [129, 20, 93]);
    disk(lcd, (x, y + 4), 3, [224, 37, 106]);
    disk(lcd, (x, y), 3, [255, 181, 163]);
    disk(lcd, (x, y + 1), 2, [229, 93, 40]);
    star(lcd, (x, y), 2, [255, 222, 94]);
    pixel(lcd, (x, y), [255, 255, 190]);
}

fn rapids(lcd: &mut Screen, time: usize, active: bool) {
    wash(lcd, 0, 50, [13, 14, 55], [76, 77, 152]);
    wash(lcd, 50, 86, [29, 46, 89], [41, 128, 151]);
    wash(lcd, 86, 132, [18, 110, 137], [13, 24, 63]);
    for i in 0..42 {
        let x = 5 + i * 31 % 100;
        let y = 7 + i * 17 % 38;
        if (i + time / 11) % 13 == 0 {
            star(lcd, (x as i32, y as i32), 1, [165, 201, 255]);
        } else {
            lcd.rect(x, y, 1, 1, [112, 146, 221]);
        }
    }
    disk(lcd, (54, 29), 16, [67, 87, 172]);
    disk(lcd, (54, 29), 13, [98, 142, 211]);
    disk(lcd, (54, 29), 11, [179, 232, 249]);
    disk(lcd, (58, 26), 10, [44, 48, 116]);
    star(lcd, (61, 26), 2, [143, 192, 249]);
    for (x, y, width) in [(24, 33, 24), (40, 37, 19), (59, 40, 28), (81, 23, 13)] {
        lcd.rect(x, y, width, 1, [116, 136, 209]);
        lcd.rect(x + 4, y + 1, width / 2, 1, [75, 96, 173]);
    }
    // Receding basalt columns flank the three channels of the falls.
    for side in [false, true] {
        for j in 0..10 {
            let x = if side { 106 - j * 5 } else { j * 5 };
            let top = 28 + j * 3 + (j * 7 + usize::from(side)) % 8;
            lcd.rect(x, top, 6, 91 - top, [18, 24, 61]);
            lcd.rect(x + 1, top, 4, 79 - top, [36, 53, 101]);
            lcd.rect(x + 2, top, 4, 2, [84, 121, 172]);
            lcd.rect(x + 3, top + 3, 2, 7, [53, 81, 136]);
            if j < 8 {
                for dy in 0..12 {
                    let r = (dy / 4 + dy % 3 / 2).min(3);
                    lcd.rect(x + 3 - r, top + dy - 12, 1 + r * 2, 1, [12, 22, 56]);
                }
            }
        }
    }
    for (left, top, width) in [(30, 53, 12), (45, 45, 22), (70, 56, 16)] {
        for j in 0..width {
            let x = left + j;
            let y = top + (x * 31 % 5) / 2;
            let tint = blend([23, 82, 149], [74, 177, 206], 3 + (j * 17 / 3) % 12);
            lcd.rect(x, y, 1, 86 - y, tint);
            lcd.rect(x, y, 1, 2, [151, 218, 246]);
            if j % 3 != 1 {
                let fall = (time / (1 + j % 2) + j * 13) % (82 - y);
                lcd.rect(x, y + fall, 1, 5 + j % 3, [124, 213, 236]);
            }
        }
        for i in 0..width / 3 {
            let x = (left + i * 3) as i32;
            let y = 85 - ((time / 8 + i * 5) % 3) as i32;
            disk(lcd, (x, y), 4, [68, 147, 186]);
            disk(lcd, (x, y - 1), 2, [135, 207, 224]);
        }
    }
    for i in 0..78 {
        let y = 88 + (i * 17 + time / 6) % 40;
        let x = 4 + (i * 19 + y / 4) % 95;
        let water = blend([96, 195, 210], [14, 40, 82], (y - 84) / 3);
        lcd.rect(x, y, 3 + i % 8, 1, water);
        if active && i % 7 == 0 {
            star(lcd, (x as i32, y as i32), 1, [161, 235, 245]);
        }
    }
}

fn forge(lcd: &mut Screen, time: usize, active: bool) {
    wash(lcd, 0, 90, [30, 12, 41], [152, 38, 39]);
    wash(lcd, 90, 132, [122, 27, 35], [34, 11, 32]);
    // A vaulted opening with hot mortar visible between the firebricks.
    for row in 0..12 {
        for col in 0..8 {
            let x = col * 15 + row % 2 * 7;
            let y = row * 7;
            let brick = blend([32, 16, 40], [90, 33, 45], (row * 5 + col * 3) % 13);
            lcd.rect(x, y, 14.min(124 - x), 6, brick);
            lcd.rect(x + 1, y + 5, 10.min(123 - x), 1, [101, 30, 40]);
        }
    }
    for (r, tone) in [
        (37, SHADE),
        (35, [123, 41, 43]),
        (33, [70, 17, 37]),
        (30, [206, 53, 29]),
        (28, [247, 93, 33]),
        (26, [97, 17, 34]),
    ] {
        disk(lcd, (56, 48), r, tone);
        lcd.rect((56 - r) as usize, 48, (r * 2 + 1) as usize, 36, tone);
    }
    for j in 0usize..51 {
        let phase = (time / 3 + j * 3) % 30;
        let height = 26 + phase.abs_diff(15) + (j * 11) % 7;
        let x = 31 + j;
        for (inset, color) in [(0, [182, 36, 22]), (7, [239, 61, 20]), (17, [254, 128, 18]), (23, AMBER)] {
            lcd.rect(x, 84 + inset - height, 1, height - inset, color);
        }
    }
    for x in (35..82).step_by(9) {
        lcd.rect(x, 40, 3, 46, [56, 15, 34]);
        lcd.rect(x + 2, 47, 1, 28, [134, 32, 28]);
    }
    for x in [14, 96] {
        for j in 0..9 {
            let y = j * 7 + 1;
            lcd.rect(x - 2, y, 6, 6, SHADE);
            lcd.rect(x - 1, y + 1, 4, 4, [163, 57, 29]);
            lcd.rect(x, y + 1, 2, 4, [61, 19, 43]);
            lcd.rect(x, y + 4, 2, 5, SHADE);
        }
        lcd.rect(x - 7, 62, 15, 8, SHADE);
        lcd.rect(x - 6, 63, 13, 2, [231, 69, 28]);
        for j in 0..9 {
            let offset = (time / 2 + j * 11) % 25;
            lcd.rect(x - 4 + j, 67, 1, 33, [205, 46, 22]);
            lcd.rect(x - 4 + j, 67 + offset, 1, 9, [255, 122, 28]);
        }
    }
    // A winding stream of slag disappears beneath the flippers.
    for y in 85usize..132 {
        let offset = ((y - 84) % 32).abs_diff(16);
        let half = 38 - (y - 85) / 2;
        let x = 47 + offset;
        let phase = (time / 3 + 15 - y % 16) % 16;
        let glow = blend([224, 52, 17], [91, 22, 43], (y - 85) / 3);
        lcd.rect(x - half, y, half * 2, 1, glow);
        lcd.rect(x - half + phase, y, half, 1, blend(glow, AMBER, 7));
        if phase < 2 {
            lcd.rect(x + phase, y, half / 2, 1, AMBER);
        }
    }
    embers(lcd, time, active, 97);
}

fn embers(lcd: &mut Screen, time: usize, active: bool, bottom: usize) {
    for i in 0..if active { 42 } else { 21 } {
        let age = (time / (2 + i % 4) + i * 13) % 62;
        let x = 5 + i * 37 % 90 + (age % 16).abs_diff(8);
        let y = bottom - age;
        let spark = blend(AMBER, [183, 44, 48], age / 4);
        lcd.rect(x, y, 1, 1 + i % 2, spark);
    }
}
