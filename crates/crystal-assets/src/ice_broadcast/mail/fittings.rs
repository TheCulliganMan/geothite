//! Sorting frames, pneumatic tubes and chained deed boxes. Lift letters
//! stay readable without colour. The striped platform is the warp tile.
use super::super::art::{
    fixtures,
    pixels::{Block, FLOOR, LADDER, WALL},
};
use super::machines;

pub(super) fn draw(map: &str, key: u8) -> Block {
    match key {
        b'#' => Block::solid(1, 3),
        b'.' | b'~' | b',' | b'+' => paving(key),
        b':' | b'=' => girder(key == b':'),
        b'*' => light(),
        b'|' | b'!' => fixtures::riser(key == b'!', false),
        b'_' => fixtures::rail(),
        b'V' => fixtures::ceiling(),
        b'X' => fixtures::shutter(),
        b'U' => fixtures::stairs(b'U', false),
        b'1' | b'2' | b'3' => {
            let mut b = fixtures::stairs(b'A', false);
            b.fill(9, 4, 15, 7, 3);
            b.word(
                12,
                5,
                match key {
                    b'1' => "B2",
                    b'2' => "B3",
                    _ => "B4",
                },
                0,
            );
            b
        }
        b'A' | b'B' | b'C' | b'D' => lift(key),
        b'R' => mail(),
        b'K' => boxes(),
        b'S' | b'P' | b'Q' => desk(key),
        _ => machines::draw(map, key),
    }
}

fn paving(key: u8) -> Block {
    let mut b = fixtures::deck(b'.', false);
    if matches!(key, b'~' | b'+') {
        b.fill(0, 0, 32, 4, 2);
        b.fill(0, 0, 32, 1, 3);
        for x in [2, 18] {
            b.fill(x, 4, 9, 1, 0);
        }
    }
    if matches!(key, b',' | b'+') {
        b.fill(0, 0, 3, 32, 2);
        b.fill(0, 0, 1, 32, 3);
    }
    b
}

fn girder(vertical: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for i in 0..32 {
        for j in 0..32 {
            let shade = match j {
                2 | 26 => 0,
                3 | 4 | 27 | 28 => 1,
                8..=23 if i % 16 == 0 || j == 8 + i % 16 || j == 23 - i % 16 => 1,
                7..=24 => 2,
                _ => 3,
            };
            if vertical {
                b.dot(j, i, shade);
            } else {
                b.dot(i, j, shade);
            }
        }
    }
    b
}

fn light() -> Block {
    let mut b = fixtures::ceiling();
    b.ink[4..12].fill(4);
    b.rim(0, 8, 32, 16, 3);
    for x in [3, 17] {
        b.fill(x, 12, 12, 8, 2);
        b.fill(x, 13, 12, 6, 1);
        b.fill(x + 1, 14, 10, 2, 0);
    }
    b
}

pub(in crate::ice_broadcast) fn lift(key: u8) -> Block {
    let mut b = fixtures::deck(b'.', false);
    let (label, ink) = match key {
        b'A' => ("A", 4),
        b'B' => ("B", 2),
        b'C' => ("C", 7),
        b'E' => ("E", 3),
        _ => ("D", 5),
    };
    b.collision = [WALL, WALL, FLOOR, LADDER];
    b.ink[..8].fill(ink);
    b.rim(0, 0, 32, 16, 3);
    b.word(4, 6, "LIFT", 0);
    b.fill(21, 3, 8, 10, 1);
    b.word(24, 5, label, 3);
    for p in [10, 11, 14, 15] {
        b.ink[p] = ink;
    }
    b.rim(16, 16, 16, 16, 3);
    for i in 0..3 {
        for dx in 0..5 {
            let y = 19 + i * 3 + dx / 2;
            b.dot(23 - dx, y, 0);
            b.dot(24 + dx, y, 0);
        }
    }
    b
}

fn mail() -> Block {
    let mut b = Block::solid(6, 3);
    b.rim(0, 0, 32, 31, 2);
    for y in [5, 13, 21] {
        for (i, x) in [2, 12, 22].into_iter().enumerate() {
            b.fill(x, y, 8, 7, 3);
            if (y / 8 + i) % 3 == 0 {
                continue;
            }
            b.fill(x, y + 2, 7, 4, 1);
            b.fill(x, y + 2, 7, 1, 0);
            b.dot(x + 2, y + 3, 0);
            b.dot(x + 3, y + 4, 0);
            b.dot(x + 4, y + 3, 0);
        }
    }
    b.ink[8..12].fill(1);
    b
}

fn boxes() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 16] {
        for y in [0, 16] {
            b.rim(x, y, 16, 16, 2);
            b.fill(x + 3, y + 4, 9, 3, 3);
            b.fill(x + 4, y + 4, 7, 2, 0);
            b.fill(x + 5, y + 5, 4, 1, 1);
            b.fill(x + 6, y + 9, 4, 3, 1);
            b.fill(x + 7, y + 9, 2, 2, 3);
            b.dot(x + 7, y + 11, 3);
        }
    }
    b.ink[8..].fill(7);
    b
}

pub(in crate::ice_broadcast) fn desk(symbol: u8) -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(1, 3, 30, 27, 2);
    b.ink[4..12].fill(if symbol == b'P' { 3 } else { 2 });
    b.rim(3, 7, 26, 17, 3);
    match symbol {
        b'P' => {
            for x in [8, 20] {
                b.fill(x, 9, 4, 12, 1);
                b.fill(x + 1, 9, 2, 9, 0);
            }
            b.rim(6, 13, 20, 7, 1);
        }
        b'Q' => {
            b.rim(8, 10, 16, 10, 0);
            b.fill(10, 13, 12, 2, 2);
            b.fill(11, 16, 6, 1, 1);
        }
        _ => {
            b.fill(8, 10, 16, 11, 0);
            for (y, w) in [(12, 12), (15, 9), (18, 11)] {
                b.fill(10, y, w, 1, 2);
            }
        }
    }
    b
}
