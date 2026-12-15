//! Native LCD instruments. These read the same time and station as the
//! digital readouts. Neither instrument has its own timer.
use std::f32::consts::TAU;

use super::super::super::northstar_lcd::{CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
use super::art::{dot, line, pine, stroke};
use super::northstar_radio::STATIONS;

const COPPER: [u8; 3] = [166, 82, 51];
const RED: [u8; 3] = [215, 57, 47];

pub(super) fn watch(lcd: &mut Screen, hours: u8, minutes: u8, weekday: u8) {
    // Seven calendar tabs below the digital time, Sunday first.
    for day in 0..7 {
        let x = 7 + day * 10;
        let active = day == usize::from(weekday % 7);
        lcd.rect(x, 36, 8, 2, if active { GOLD } else { LAKE });
        if active {
            lcd.rect(x + 3, 35, 2, 1, CREAM);
        }
    }

    const CENTER: (i16, i16) = (134, 34);
    let point = |turn: f32, radius: f32| {
        let (sin, cos) = (TAU * turn).sin_cos();
        (
            CENTER.0 + (radius * sin).round() as i16,
            CENTER.1 - (radius * cos).round() as i16,
        )
    };
    // Saddle-stitched leather strap tucked behind the lugs.
    for y in [15, 49] {
        let height = if y == 15 { 6 } else { 19 };
        lcd.rect(124, y, 21, height, NIGHT);
        lcd.rect(125, y, 19, height, [100, 48, 45]);
        lcd.rect(127, y, 15, height, COPPER);
        for dy in (0..height - 1).step_by(4) {
            lcd.rect(126, y + dy, 1, 2, GOLD);
            lcd.rect(142, y + dy, 1, 2, GOLD);
        }
    }
    for y in [18, 48] {
        for x in [122, 143] {
            lcd.rect(x, y, 4, 4, NIGHT);
            lcd.rect(x + 1, y, 2, 3, GOLD);
        }
    }
    // Knurled crown, brass bezel and a paper dial recessed into the case.
    lcd.rect(151, 30, 6, 9, NIGHT);
    lcd.rect(152, 31, 4, 7, COPPER);
    for y in [31, 33, 35] {
        lcd.rect(152, y, 4, 1, GOLD);
    }
    for y in -18..=18 {
        for x in -18..=18 {
            let ink = match x * x + y * y {
                0..=157 => CREAM,
                158..=185 => [232, 204, 149],
                186..=212 => NIGHT,
                213..=290 if x + y < -13 => CREAM,
                213..=290 if x + y < 8 => GOLD,
                213..=290 => COPPER,
                291..=333 => NIGHT,
                _ => continue,
            };
            dot(lcd, (CENTER.0 + x, CENTER.1 + y), ink);
        }
    }
    for tick in 0..60 {
        let turn = tick as f32 / 60.0;
        if tick % 5 == 0 {
            let radius = if tick % 15 == 0 { 10.0 } else { 11.0 };
            line(lcd, point(turn, radius), point(turn, 13.0), NIGHT);
        } else {
            dot(lcd, point(turn, 13.0), COPPER);
        }
    }
    let minute = f32::from(minutes) / 60.0;
    let hour = (f32::from(hours % 12) + minute) / 12.0;
    stroke(lcd, CENTER, point(hour, 7.0), 1, NIGHT);
    line(lcd, point(minute, -3.0), point(minute, 11.0), RED);
    lcd.rect(133, 33, 3, 3, NIGHT);
    dot(lcd, CENTER, GOLD);
}

pub(super) fn broadcast(lcd: &mut Screen, station: usize) {
    match STATIONS[station].name {
        "RIVER WIRE" => stone_bridge(lcd),
        "LAKE REPORT" => sailboat(lcd),
        "GYM DESK" => arena(lcd),
        "GLACIER FM" => ice(lcd),
        "LANTERN HOUR" => beacon(lcd),
        _ => {}
    }

    // Tune across the 88–108 MHz band. Each tall tick spans two MHz.
    lcd.rect(0, 56, 160, 12, NIGHT);
    lcd.rect(0, 56, 160, 1, LAKE);
    lcd.rect(10, 63, 141, 1, LAKE);
    for tick in 0..=40 {
        let x = 10 + (tick * 7 + 1) / 2;
        let h = if tick % 4 == 0 { 6 } else { 3 };
        lcd.rect(x, 64 - h, 1, h, MINT);
    }
    for (index, channel) in STATIONS.iter().enumerate() {
        let Ok(mhz) = channel.frequency.parse::<f32>() else {
            continue;
        };
        let x = 10 + ((mhz.clamp(88.0, 108.0) - 88.0) * 7.0).round() as usize;
        if station == index {
            lcd.rect(x - 3, 56, 7, 2, GOLD);
            lcd.rect(x - 2, 58, 5, 1, GOLD);
            lcd.rect(x - 1, 59, 3, 8, RED);
            lcd.rect(x, 59, 1, 8, CREAM);
        } else {
            lcd.rect(x - 1, 65, 3, 2, GOLD);
        }
    }
}

fn stone_bridge(lcd: &mut Screen) {
    // Three masonry spans, lamps and light on the river.
    for span in [80, 95, 110] {
        for (step, depth) in [11, 11, 6, 5, 4, 3, 3, 3].into_iter().enumerate() {
            for x in [span + step, span + 15 - step] {
                lcd.rect(x, 40, 1, depth, NIGHT);
                lcd.rect(x, 40 + depth - 2, 1, 1, COPPER);
                lcd.rect(x, 39 + depth - 2, 1, 1, GOLD);
            }
        }
        lcd.rect(span + 1, 34, 1, 6, NIGHT);
        lcd.rect(span, 33, 3, 3, NIGHT);
        lcd.rect(span + 1, 34, 1, 1, CREAM);
        lcd.rect(span, 51, 4, 1, NIGHT);
        lcd.rect(span + 1, 53, 3, 1, GOLD);
    }
    lcd.rect(78, 38, 51, 2, NIGHT);
    lcd.rect(78, 39, 51, 1, [203, 124, 68]);
    for x in (79..129).step_by(3) {
        lcd.rect(x, 36, 1, 2, NIGHT);
    }
    lcd.rect(78, 36, 51, 1, NIGHT);
    for x in [80, 83, 86, 121, 124] {
        pine(lcd, x, 54, 7 + x % 8, LAKE);
    }
}

fn sailboat(lcd: &mut Screen) {
    for y in 46..56 {
        lcd.rect(82, y, 39, 1, [42, 110, 143]);
        let r = (y * 5) % 8;
        lcd.rect(110 - r, y, 2 * r + 1, 1, GOLD);
    }
    lcd.rect(99, 23, 1, 26, NIGHT);
    for y in 0..18 {
        let w = y * 2 / 3 + 1;
        lcd.rect(99 - w, 27 + y, w, 1, CREAM);
        lcd.rect(99 - w, 27 + y, 1, 1, MINT);
        if y > 4 {
            lcd.rect(101, 27 + y, w - 3, 1, RED);
            if y == 13 || y == 14 {
                lcd.rect(101, 27 + y, w - 3, 1, GOLD);
            }
        }
    }
    lcd.rect(100, 23, 6, 1, RED);
    lcd.rect(100, 24, 3, 1, RED);
    for y in 0..5 {
        lcd.rect(85 + y, 46 + y, 28 - y * 2, 1, NIGHT);
    }
    lcd.rect(88, 47, 22, 1, GOLD);
    for (x, y, w) in [(81, 51, 21), (106, 51, 7), (86, 53, 9), (102, 54, 6)] {
        lcd.rect(x, y, w, 1, CREAM);
    }
    for x in [84, 89] {
        line(lcd, (x - 2, 22), (x, 24), NIGHT);
        line(lcd, (x, 24), (x + 2, 22), NIGHT);
    }
}

fn arena(lcd: &mut Screen) {
    for x in [85, 119] {
        lcd.rect(x, 29, 2, 19, NIGHT);
        lcd.rect(x - 4, 25, 10, 7, NIGHT);
        for col in 0..3 {
            lcd.rect(x - 3 + col * 3, 26, 2, 2, CREAM);
            lcd.rect(x - 3 + col * 3, 29, 2, 2, GOLD);
        }
    }
    for x in 80_usize..126 {
        let top = 36 + x.abs_diff(103) / 4;
        lcd.rect(x, top, 1, 54 - top, NIGHT);
        lcd.rect(x, top + 1, 1, 2, RED);
        lcd.rect(x, top + 3, 1, 1, CREAM);
        if x % 5 < 3 {
            lcd.rect(x, 46, 1, 5, LAKE);
            lcd.rect(x, 46, 1, 1, GOLD);
        }
    }
    lcd.rect(96, 36, 13, 18, NIGHT);
    lcd.rect(98, 46, 9, 8, RED);
    lcd.rect(99, 47, 7, 7, GOLD);
    lcd.rect(102, 47, 1, 7, NIGHT);
    for i in 0..4 {
        lcd.rect(102 - i, 37 + i, 1 + 2 * i, 1, GOLD);
        lcd.rect(102 - i, 43 - i, 1 + 2 * i, 1, GOLD);
    }
    lcd.rect(102, 25, 1, 12, NIGHT);
    for y in 0..6 {
        lcd.rect(103, 25 + y, 10 - y, 1, RED);
    }
    lcd.rect(104, 26, 2, 2, CREAM);
    lcd.rect(79, 54, 48, 1, LAKE);
}

fn ice(lcd: &mut Screen) {
    // A folded aurora above fractured, blue-shadowed lake ice.
    for x in 84..126 {
        let d = (x - 84) % 24;
        let fold = d.min(24 - d);
        let top = 17 + fold / 2;
        lcd.rect(x, top, 1, 3 + fold / 3, [99, 177, 203]);
        lcd.rect(x, top + 2 + fold / 3, 1, 1, MINT);
        if x % 2 == 0 {
            lcd.rect(x, top + 3 + fold / 3, 1, 1, CREAM);
        }
    }
    for (cx, y, h) in [(97, 50, 18), (114, 51, 12), (85, 54, 9), (105, 55, 13)] {
        for dy in 0..h {
            let w = dy * 3 / 4;
            lcd.rect(cx - w, y - h + dy, 2 * w + 1, 1, LAKE);
            lcd.rect(cx - w, y - h + dy, w + 1, 1, [107, 201, 229]);
            lcd.rect(cx - w, y - h + dy, w / 2 + 1, 1, CREAM);
            lcd.rect(cx + w, y - h + dy, 1, 1, MINT);
        }
    }
    for (x, y, w) in [(83, 51, 12), (111, 52, 9), (93, 55, 13)] {
        lcd.rect(x, y, w, 1, CREAM);
    }
}

fn beacon(lcd: &mut Screen) {
    for y in 0..5 {
        line(lcd, (102, 31), (81, 31 + y), GOLD);
        line(lcd, (108, 31), (127, 31 - y), GOLD);
    }
    line(lcd, (102, 31), (81, 34), CREAM);
    line(lcd, (108, 31), (127, 28), CREAM);
    for y in 0..17 {
        let w = 3 + y / 6;
        lcd.rect(105 - w, 35 + y, 2 * w + 1, 1, NIGHT);
        let c = if (5..10).contains(&y) { RED } else { CREAM };
        lcd.rect(106 - w, 35 + y, 2 * w - 2, 1, c);
    }
    lcd.rect(101, 28, 9, 7, NIGHT);
    lcd.rect(102, 29, 7, 5, GOLD);
    lcd.rect(104, 29, 3, 5, CREAM);
    lcd.rect(99, 34, 13, 2, NIGHT);
    for y in 0..6 {
        lcd.rect(105 - y, 23 + y, 1 + 2 * y, 1, NIGHT);
        if y > 1 {
            lcd.rect(106 - y, 23 + y, 2 * y - 1, 1, RED);
        }
    }
    lcd.rect(104, 45, 2, 5, NIGHT);
    for x in 86_usize..125 {
        let h = 1 + (x * 7 % 4) + 18_usize.saturating_sub(x.abs_diff(105)) / 4;
        lcd.rect(x, 55 - h, 1, h, NIGHT);
    }
    for (x, h) in [(89, 8), (95, 13), (116, 8), (120, 15)] {
        pine(lcd, x, 51, h, NIGHT);
    }
    lcd.rect(94, 55, 25, 1, GOLD);
}
