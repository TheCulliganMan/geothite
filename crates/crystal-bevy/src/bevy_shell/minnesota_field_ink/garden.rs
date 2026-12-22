//! River Park. Each prop stays within the solid half of its own block.
use super::{BattleTransitionTile, Palette, landscape::Light};

const TURF: Palette = [
    [184, 232, 168],
    [132, 204, 140],
    [72, 152, 112],
    [248, 248, 184],
];
const ROSES: Palette = [[40, 96, 80], [88, 168, 96], [216, 64, 104], [255, 216, 164]];
const STONE: Palette = [
    [248, 240, 200],
    [196, 164, 128],
    [104, 76, 72],
    [56, 56, 64],
];
const TIMBER: Palette = [[252, 216, 144], [216, 152, 88], [160, 96, 64], [88, 64, 64]];

pub(super) fn draw(
    frame: &mut BattleTransitionTile,
    [tx, ty]: [i32; 2],
    block: u16,
    light: Light,
) -> bool {
    let at = (tx.div_euclid(4), ty.div_euclid(4));
    let (palette, pixel): (Palette, fn(i32, i32) -> u8) = match (block, at) {
        (1, (12..=16, 9)) => (TIMBER, deck),
        (1, (2, 9)) => (STONE, arrow),
        (1, (25, 9)) => (STONE, |x, y| arrow(31 - x, y)),
        (2, _) => (TURF, lawn),
        (5, _) => (ROSES, flowers),
        (6, (6, 14)) => return false,
        (6, _) => (ROSES, hedge),
        (0x19, (7, 10)) if ty.rem_euclid(4) >= 2 => (ROSES, |x, y| hedge(x, y - 12)),
        (0x19, (7, 10)) => (STONE, |_, _| 0),
        (0x14, (2, 13..=14)) if tx.rem_euclid(4) < 2 => (STONE, seat),
        (0x14, (2, 13..=14)) => (TURF, lawn),
        (0x0e, _) => (STONE, |x, y| seat(15 - y, x)),
        _ => return false,
    };
    frame.palette = light.illuminate(palette);
    for (i, p) in frame.indices.iter_mut().enumerate() {
        *p = pixel(
            tx.rem_euclid(4) * 8 + (i % 8) as i32,
            ty.rem_euclid(4) * 8 + (i / 8) as i32,
        );
    }
    true
}

fn seat(x: i32, y: i32) -> u8 {
    match (x, y) {
        (1..=14, 3 | 4 | 26 | 27) => 3,
        (1..=14, 5 | 25) => 1,
        (1 | 4 | 13, 6..=24) => 3,
        (2 | 6 | 9 | 12, 6..=24) => 0,
        (3 | 7 | 10, 6..=24) => 1,
        (5 | 8 | 11, 6..=24) => 2,
        (14, 6..=24) => 1,
        (2..=13, 28) => 1,
        _ => 0,
    }
}

fn arrow(x: i32, y: i32) -> u8 {
    let d = (y - 15).abs();
    if (x - 7 - d).abs() <= 1 && d <= 7 || (8..=24).contains(&x) && d <= 1 {
        2
    } else if d == 10 && (5..=26).contains(&x) {
        1
    } else {
        0
    }
}

fn deck(x: i32, y: i32) -> u8 {
    match (x % 8, y) {
        (0, _) | (4, 3 | 28) => 3,
        (_, 0 | 31) | (7, _) => 2,
        (1, _) | (_, 1 | 30) | (4, 4 | 29) => 0,
        (5, 10..=15) | (3, 20..=23) => 2,
        _ => 1,
    }
}

fn lawn(x: i32, y: i32) -> u8 {
    match (x, y) {
        (5, 10) | (7, 9) | (6, 11) | (24, 23) | (26, 24) | (25, 25) => 1,
        (17, 4) | (3, 27) => 3,
        _ => 0,
    }
}

fn flowers(x: i32, y: i32) -> u8 {
    for (cx, cy) in [(6, 8), (15, 12), (24, 6), (8, 22), (22, 23)] {
        let (dx, dy) = (x - cx, y - cy);
        match (dx, dy) {
            (-1..=1, -1..=0) => return 3,
            (-2..=2, -2..=1) | (-3 | 3, 0) | (0, 2) => return 2,
            (0, 3..=6) | (-2 | 2, 3) | (-1 | 1, 4) => return 0,
            _ => {}
        }
    }
    1
}

fn hedge(x: i32, y: i32) -> u8 {
    let d = x.min(31 - x).min(y).min(31 - y);
    if d < 2 || y >= 27 {
        return 0;
    }
    if d == 2 || y == 3 {
        return 1;
    }
    if y >= 24 {
        return 0;
    }
    let bloom = flowers(x, y);
    if bloom >= 2 {
        return bloom;
    }
    if (x + 2 * y) % 7 == 0 || (x - y).rem_euclid(8) == 2 {
        0
    } else {
        1
    }
}
