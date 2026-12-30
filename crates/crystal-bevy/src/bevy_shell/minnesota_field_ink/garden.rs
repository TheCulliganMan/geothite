//! River Park. Each prop stays within the solid half of its own block.
use super::{BattleTransitionTile, Palette, landscape::Light};

const TURF: Palette = [
    [148, 208, 148],
    [108, 180, 124],
    [72, 152, 112],
    [196, 228, 160],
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
    snow: bool,
) -> bool {
    let at = (tx.div_euclid(4), ty.div_euclid(4));
    // Two-block parterres at the avenue junctions. The grass shortcut,
    // rock, actors and all path collisions still use the original cells.
    let bed = match (block, at) {
        (2 | 5, (2..=3, 8 | 10)) => Some(2),
        (2 | 5, (9..=10, 8 | 10)) => Some(9),
        (2 | 5, (20..=21, 8 | 10)) => Some(20),
        (2 | 5, (24..=25, 8 | 10)) => Some(24),
        _ => None,
    };
    if let Some(start) = bed {
        frame.palette = light.illuminate(if snow {
            [[238, 248, 254], [185, 210, 224], [139, 156, 149], [198, 187, 160]]
        } else {
            [TURF[0], [44, 112, 80], [200, 44, 84], [255, 218, 143]]
        });
        for (i, p) in frame.indices.iter_mut().enumerate() {
            *p = border(
                (tx - start * 4) * 8 + (i % 8) as i32,
                ty.rem_euclid(4) * 8 + (i / 8) as i32,
            );
        }
        return true;
    }
    let (palette, pixel): (Palette, fn(i32, i32) -> u8) = match (block, at) {
        (1, (12..=16, 9) | (12 | 16, 5)) => (TIMBER, deck),
        (1, (2, 9)) => (STONE, arrow),
        (1, (25, 9)) => (STONE, |x, y| arrow(31 - x, y)),
        (1, (11 | 17, 9)) => (
            [
                [248, 240, 200],
                [212, 156, 84],
                [60, 116, 108],
                [56, 56, 64],
            ],
            compass,
        ),
        (1, (3..=5 | 7..=10 | 19..=22 | 24, 9)) => (STONE, promenade),
        (2 | 5, _) => (TURF, lawn),
        // The garden and bridge notices occupy just the northeast square
        // of a verge. Continue the adjacent lawn around the original ink.
        (0x73, (5, 6) | (17, 7)) if tx.rem_euclid(4) < 2 || ty.rem_euclid(4) >= 2 => {
            (TURF, lawn)
        }
        (6, (6, 14)) => return false,
        (6, _) => (ROSES, hedge),
        (0x19, (7, 10)) if ty.rem_euclid(4) >= 2 => (ROSES, |x, y| hedge(x, y - 12)),
        (0x19, (7, 10)) => (STONE, |_, _| 0),
        (0x14, (2, 13..=14)) if tx.rem_euclid(4) < 2 => (STONE, seat),
        (0x14, (2, 13..=14)) => (TURF, lawn),
        _ => return false,
    };
    let winter = if palette == TURF {
        [[238, 248, 254], [204, 226, 237], [167, 201, 218], [255, 255, 255]]
    } else if palette == ROSES {
        [[113, 151, 161], [205, 226, 235], [136, 132, 116], [190, 185, 160]]
    } else if palette == TIMBER {
        [[237, 244, 248], [210, 221, 227], [178, 175, 170], [114, 117, 132]]
    } else if palette == STONE {
        [[217, 229, 239], [178, 199, 217], [148, 165, 183], [88, 111, 137]]
    } else {
        // Compass and its copper inlay remain legible below shallow frost.
        [[226, 239, 248], [196, 166, 124], [89, 140, 149], [87, 108, 132]]
    };
    frame.palette = light.illuminate(if snow { winter } else { palette });
    for (i, p) in frame.indices.iter_mut().enumerate() {
        *p = pixel(
            tx.rem_euclid(4) * 8 + (i % 8) as i32,
            ty.rem_euclid(4) * 8 + (i / 8) as i32,
        );
    }
    true
}

// A tall back along the trees, pale stone slab and two iron arms.
fn seat(x: i32, y: i32) -> u8 {
    match (x, y) {
        (2..=6, 2 | 28) | (1 | 6, 3..=27) => 3,
        (2, 3..=27) | (3..=5, 3 | 16) => 0,
        (3..=5, 4 | 17) => 1,
        (3..=5, 5..=27) => 2,
        (7..=13, 4 | 25) | (13, 5..=24) => 3,
        (7..=12, 5 | 23) => 0,
        (7..=12, 6 | 24) | (7 | 12, 7..=22) => 2,
        (8..=11, 7 | 15 | 22) | (14, 7..=26) | (7..=13, 26) => 1,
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

// Rose compass set flush into the limestone on each side of the crossing.
fn compass(x: i32, y: i32) -> u8 {
    let (u, v) = (x.min(31 - x), y.min(31 - y));
    let (a, b) = (15 - u, 15 - v);
    let r = a * a + b * b;
    if !(136..=202).contains(&r) {
        if a + b <= 2 {
            return 2;
        }
        if a.max(b) + 3 * a.min(b) <= 11 {
            return if (x < 16) == (y < 16) { 2 } else { 1 };
        }
        if (a - b).abs() <= 1 && a + b <= 14 {
            return 1;
        }
        return 0;
    }
    if r >= 175 { 2 } else { 1 }
}

// Mirrored low borders leave the side paths and deck landings open.
fn border(x: i32, y: i32) -> u8 {
    let inset = (5 - x.min(63 - x)).max(0);
    if y < 6 + inset || y > 25 - inset {
        return 0;
    }
    if y == 6 + inset || y == 25 - inset || x == 0 || x == 63 {
        return 1;
    }
    let (u, v) = ((x % 16 - 8).abs(), (y - 15).abs());
    if u + v <= 1 {
        return 3;
    }
    if u + v <= 4 && u.max(v) <= 3 {
        return 2;
    }
    if u + v <= 6 || (x + y) % 5 == 0 || y >= 22 {
        1
    } else {
        0
    }
}

fn promenade(x: i32, y: i32) -> u8 {
    match y.min(31 - y) {
        0 | 3 => 1,
        1 | 2 if x % 8 == 0 => 1,
        6 if x % 16 == 7 => 1,
        _ => 0,
    }
}
