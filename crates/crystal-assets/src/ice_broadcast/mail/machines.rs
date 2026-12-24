//! Fixtures on the three retired mail floors. A pair of blocks in each
//! direction shares one drawing surface for the dynamo and strongroom.
use super::super::art::pixels::Block;
use super::{EXCHANGE, SORTING, VAULT};

pub(super) fn draw(map: &str, key: u8) -> Block {
    match (map, key) {
        (SORTING, b'H') => freight(),
        (SORTING, b'f') => sorter(),
        (SORTING, _) => conveyor(key),
        (EXCHANGE, b'b') => distributor(),
        (EXCHANGE, b'a' | b'T') => pipes(key == b'T'),
        (VAULT, b'a' | b'b') => archive(key == b'a'),
        (EXCHANGE | VAULT, b'w'..=b'z') => {
            let quadrant = usize::from(key - b'w');
            let mut b = Block::solid(1, 3);
            for y in 0..32 {
                for x in 0..32 {
                    let u = x + 32 * (quadrant % 2);
                    let v = y + 32 * (quadrant / 2);
                    let (ink, shade) = if map == VAULT {
                        safe(u, v)
                    } else {
                        transformer(u, v)
                    };
                    b.ink[y / 8 * 4 + x / 8] = ink;
                    b.dot(x, y, shade);
                }
            }
            b
        }
        _ => unreachable!("unknown mail machine"),
    }
}

fn freight() -> Block {
    let mut b = super::fittings::bay();
    b.ink[4..12].fill(6);
    for (x, w) in [(1, 18), (20, 11)] {
        b.fill(x, 9, w, 14, 2);
        b.fill(x, 9, w, 3, 1);
        b.fill(x + 1, 9, w - 2, 1, 0);
        b.fill(x + 1, 20, w - 2, 2, 1);
        b.fill(x + 2, 9, 2, 13, 1);
        b.fill(x + w - 4, 9, 2, 13, 1);
    }
    b.fill(7, 13, 7, 5, 0);
    b.fill(8, 15, 4, 1, 2);
    b
}

fn envelope(b: &mut Block) {
    b.rim(8, 10, 16, 12, 0);
    for i in 0..6 {
        for x in [10 + i, 21 - i] {
            b.dot(x, 12 + i, 2);
            if i < 4 {
                b.dot(x, 20 - i, 1);
            }
        }
    }
}

fn conveyor(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    for i in 0..32 {
        for j in 0..32 {
            let shade = match j {
                1 | 26 => 0,
                2 | 3 | 27 => 1,
                6..=24 => [2, 1, 2, 3, 3, 3, 3, 3][i % 8],
                29 if i % 8 < 3 => 1,
                _ => 3,
            };
            if key == b'e' {
                b.dot(j, i, shade);
            } else {
                b.dot(i, j, shade);
            }
        }
    }
    match key {
        b'a' | b'd' => {
            let x = if key == b'a' { 0 } else { 24 };
            b.rim(x, 0, 8, 31, 2);
            for y in [4, 25] {
                b.fill(x + 3, y, 2, 2, 3);
            }
            for n in [8, 12, 16] {
                for i in 0..9 {
                    b.dot(n + i.min(8 - i), 11 + i, 0);
                }
            }
        }
        b'c' => {
            for i in [5, 6, 9, 10] {
                b.ink[i] = 2;
            }
            b.rim(8, 8, 16, 16, 1);
            b.fill(10, 14, 13, 3, 0);
            b.fill(14, 9, 3, 14, 0);
            b.fill(10, 20, 13, 3, 2);
            b.fill(14, 20, 3, 3, 1);
        }
        _ => envelope(&mut b),
    }
    b
}

fn sorter() -> Block {
    let mut b = Block::solid(6, 3);
    b.rim(0, 0, 32, 31, 2);
    b.ink[4..12].fill(1);
    b.fill(3, 9, 26, 13, 3);
    b.fill(3, 9, 26, 1, 1);
    envelope(&mut b);
    b.fill(5, 25, 22, 3, 3);
    b.fill(6, 25, 20, 1, 1);
    for x in [5, 9, 23] {
        b.fill(x, 4, 3, 2, 0);
    }
    b
}

fn pipes(vertical: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for i in 0..32 {
        for j in 0..32 {
            let shade = match (i, j % 16) {
                (0 | 5, _) => 3,
                (1, 2..=13) => 0,
                (2..=4, 1..=14) => 1,
                (_, 4 | 7..=9) => 1,
                (_, 5..=6) => 0,
                (_, 3 | 10..=12) => 2,
                _ => 3,
            };
            if vertical {
                b.dot(j, i, shade);
            } else {
                b.dot(i, j, shade);
            }
        }
    }
    for n in 0..8 {
        b.ink[if vertical { n / 2 * 4 + n % 2 } else { n }] = 6;
    }
    b
}

fn distributor() -> Block {
    let mut b = Block::solid(1, 3);
    // Twin inlets continue the pair of services into the valve body.
    for x in [3, 19] {
        b.fill(x, 0, 10, 32, 2);
        b.fill(x + 1, 0, 5, 32, 1);
        b.fill(x + 2, 0, 2, 32, 0);
        b.fill(0, x, 32, 10, 2);
        b.fill(0, x + 1, 32, 5, 1);
        b.fill(0, x + 2, 32, 2, 0);
    }
    b.ink[0..4].fill(6);
    b.ink[4] = 6;
    b.ink[7] = 6;
    b.rim(5, 5, 22, 22, 2);
    for i in [5, 6, 9, 10] {
        b.ink[i] = 2;
    }
    b.fill(8, 8, 16, 16, 3);
    for y in 0..16 {
        for x in 0..16 {
            let u = 2 * x as i32 - 15;
            let v = 2 * y as i32 - 15;
            let r = u * u + v * v;
            if r <= 240 && (r > 125 || u.abs() < 3 || v.abs() < 3) {
                b.dot(8 + x, 8 + y, u8::from(u + v > -5) + u8::from(v > 9));
            }
        }
    }
    b.rim(13, 13, 6, 6, 2);
    b
}

fn archive(tall: bool) -> Block {
    let mut b = super::fittings::bay();
    if tall {
        // Vertical lock bars carry through adjoining storage levels.
        for x in [0, 24] {
            for (offset, w, s) in [(0, 8, 3), (1, 6, 2), (2, 3, 1), (2, 1, 0)] {
                b.fill(x + offset, 0, w, 32, s);
            }
            for y in [6, 22] {
                b.fill(x, y, 8, 4, 3);
                b.fill(x + 1, y + 1, 6, 2, 1);
            }
        }
        for y in [9, 16] {
            b.fill(9, y, 14, 6, 2);
            b.fill(9, y, 14, 1, 1);
            b.fill(13, y + 2, 6, 2, 3);
            b.fill(14, y + 2, 4, 1, 0);
        }
    } else {
        b.ink[4..12].fill(6);
        for (x, w, y) in [(0, 5, 10), (6, 3, 13), (10, 6, 9), (18, 3, 12), (22, 7, 11)] {
            b.fill(x, y, w, 24 - y, 2);
            b.fill(x, y, w, 3, 1);
            b.fill(x, y + 1, w, 1, 0);
            b.fill(x, 20, w, 2, 1);
        }
        b.fill(30, 8, 2, 16, 1);
    }
    b
}

fn transformer(x: usize, y: usize) -> (u8, u8) {
    let side = x.min(63 - x);
    let end = y.min(63 - y);
    if end < 8 {
        let shade = match (end, x % 8) {
            (1, _) => 0,
            (2..=3, _) | (5, 2..=5) => 1,
            _ => 3,
        };
        return (1, shade);
    }
    if side < 8 {
        return (1, [3, 1, 0, 1, 2, 3, 1, 3][side]);
    }
    if side < 24 {
        let shade = match (y % 8, side) {
            (0 | 7, 11..=20) => 2,
            (1, 10..=21) | (2..=4, 11..=13) => 0,
            (2..=4, 9..=21) => 1,
            (5..=6, 10..=22) => 2,
            _ => 3,
        };
        return (2, shade);
    }
    let arc = [0, 0, 1, 2, 2, 3, 4, 5, 2, 2, 3, 3, 4, 5, 5, 6][y % 16];
    let lead = if y % 32 < 16 { 28 + arc } else { 34 - arc };
    let shade = match (end, x.abs_diff(lead), side) {
        (8..=10, _, _) => 1,
        (_, 0..=1, _) => 0,
        (_, 2..=3, _) | (_, _, 25) => 1,
        (_, _, 26..=31) => 2,
        _ => 3,
    };
    (4, shade)
}

fn safe(x: usize, y: usize) -> (u8, u8) {
    let dx = x as i32 - 32;
    let dy = y as i32 - 32;
    let r = dx * dx + dy * dy;
    let light = u8::from(dx + dy > -8) + u8::from(dx + dy > 15);
    let side = x.min(63 - x);
    let end = y.min(63 - y);
    let ink = if side >= 16 && end >= 16 { 2 } else { 1 };
    let shade = match r {
        0..=12 => light,
        13..=24 => 3,
        25..=135 if dx.abs() < 2 || (dy.abs() * 2 - dx.abs()).abs() <= 2 => 1,
        25..=135 => 3,
        136..=209 => light,
        210..=256 => 3,
        257..=440 => 2,
        441..=483 => 3,
        484..=660 if dx.abs() < 2 || dy.abs() < 2 || (dx.abs() - dy.abs()).abs() < 2 => 3,
        484..=660 => light,
        661..=715 => 3,
        716..=840 => light,
        _ if side <= 8 && (12..=21).contains(&end) => [3, 0, 1, 2, 2][end % 5],
        _ if side.min(end) == 1 => 0,
        _ if side.min(end) == 2 => 1,
        _ if side < 4 || end < 4 => 3,
        _ if (5..=7).contains(&side) && (5..=7).contains(&end) => 0,
        _ => 2,
    };
    (ink, shade)
}
