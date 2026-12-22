//! Solid street edges. Every drawing occupies an existing wall. In particular
//! the bins and the covered conveyor have no entrances at sidewalk level.
use super::{BattleTransitionTile, Light, Palette, landscape};

const STEEL: Palette = [
    [255, 220, 149],
    [126, 175, 177],
    [53, 98, 116],
    [41, 47, 73],
];
const LEAVES: Palette = [
    [247, 213, 127],
    [142, 191, 106],
    [63, 139, 105],
    [29, 76, 77],
];
const IRON: Palette = [[245, 218, 163], [183, 139, 97], [103, 77, 78], [54, 46, 68]];
const CONCRETE: Palette = [
    [255, 232, 188],
    [216, 181, 142],
    [163, 129, 119],
    [85, 74, 90],
];

pub(super) fn draw(tile: &mut BattleTransitionTile, u: i32, v: i32, light: Light) -> bool {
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
        (16..=21, 14..=17) => (IRON, factory),
        (14..=17, 6..=7) | (14..=21, 24..=25) => (IRON, revetment),
        (70..=73, 30..=31) => (STEEL, standard),
        // The nursery sits behind the greenhouse. Keep the taller trees
        // against its fence so the low planting strip has a skyline.
        (20..=27, 46..=47)
        | (4..=9, 48..=49)
        | (10..=15, 54..=55)
        | (42..=53 | 64..=69, 62..=63) => return false,
        (20..=27, 48..=49) => (LEAVES, trellis),
        (52..=77, 12..=17)
        | (44..=75, 20..=23)
        | (42..=65, 40..=45)
        | (42..=67, 48..=59)
        | (10..=31, 44..=55)
        | (4..=15, 48..=57)
        | (42..=77, 62..=63) => (LEAVES, planter),
        _ => return false,
    };
    tile.palette = light.illuminate(palette);
    if matches!(light, Light::Night) && palette == STEEL {
        tile.palette[0] = [255, 202, 105];
    }
    tile.indices = std::array::from_fn(|i| draw(u * 8 + i as i32 % 8, v * 8 + i as i32 / 8));
    true
}

fn factory(x: i32, y: i32) -> u8 {
    let (u, v) = (x % 32, y - 14 * 16);
    match v {
        0 | 7 | 13 | 38 | 41 | 63 => 3,
        1 | 9 | 39 | 60 => 0,
        2..=6 => {
            if u % 7 < 2 {
                3
            } else {
                2
            }
        }
        _ if u < 3 || u >= 29 => {
            if u == 1 {
                0
            } else {
                2
            }
        }
        17..=36 if (6..26).contains(&u) => {
            if u % 6 == 0 || v % 6 == 0 {
                3
            } else if u % 6 == 1 {
                1
            } else {
                2
            }
        }
        _ if v % 4 == 0 || (u + v / 4 * 5) % 10 == 0 => 2,
        _ => 1,
    }
}

fn trellis(x: i32, y: i32) -> u8 {
    let (u, v) = (x % 32, y % 32);
    let curve = (u - 16).pow(2) / 22;
    if v > 21 || v < curve || (x + y * 2) % 23 < 4 {
        planter(x, y)
    } else if v == curve || u < 2 || u >= 30 {
        3
    } else if v == curve + 1 || (u + v) % 8 == 0 || (32 + u - v) % 8 == 0 {
        0
    } else {
        2
    }
}

// Round concrete bins with a glazed headhouse and an iron catwalk.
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

// Brick abutment and iron railing along the drop to the water.
fn revetment(x: i32, y: i32) -> u8 {
    let u = x % 32;
    let v = y % 32;
    if u < 6 || u > 25 {
        return match (u, v) {
            (_, 0 | 2 | 29 | 31) | (0 | 31, _) => 3,
            (_, 1 | 30) | (1 | 26, _) => 0,
            (_, 3..=6) | (5 | 30, _) => 2,
            _ => 1,
        };
    }
    match v {
        0 | 3 | 13 | 16 | 31 => 3,
        1 | 14 | 17 => 0,
        4..=12 if u % 4 == 0 => 3,
        4..=12 => 2,
        _ if v % 5 == 0 || (u + v / 5 * 6) % 12 == 0 => 2,
        _ => 1,
    }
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

// Boxwood and nasturtiums in long raised beds, with a bevel on the south lip.
fn planter(x: i32, y: i32) -> u8 {
    let (u, v) = (x % 32, y % 32);
    let seed = landscape::variation(x / 32, y / 32);
    let leaf = landscape::variation((x + (y / 4 % 2) * 3) / 5, y / 4);
    match v {
        0 | 24 | 31 => 3,
        25 => 0,
        26..=30 => {
            if u % 16 < 2 || v == 30 {
                3
            } else if v == 26 {
                1
            } else {
                2
            }
        }
        _ if (u < 2 || u > 29) && v > 18 => 3,
        _ if (seed + leaf) % 7 == 0 && x % 5 <= 1 && y % 4 < 2 => 0,
        _ if (v as usize + leaf % 6) > 23 => 3,
        _ if leaf % 4 == 0 && y % 4 < 2 || (v < 6 && leaf % 3 != 0) => 1,
        _ if leaf % 5 == 1 && y % 4 >= 2 => 3,
        _ => 2,
    }
}
