//! Tiny Minnesota landscapes at native resolution. Map nodes use the same
//! projection as Fly. A route has its own bend so its marker sits on the road.
use crystal_core::world::encounters::TimeOfDay;

use super::super::super::minnesota_atlas_routes::{CONNECTIONS, Stop};
use super::super::super::minnesota_town_map::TOWNS;
use super::super::super::northstar_lcd::{CREAM, GOLD, Ink, LAKE, MINT, NIGHT, Screen};

type Point = (i16, i16);
const CORAL: Ink = [249, 95, 67];

pub(super) fn dot(lcd: &mut Screen, (x, y): Point, c: Ink) {
    if (0..160).contains(&x) && (15..106).contains(&y) {
        lcd.rect(x as usize, y as usize, 1, 1, c);
    }
}

pub(super) fn line(lcd: &mut Screen, (x, y): Point, (u, v): Point, c: Ink) {
    let len = (x - u).abs().max((y - v).abs()).max(1);
    for t in 0..=len {
        dot(lcd, (x + (u - x) * t / len, y + (v - y) * t / len), c);
    }
}

pub(super) fn pine(lcd: &mut Screen, x: i16, y: i16, h: i16, c: Ink) {
    if h <= 6 {
        line(lcd, (x, y), (x, y - h + 1), c);
        line(lcd, (x - 1, y - 1), (x + 1, y - 1), c);
        if h == 6 {
            line(lcd, (x - 1, y - 3), (x + 1, y - 3), c);
        }
        return;
    }
    for i in 0..h {
        let w = if i < 2 {
            0
        } else {
            ((h - i) / 4 - i % 3 / 2).max(0)
        };
        line(lcd, (x - w, y - i), (x + w, y - i), c);
    }
}

fn blend(a: Ink, b: Ink, step: u16, count: u16) -> Ink {
    std::array::from_fn(|i| {
        ((u16::from(a[i]) * (count - step) + u16::from(b[i]) * step) / count) as u8
    })
}

pub(in crate::bevy_shell) fn shore(lcd: &mut Screen, time: TimeOfDay, radio: bool) {
    let (sky, horizon, sun, water, ridge) = match time {
        TimeOfDay::Morning => (
            [79, 62, 112],
            [255, 146, 108],
            [255, 233, 148],
            [91, 82, 131],
            [141, 75, 106],
        ),
        TimeOfDay::Day => (
            [24, 108, 155],
            [139, 231, 217],
            [255, 244, 182],
            [28, 114, 153],
            [54, 144, 149],
        ),
        TimeOfDay::Night => (
            [19, 22, 61],
            [75, 86, 143],
            [226, 253, 220],
            [41, 58, 102],
            [42, 52, 94],
        ),
    };
    for y in 15..=50 {
        let ink = blend(sky, horizon, (y - 15) / 4, 9);
        lcd.rect(0, y as usize, 160, 1, ink);
    }
    if time == TimeOfDay::Night {
        for x in 80..160 {
            let y = 15 + (x * 11 + x % 7 * 3) % 31;
            if x % 3 == 0 {
                dot(lcd, (x, y), CREAM);
            }
        }
    } else {
        for (x, y, w) in [
            (86, 28, 17),
            (91, 26, 7),
            (128, 36, 21),
            (140, 34, 14),
            (113, 39, 13),
            (147, 22, 12),
        ] {
            lcd.rect(x, y, w, 1, blend(horizon, CREAM, 1, 3));
        }
    }
    let sy = if time == TimeOfDay::Morning { 41 } else { 29 };
    for y in -7..=7 {
        for x in -7..=7 {
            if x * x + y * y <= 49
                && !(time == TimeOfDay::Night && (x - 3) * (x - 3) + (y + 2) * (y + 2) < 39)
            {
                dot(lcd, (110 + x, sy + y), sun);
            }
        }
    }
    for x in 0..160 {
        let height = ((x - 79_i16).abs() / 4 + (x % 13 - 6).abs() / 2 + (x * 7) % 3).min(14);
        line(lcd, (x, 50 - height / 2), (x, 50), ridge);
    }
    lcd.rect(0, 51, 160, 17, water);
    for i in 0..17 {
        let r = (i * 7 % 11) + 1;
        let x = 108 + (i * 13 % 7);
        line(
            lcd,
            (x - r, 51 + i),
            (x + r, 51 + i),
            blend(sun, water, i as u16, 20),
        );
        let x = 82 + i * 19 % 68;
        line(lcd, (x, 51 + i), (x + 3, 51 + i), horizon);
    }
    for x in 120..160 {
        let top = 52 - (x - 120) / 4;
        line(lcd, (x, top), (x, 53 + (x - 120) / 6), LAKE);
        if x % 3 == 0 {
            pine(lcd, x, top + 1, x * 7 % 8 + 4, LAKE);
        }
    }
    for (x, h) in [
        (154, 27),
        (124, 12),
        (129, 19),
        (148, 16),
        (158, 23),
        (118, 8),
    ] {
        pine(lcd, x, 55, h, NIGHT);
    }
    if radio {
        for dx in [-1, 1] {
            line(lcd, (139, 23), (139 + dx * 6, 54), NIGHT);
            for j in 0..4 {
                line(
                    lcd,
                    (139 + dx * (1 + j), 26 + 6 * j),
                    (139 - dx * (2 + j), 32 + 6 * j),
                    NIGHT,
                );
            }
            for i in [5, 9] {
                line(lcd, (139 + dx * i, 20), (139 + dx * i, 24), CREAM);
                dot(lcd, (139 + dx * (i - 1), 19), CREAM);
                dot(lcd, (139 + dx * (i - 1), 25), CREAM);
            }
        }
        lcd.rect(138, 21, 3, 3, CORAL);
        lcd.rect(139, 22, 1, 1, CREAM);
    } else {
        lcd.rect(132, 46, 14, 8, NIGHT);
        lcd.rect(142, 40, 2, 7, NIGHT);
        for i in 0..7 {
            line(lcd, (139 - i - 2, 40 + i), (139 + i + 2, 40 + i), NIGHT);
        }
        lcd.rect(134, 48, 3, 4, GOLD);
        lcd.rect(141, 48, 3, 4, GOLD);
        for (x, y, w) in [
            (129, 55, 30),
            (135, 57, 15),
            (139, 59, 5),
            (136, 62, 10),
            (140, 64, 2),
        ] {
            lcd.rect(x, y, w, 1, if y == 55 { NIGHT } else { GOLD });
        }
    }
    // Shade under the readout, feathered into the sky and lake.
    for x in 0..104 {
        for y in 15..68 {
            let i = (160 * y + x) * 4;
            let c = [lcd.pixels[i], lcd.pixels[i + 1], lcd.pixels[i + 2]];
            let amount = ((104 - x) / 4).min(9) as u16;
            lcd.rect(x, y, 1, 1, blend(c, NIGHT, amount, 11));
        }
    }
}

pub(in crate::bevy_shell) fn point(stop: &Stop) -> Point {
    // Compress just the vertical margins to clear both cards' navigation bars.
    // Move the preserve off Boundary Waters, and separate roads 8 and 9.
    if stop.landmark.constant == "LANDMARK_MN_BOUNDARY_SAFARI" {
        return (108, 20);
    }
    if stop.route == Some(9) {
        return (81, 37);
    }
    let x = stop.landmark.x - 8;
    let y = 24 + (stop.landmark.y - 52) * 15 / 16;
    // Leave space for St Paul's selection brackets and the Fair awning.
    if stop.fair.is_some_and(|gates| gates.st_paul) {
        return (x, y - 3);
    }
    (x, y)
}

fn base(lcd: &mut Screen) {
    let sea = [40, 104, 133];
    let forest = [66, 146, 122];
    let meadow = [138, 193, 132];
    lcd.rect(0, 15, 160, 91, sea);
    for i in 0..105 {
        let x = (i * 47 + i * i % 17) % 149;
        let y = 15 + (i * 23 + i * i % 13) % 91;
        lcd.rect(
            x,
            y,
            2 + i % 5,
            1,
            if i % 3 == 0 {
                [67, 146, 161]
            } else {
                [36, 91, 123]
            },
        );
    }
    // The Northwest Angle, the tip of the Arrowhead, Superior and the bluffs.
    for y in 15..106 {
        let left = match y {
            15..=19 => 38,
            20..=45 => 13 + (y - 20) / 8,
            46..=69 => 15 - (y - 46) / 8,
            70..=76 => 13 + y - 70,
            _ => 14,
        };
        let right = match y {
            15..=19 => 45,
            20..=22 => 91 + (y - 20) * 12,
            23..=29 => 123 + (y - 23) * 5,
            30..=62 => 150 - (y - 30) * 11 / 10,
            63..=79 => 115 - (y - 63) / 3,
            _ => 110 + (y - 80),
        } + ((y / 4) % 2);
        let horizon = 58;
        lcd.rect(left - 2, y, right - left + 4, 1, LAKE);
        lcd.rect(left - 1, y, right - left + 2, 1, [227, 217, 153]);
        lcd.rect(
            left,
            y,
            right - left,
            1,
            if y < horizon { forest } else { meadow },
        );
        if (59..=101).contains(&y) {
            // Patches of gold prairie behind the southern routes.
            let x = if y < 76 { 20 } else { 17 };
            let w = 29 - (y % 7) / 3 + (y - 59) / 2;
            lcd.rect(
                x,
                y,
                w,
                1,
                if y % 8 == 0 {
                    [148, 190, 116]
                } else {
                    [181, 199, 115]
                },
            );
        }
    }
    for (x, y, w) in [
        (41, 29, 7),
        (69, 32, 7),
        (32, 56, 4),
        (86, 73, 9),
        (95, 72, 5),
        (52, 50, 5),
        (25, 90, 4),
        (74, 56, 4),
    ] {
        for j in 0..5 {
            let r = w - 2_usize.abs_diff(j);
            lcd.rect(x - r, y + j, 2 * r, 1, sea);
        }
        lcd.rect(x - 2, y + 1, 4, 1, MINT);
    }
    for i in 0..95 {
        let x = 21 + (i * 29 + i * i % 41) % 86;
        let y = 30 + (i * 19 + i * i % 73) % 63;
        if y < 58 {
            pine(lcd, x, y, 4 + i % 3, [39, 107, 90]);
            dot(lcd, (x - 1, y - 2), [128, 195, 119]);
        } else {
            line(lcd, (x, y), (x + 2, y), [103, 167, 99]);
        }
    }
    for (x, y) in [
        (79, 29),
        (89, 31),
        (96, 34),
        (105, 41),
        (100, 45),
        (112, 43),
    ] {
        for j in 0..5 {
            line(
                lcd,
                (x - j, y + j),
                (x + j, y + j),
                if j < 2 { CREAM } else { LAKE },
            );
        }
    }
    for (a, b) in [
        ((37, 54), (72, 60)),
        ((72, 60), (67, 83)),
        ((67, 83), (82, 94)),
        ((82, 94), (103, 92)),
        ((103, 92), (128, 104)),
    ] {
        line(lcd, a, b, sea);
    }
    // Compass rose in Superior.
    for j in 0..6 {
        let r = j / 2;
        line(lcd, (142 - r, 40 + j), (142 + r, 40 + j), CREAM);
        line(lcd, (142 - r, 51 - j), (142 + r, 51 - j), GOLD);
    }
    line(lcd, (137, 46), (147, 46), CREAM);
}

// Striped awning and a dark walk-through arch above St Paul.
fn fair_gate(lcd: &mut Screen, (x, y): Point) {
    for (row, pixels) in [
        "..###..", ".#ggg#.", "#rwrwr#", "#wwgww#", "#g###g#", "#w#.#w#", "###.###",
    ]
    .iter()
    .enumerate()
    {
        for (col, pixel) in pixels.bytes().enumerate() {
            let ink = match pixel {
                b'#' => NIGHT,
                b'g' => GOLD,
                b'r' => CORAL,
                b'w' => CREAM,
                _ => continue,
            };
            dot(lcd, (x + col as i16 - 3, y + row as i16 - 3), ink);
        }
    }
}

// Run the label into the lake, clear of the road cursors and the pin panel.
pub(super) fn fair_label(lcd: &mut Screen, fair: &Stop, focused: bool) -> anyhow::Result<()> {
    let (x, y) = point(fair);
    let accent = if focused { GOLD } else { CREAM };
    for (dy, ink) in [(1, NIGHT), (0, accent)] {
        line(lcd, (x + 6, y - 2 + dy), (120, 65 + dy), ink);
    }
    lcd.rect(119, 55, 39, 21, NIGHT);
    lcd.rect(120, 56, 37, 19, if focused { GOLD } else { LAKE });
    let text = if focused { NIGHT } else { CREAM };
    lcd.text(124, 58, "STATE", text)?;
    lcd.text(127, 66, "FAIR", text)
}

pub(super) fn stroke(lcd: &mut Screen, a: Point, b: Point, radius: i16, c: Ink) {
    for j in -radius..=radius {
        for i in -radius..=radius {
            if i.abs() + j.abs() <= radius {
                line(lcd, (a.0 + i, a.1 + j), (b.0 + i, b.1 + j), c);
            }
        }
    }
}

// The same diamond identifies the trainer on the map and in its legend.
pub(in crate::bevy_shell) fn player_marker(lcd: &mut Screen, (x, y): Point) {
    if !(3..157).contains(&x) || !(3..141).contains(&y) {
        return;
    }
    let (x, y) = (x as usize, y as usize);
    for i in 0_usize..7 {
        let r = 3 - i.abs_diff(3);
        lcd.rect(x - r, y + i - 3, 2 * r + 1, 1, NIGHT);
        if r > 0 {
            lcd.rect(x - r + 1, y + i - 3, 2 * r - 1, 1, MINT);
        }
    }
    lcd.rect(x, y, 1, 1, LAKE);
}

pub(in crate::bevy_shell) fn map(
    lcd: &mut Screen,
    stops: &[Stop],
    here: &Stop,
    selected: Option<&Stop>,
    path: &[usize],
    pin: Option<usize>,
) {
    base(lcd);
    let from = point(here);
    let town = |i: usize| {
        stops
            .iter()
            .find(|s| s.route.is_none() && s.landmark.name == TOWNS[i].0)
    };
    // Draw outlines first so adjacent legs join even around a sharp bend.
    for (radius, ink) in [(1, LAKE), (0, [186, 224, 184])] {
        for stop in stops {
            if let Some(n) = stop.route {
                let (a, b) = CONNECTIONS[n - 1];
                for end in [town(a), town(b)].into_iter().flatten() {
                    stroke(lcd, point(stop), point(end), radius, ink);
                }
            } else if stop.landmark.constant == "LANDMARK_MN_BOUNDARY_SAFARI"
                && let Some(entry) = town(12)
            {
                stroke(lcd, point(stop), point(entry), radius, ink);
            } else if stop.is_soudan()
                && let Some(ely) = town(13)
            {
                stroke(lcd, point(stop), point(ely), radius, ink);
            } else if stop.fair.is_some_and(|gates| gates.st_paul)
                && let Some(city) = town(4)
            {
                stroke(lcd, point(stop), point(city), radius, ink);
            } else if stop.fair.is_some_and(|gates| gates.route_5)
                && let Some(road) = stops.iter().find(|s| s.route == Some(5))
            {
                stroke(lcd, point(stop), point(road), radius, ink);
            }
        }
    }
    let route: Vec<_> = path
        .iter()
        .filter_map(|id| stops.iter().find(|s| s.cursor == *id))
        .map(point)
        .collect();
    for (radius, ink) in [(2, NIGHT), (1, [216, 90, 49]), (0, [255, 225, 94])] {
        for leg in route.windows(2) {
            stroke(lcd, leg[0], leg[1], radius, ink);
        }
    }
    // Keep the gate between the two selection brackets. The road remains
    // visible through its arch even when the route is highlighted.
    if let Some(road) = stops.iter().find(|s| s.itasca_gate)
        && let Some(lake) = town(14)
    {
        let (rx, ry) = point(road);
        let (lx, ly) = point(lake);
        let (x, y) = ((rx + lx) / 2, (ry + ly) / 2);
        for dx in [-2, 2] {
            line(lcd, (x + dx, y - 1), (x + dx, y + 2), NIGHT);
            dot(lcd, (x + dx, y), GOLD);
        }
        line(lcd, (x - 2, y - 2), (x + 2, y - 2), NIGHT);
        line(lcd, (x - 1, y - 3), (x + 1, y - 3), GOLD);
    }
    for stop in stops {
        let (x, y) = point(stop);
        if stop.fair.is_some() {
            fair_gate(lcd, (x, y));
        } else if stop.is_soudan() {
            // Two yellow wheels above the dark A-frame fit inside the cursor.
            for d in [-1, 1] {
                line(lcd, (x + d, y - 2), (x + 2 * d, y + 2), NIGHT);
                dot(lcd, (x + d, y - 2), GOLD);
            }
            line(lcd, (x - 2, y + 2), (x + 2, y + 2), NIGHT);
            dot(lcd, (x, y + 1), CREAM);
        } else if stop.route.is_none() {
            for j in -2_i16..=2 {
                let r = 2 - j.abs() / 2;
                line(lcd, (x - r, y + j), (x + r, y + j), NIGHT);
            }
            line(lcd, (x - 1, y), (x + 1, y), CREAM);
            line(lcd, (x, y - 1), (x, y + 1), CREAM);
        }
        if Some(stop.cursor) == pin {
            line(lcd, (x, y), (x, y - 6), NIGHT);
            for i in 0..3 {
                line(lcd, (x + 1, y - 6 + i), (x + 4 - i, y - 6 + i), CORAL);
            }
        }
    }
    player_marker(lcd, from);
    let Some(to) = selected.map(point) else {
        return;
    };
    let (x, y) = to;
    for dx in [-1, 1] {
        for dy in [-1, 1] {
            for j in 2..=5 {
                for (u, v) in [(dx * 5, dy * j), (dx * j, dy * 5)] {
                    dot(lcd, (x + u, y + v), NIGHT);
                    dot(lcd, (x + u - dx, y + v - dy), GOLD);
                }
            }
        }
    }
    if from != to && selected.is_some_and(|stop| stop.fair.is_none() && !stop.is_soudan()) {
        for j in -1..=1 {
            line(lcd, (x - 1, y + j), (x + 1, y + j), CORAL);
        }
    }
}
