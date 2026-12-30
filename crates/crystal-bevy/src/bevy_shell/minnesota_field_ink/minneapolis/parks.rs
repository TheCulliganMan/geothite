//! Solid street edges. Every drawing occupies an existing wall. In particular
//! the bins and the covered conveyor have no entrances at sidewalk level.
use super::{BattleTransitionTile, Light, Palette};

const STEEL: Palette = [
    [255, 220, 149],
    [126, 175, 177],
    [53, 98, 116],
    [41, 47, 73],
];
const BLOOM: Palette = [[255, 224, 150], [106, 165, 102], [202, 89, 86], [46, 82, 69]];
const IRON: Palette = [[245, 218, 163], [183, 139, 97], [103, 77, 78], [54, 46, 68]];
const CONCRETE: Palette = [
    [255, 232, 188],
    [216, 181, 142],
    [163, 129, 119],
    [85, 74, 90],
];

pub(super) fn draw(tile: &mut BattleTransitionTile, u: i32, v: i32, light: Light, snow: bool) -> bool {
    let (x, y) = (u / 2, v / 2);
    let (palette, draw): (Palette, fn(i32, i32) -> u8) = match (x, y) {
        (42..=47, 24..=27) => (CONCRETE, elevator),
        (42..=61, 38..=39) => (STEEL, conveyor),
        // Enamel mill pennants face the park road. A lit pair flanks the
        // north footpath at the falls, where it turns into Route 5.
        (76..=79, 34..=35) | (76..=77, 38..=39) | (38..=39 | 42..=43, 2..=3 | 8..=9) => {
            (STEEL, standard)
        }
        (38..=39, 0..=17 | 26..=35)
        | (42..=43, 0..=9)
        | (28..=29, 2..=5 | 24..=33)
        | (30..=31, 18..=25) => (IRON, revetment),
        (14..=17, 6..=7) | (14..=21, 24..=25) => {
            let ink = if v.rem_euclid(4) == 3 {
                CONCRETE
            } else if snow {
                [[246, 249, 240], [188, 211, 218], [204, 221, 225], [84, 119, 137]]
            } else {
                BLOOM
            };
            (ink, terrace)
        }
        (70..=73, 30..=31) => (STEEL, standard),
        _ => return false,
    };
    tile.palette = light.illuminate(palette);
    if matches!(light, Light::Night) && palette == STEEL {
        tile.palette[0] = [255, 202, 105];
    }
    tile.indices = std::array::from_fn(|i| draw(u * 8 + i as i32 % 8, v * 8 + i as i32 / 8));
    true
}

fn elevator(x: i32, y: i32) -> u8 {
    let v = y - 24 * 16;
    let u = x % 32;
    let edge = (u - 16).abs();
    match v {
        0..=9 if (x / 16) % 2 == 0 && u < 6 => 3,
        0 | 3 | 13 | 16 | 57 | 63 => 3,
        1 | 12 | 14 | 58 => 0,
        4..=11 if x % 8 > 1 => {
            if v > 9 {
                1
            } else {
                3
            }
        }
        2..=15 | 59..=62 => 2,
        _ if edge >= 15 => 3,
        _ if (v + edge * edge / 48) % 17 == 0 => 2,
        _ if u > 23 || u < 3 => 2,
        _ if u < 10 => 0,
        _ => 1,
    }
}

fn conveyor(x: i32, y: i32) -> u8 {
    let (u, v) = (x % 32, y % 32);
    let slope = (u - 16).abs();
    match (u, v) {
        (_, 0 | 7 | 10 | 25 | 28 | 31) | (0 | 31, _) => 3,
        (_, 1 | 8 | 26) | (2, 12 | 23) => 1,
        (1..=3 | 29..=30, _) => 2,
        (_, 2..=6) => {
            if u % 8 < 2 {
                3
            } else {
                2
            }
        }
        (_, 11..=24) if (v - 11 - slope).abs() < 2 => 1,
        (_, 11..=24) if (v - 13 - slope).abs() <= 1 => 3,
        (_, 12..=21) if u % 7 < 2 => 3,
        (_, 18..=21) if (x / 32) % 3 == 0 => 0,
        (_, 11..=24) => 2,
        _ => 1,
    }
}

// Continuous stone courses read as a wall along the falls. A short railing
// runs across the wall's end instead of a stack of little closed windows.
fn revetment(x: i32, y: i32) -> u8 {
    let u = if x / 32 == 21 { 31 - x % 32 } else { x % 32 };
    let v = y % 32;
    let stone = (y + (u / 6 % 2) * 7) % 15;
    match (u, v) {
        (0 | 31, _) => 3,
        (1 | 6 | 15 | 23, _) if stone > 0 => 0,
        (5 | 14 | 22, _) => 2,
        (2..=22, _) if stone == 0 => 2,
        (2..=22, _) if stone == 1 && u < 15 => 0,
        (24..=30, 2..=8 | 18..=24) => match (u, (v - 2) % 16) {
            (_, 0 | 6) | (24 | 30, _) => 3,
            (_, 1) | (25, _) => 0,
            (27, 3) => 0,
            _ => 2,
        },
        (26 | 28, _) => 3,
        (27, _) => 0,
        (29..=30, _) => 2,
        _ => 1,
    }
}

fn terrace(x: i32, y: i32) -> u8 {
    let u = (x + 11) % 64;
    let v = y % 32;
    // Flower boxes rest on a single run of limestone.
    if v >= 22 {
        return match v {
            22 | 25 | 31 => 3,
            23 | 26 => 0,
            _ if (x + (v / 3 % 2) * 7) % 15 == 0 => 3,
            _ => 1,
        };
    }
    let stem = |a: i32, b: i32| (u - a).abs() + (v - b).abs();
    for (a, b) in [(6, 13), (16, 8), (22, 15), (33, 10), (43, 14), (53, 8), (60, 15)] {
        if stem(a, b) <= 2 || stem(a + 1, b - 1) <= 1 {
            return 0;
        }
        if stem(a, b) < 5 {
            return 2;
        }
        if (u - a).abs() < 1 && (b..22).contains(&v) {
            return 3;
        }
    }
    if v == 0 || v >= 19 || (u + v * 3) % 13 < 2 { 3 } else { 1 }
}

fn standard(x: i32, y: i32) -> u8 {
    let (u, v) = (x % 32, y % 32);
    let d = (u - 16).abs();
    match (d, v) {
        (0..=5, 0..=3) => {
            if v == 1 {
                0
            } else {
                3
            }
        }
        (0..=4, 4..=9) => {
            if d == 4 {
                3
            } else {
                0
            }
        }
        (0..=11, 10..=11) => 3,
        (0..=9, 12..=24) if v < 25 - d / 2 => {
            if d + (v - 16).abs() <= 2 || d == 0 || v == 16 && d < 5 {
                0
            } else {
                2
            }
        }
        (_, 27..=31) => [3, 1, 2, 2, 3][(v - 27) as usize],
        _ if d == 11 || d <= 2 => 3,
        _ => {
            if (u + v / 4 * 4) % 8 == 0 || v % 4 == 0 {
                3
            } else {
                2
            }
        }
    }
}
