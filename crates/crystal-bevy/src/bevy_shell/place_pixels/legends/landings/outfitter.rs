//! Cedar plank fixtures in the public shop. The paired rack positions
//! depend only on the live hatch block, including when a save is resumed.

use super::{Plate, Tile};

const BARK: u32 = 0x392938;
const WALNUT: u32 = 0x78453b;
const CEDAR: u32 = 0xb96a3a;
const HONEY: u32 = 0xeda750;
const BIRCH: u32 = 0xffdb95;
const LINEN: u32 = 0xfff3c8;
const PINE: u32 = 0x244749;
const MOSS: u32 = 0x43786a;
const SAGE: u32 = 0x91bd87;
const LAKE: u32 = 0x508ca3;
const FOAM: u32 = 0xa5dbcd;
const OXBLOOD: u32 = 0x94362e;
const POPPY: u32 = 0xf3673b;

pub(super) fn shop(open: bool) -> Vec<Tile> {
    let mut tiles = if open { stair() } else { rack() };
    tiles.extend(charts());
    tiles.extend(counter());
    tiles.extend(lures());
    tiles.extend(rod_case());
    tiles
}

// Two varnished canoe paddles on pegs. Opposing grips and the darker
// shadow beneath the front shaft leave both silhouettes legible at 1×.
fn paddle(b: &mut Plate, facing_left: bool, paint: u32) {
    let x = |u: usize, width: usize| {
        if facing_left { u } else { 32 - u - width }
    };
    let length = if facing_left { 17 } else { 13 };
    for n in 0..length {
        let y = 6 + n * 2 / 3;
        b.fill(x(8 + n, 2), y, 2, 4, BARK);
    }
    for n in 0..length {
        let y = 6 + n * 2 / 3;
        b.fill(x(8 + n, 1), y + 1, 1, 2, HONEY);
        b.fill(x(8 + n, 1), y + 1, 1, 1, LINEN);
    }
    for (y, (u, w)) in [
        (4, 4),
        (3, 6),
        (2, 8),
        (2, 9),
        (3, 9),
        (4, 8),
        (5, 7),
        (7, 5),
    ]
    .into_iter()
    .enumerate()
    {
        b.fill(x(u, w), y + 2, w, 1, BARK);
        b.fill(x(u + 1, w - 2), y + 2, w - 2, 1, paint);
        if (1..6).contains(&y) {
            b.fill(x(4 + y, 1), y + 2, 1, 1, BIRCH);
        }
    }
    let grip = 7 + length * 2 / 3;
    for n in 0..3 {
        b.fill(x(length + 5 + n, 3), grip - n, 3, 2, BARK);
        b.fill(
            x(length + 6 + n, 1),
            grip - n,
            1,
            1,
            if facing_left { BIRCH } else { FOAM },
        );
    }
}

fn rack() -> Vec<Tile> {
    let mut b = Plate::new(192, 128, 4, 4);
    b.fill(0, 0, 32, 32, BARK);
    for y in [1, 6, 11, 16] {
        b.fill(1, y, 30, 4, WALNUT);
        b.fill(2, y, 28, 1, CEDAR);
    }
    for x in [1, 29] {
        b.fill(x, 1, 2, 29, CEDAR);
        b.fill(x, 1, 1, 18, HONEY);
        b.fill(x, 11, 1, 1, BARK);
    }
    b.fill(1, 1, 30, 1, BIRCH);
    paddle(&mut b, true, HONEY);
    paddle(&mut b, false, POPPY);
    b.fill(0, 20, 32, 1, BIRCH);
    b.fill(0, 21, 32, 1, CEDAR);
    for (x, top, base) in [(2, SAGE, MOSS), (17, POPPY, OXBLOOD)] {
        b.fill(x + 4, 22, 5, 3, BARK);
        b.fill(x + 5, 22, 3, 1, BIRCH);
        b.fill(x, 23, 13, 7, BARK);
        b.fill(x + 1, 24, 11, 2, top);
        b.fill(x + 1, 27, 11, 2, base);
        b.fill(x + 5, 25, 3, 3, BARK);
        b.fill(x + 6, 25, 1, 2, LINEN);
    }
    b.fill(1, 30, 30, 1, CEDAR);
    b.tiles
}

fn stair() -> Vec<Tile> {
    let mut b = Plate::new(192, 128, 5, 4);
    // Continue the oak floor beneath the rack. Three of these squares are
    // still ordinary floor, including the arrival side of the upper tread.
    for y in [0, 8, 16, 24] {
        b.fill(0, y, 32, 7, 0xdead7b);
        b.fill(0, y + 7, 32, 1, 0xc6946b);
        let join = if y == 0 || y == 24 { 4 } else { 12 };
        b.fill(join, y, 1, 7, 0xc6946b);
        b.fill(join + 2, y + 3, 3, 1, BIRCH);
    }
    // Scuffed runners disappear into the narrow pocket in the right jamb.
    for y in [17, 29] {
        b.fill(1, y, 30, 1, 0xb77b55);
        b.fill(6, y + 1, 24, 1, BIRCH);
    }
    b.fill(16, 0, 16, 16, BARK);
    for n in 0..4 {
        b.fill(18 + n, 2 + n * 3, 12 - 2 * n, 2, WALNUT);
        b.fill(18 + n, 2 + n * 3, 12 - 2 * n, 1, LINEN);
    }
    for x in [16, 30] {
        b.fill(x, 1, 2, 14, CEDAR);
        b.fill(x, 1, 1, 12, HONEY);
    }
    for n in 0..4 {
        b.fill(20 + n, 21 + n, 8 - n * 2, 1, WALNUT);
        if n < 3 {
            b.fill(21 + n, 21 + n, 6 - n * 2, 1, LINEN);
        }
    }
    b.fill(32, 0, 8, 32, BARK);
    for (x, shade) in [(32, POPPY), (36, HONEY)] {
        b.fill(x + 1, 5, 1, 23, BIRCH);
        b.fill(x, 26, 3, 2, HONEY);
        b.fill(x, 3, 3, 8, shade);
        b.fill(x + 1, 2, 1, 10, shade);
        b.fill(x + 1, 4, 1, 5, LINEN);
    }
    b.fill(32, 17, 8, 2, CEDAR);
    b.tiles
}

// Thumbtacks, a marked portage and a roll of spare charts.
fn charts() -> Vec<Tile> {
    let mut b = Plate::new(32, 0, 4, 2);
    b.fill(0, 0, 32, 16, BARK);
    b.fill(1, 1, 30, 14, CEDAR);
    b.fill(2, 2, 20, 12, LINEN);
    for (y, (x, width)) in [
        (5, 4),
        (4, 7),
        (6, 6),
        (8, 5),
        (10, 5),
        (13, 3),
        (14, 5),
        (13, 7),
        (15, 3),
    ]
    .into_iter()
    .enumerate()
    {
        b.fill(x, y + 3, width, 1, LAKE);
        b.fill(x + 1, y + 3, width - 2, 1, FOAM);
    }
    for (x, y) in [(4, 10), (6, 9), (8, 8), (10, 6), (13, 5), (16, 5)] {
        b.fill(x, y, 1, 1, OXBLOOD);
    }
    for x in [3, 19] {
        b.fill(x, 2, 2, 2, OXBLOOD);
        b.fill(x, 2, 1, 1, POPPY);
    }
    for x in [23, 27] {
        b.fill(x, 3, 4, 10, WALNUT);
        b.fill(x, 2, 3, 10, BIRCH);
        b.fill(x, 2, 3, 2, LINEN);
        b.fill(x, 6, 3, 2, MOSS);
    }
    b.fill(1, 14, 30, 1, HONEY);
    b.tiles
}

// The upper rail beside the canoe carries the shop's sample lures.
fn lures() -> Vec<Tile> {
    let mut b = Plate::new(128, 0, 4, 2);
    b.fill(0, 0, 32, 16, BARK);
    b.fill(1, 2, 30, 12, PINE);
    b.fill(0, 1, 32, 1, HONEY);
    for (x, paint) in [(3, POPPY), (11, HONEY), (19, FOAM), (26, POPPY)] {
        b.fill(x + 1, 2, 1, 10, LINEN);
        b.fill(x, 5, 3, 5, paint);
        b.fill(x + 1, 4, 1, 2, paint);
        b.fill(x, 6, 3, 1, LINEN);
        b.fill(x + 1, 12, 3, 1, BIRCH);
        b.fill(x + 3, 11, 1, 1, BIRCH);
    }
    b.fill(0, 14, 32, 1, CEDAR);
    b.tiles
}

// Low glass case under the shopkeeper. Cork handles and line reels sit
// beside a divided tray of floats, hooks and spare line.
fn rod_case() -> Vec<Tile> {
    let mut b = Plate::new(32, 64, 4, 4);
    b.fill(0, 0, 32, 32, BARK);
    b.fill(1, 1, 30, 29, CEDAR);
    b.fill(2, 2, 28, 23, PINE);
    for (x, wrap) in [(5, HONEY), (11, POPPY)] {
        b.fill(x, 3, 1, 18, LINEN);
        b.fill(x - 1, 19, 3, 5, BIRCH);
        b.fill(x - 1, 14, 3, 2, wrap);
        b.fill(x + 1, 16, 4, 4, BARK);
        b.fill(x + 2, 17, 2, 2, FOAM);
        for y in [5, 9] {
            b.fill(x + 1, y, 2, 1, HONEY);
        }
    }
    b.fill(16, 2, 1, 23, BIRCH);
    b.fill(17, 2, 12, 22, MOSS);
    for y in [3, 10, 17] {
        b.fill(18, y, 11, 6, PINE);
        for (x, paint) in [(19, POPPY), (23, FOAM), (26, HONEY)] {
            b.fill(x, y + 1, 2, 4, paint);
            b.fill(x, y + 2, 2, 1, LINEN);
        }
    }
    b.fill(1, 25, 30, 2, HONEY);
    b.fill(2, 28, 28, 2, WALNUT);
    b.fill(13, 28, 6, 1, BIRCH);
    b.tiles
}

// The three readable service-counter tiles share one front. Keep the
// adjoining fourth tile for the medic's first-aid box.
fn counter() -> Vec<Tile> {
    let mut b = Plate::new(32, 144, 8, 2);
    b.fill(0, 0, 64, 16, BARK);
    b.fill(1, 1, 62, 13, CEDAR);
    b.fill(1, 2, 62, 4, HONEY);
    b.fill(1, 7, 62, 7, WALNUT);
    b.fill(1, 13, 62, 1, BIRCH);
    // Two bait pails with metal lips and water under the lids.
    for (x, rim) in [(3, FOAM), (10, LINEN)] {
        b.fill(x, 1, 6, 9, BARK);
        b.fill(x + 1, 2, 4, 7, LAKE);
        b.fill(x + 1, 4, 1, 5, rim);
        b.fill(x, 3, 6, 1, rim);
    }
    b.fill(17, 3, 21, 10, BARK);
    b.fill(18, 4, 19, 8, PINE);
    b.sign(20, 5, &[0o65656, 0o25755, 0o72227, 0o72222]); // BAIT
    // Brass service bell.
    b.fill(40, 9, 8, 2, BARK);
    b.fill(41, 6, 6, 3, CEDAR);
    b.fill(42, 5, 4, 3, BIRCH);
    b.fill(43, 3, 2, 2, WALNUT);
    b.fill(40, 8, 8, 1, LINEN);
    b.fill(49, 1, 14, 12, BARK);
    b.fill(50, 2, 12, 10, OXBLOOD);
    b.fill(50, 2, 12, 4, POPPY);
    b.fill(55, 3, 2, 8, LINEN);
    b.fill(52, 6, 8, 2, LINEN);
    b.tiles
}
