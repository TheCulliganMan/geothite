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
        b'.' | b'~' | b',' | b'+' | b'-' | b'l' | b'r' | b'i' | b'h' | b'n' => paving(key),
        b':' | b'=' => girder(key == b':'),
        b'*' | b'M' => light(map, key),
        b'|' | b'!' => fixtures::riser(key == b'!', true),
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
        b'R' | b'K' => storage(key),
        b'S' | b'P' | b'Q' => desk(key),
        _ => machines::draw(map, key),
    }
}

fn paving(key: u8) -> Block {
    let mut b = Block::solid(0, 1);
    b.collision = [FLOOR; 4];
    // Wide cast plates with sunken joints and a lit lip at the loading edge.
    b.fill(0, 0, 32, 1, 2);
    b.fill(0, 1, 1, 31, 2);
    b.fill(2, 2, 2, 1, 2);
    b.fill(28, 30, 2, 1, 2);
    if matches!(key, b'~' | b'+') {
        b.fill(0, 0, 32, 7, 2);
        b.fill(0, 0, 32, 3, 3);
        for x in [5, 21] {
            b.fill(x, 3, 5, 2, 3);
        }
    }
    if matches!(key, b',' | b'+') {
        b.fill(0, 0, 5, 32, 2);
        b.fill(0, 0, 2, 32, 3);
    }
    match key {
        b'h' | b'n' => {
            for i in 0..32 {
                let grille = if i % 4 < 2 { 2 } else { 3 };
                for (j, s) in [2, 3, 1, grille, grille, grille, grille, 3]
                    .into_iter()
                    .enumerate()
                {
                    if key == b'h' {
                        b.dot(i, 16 + j, s);
                    } else {
                        b.dot(16 + j, i, s);
                    }
                }
            }
        }
        b'-' | b'l' | b'r' | b'i' => {
            for edge in [5, 26] {
                for n in [2, 18] {
                    if key == b'i' {
                        b.fill(edge, n, 1, 10, 0);
                    } else {
                        b.fill(n, edge, 10, 1, 0);
                    }
                }
            }
            if key != b'-' {
                for j in 0..10 {
                    for n in [11, 16] {
                        let p = n + j.min(9 - j);
                        match key {
                            b'r' => b.fill(p, 11 + j, 2, 1, 0),
                            b'l' => b.fill(30 - p, 11 + j, 2, 1, 0),
                            _ => b.fill(11 + j, 30 - p, 1, 2, 0),
                        }
                    }
                }
            }
        }
        _ => {}
    }
    b
}

fn girder(vertical: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for i in 0..32 {
        for j in 0..32 {
            let shade = match j {
                2 | 10 => 0,
                3 | 4 | 11 | 12 | 26 => 1,
                14..=22 if i % 8 < 2 => 3,
                14..=22 if i % 8 == 2 => 1,
                5..=7 | 13..=24 | 27..=28 => 2,
                _ => 3,
            };
            if vertical {
                b.dot(j, i, shade);
            } else {
                b.dot(i, j, shade);
            }
        }
    }
    if vertical {
        for i in 0..4 {
            b.ink[i * 4 + 1] = 6;
        }
    } else {
        b.ink[4..8].fill(6);
    }
    b
}

fn light(map: &str, key: u8) -> Block {
    let mut b = fixtures::ceiling();
    b.ink[4..12].fill(2);
    b.rim(0, 8, 32, 16, 3);
    if key == b'M' {
        let name = match map {
            super::SORTING => "SORT",
            super::EXCHANGE => "TUBES",
            _ => "VAULT",
        };
        b.word(16 - name.len() * 2, 14, name, 0);
        return b;
    }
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

// All shelving sits on the same continuous steel lintel and sill. A
// recessed opening above a solid kick plate links adjacent bays together.
pub(super) fn bay() -> Block {
    let mut b = Block::solid(1, 3);
    for (y, h, s) in [(1, 1, 0), (2, 3, 1), (5, 2, 2), (24, 1, 1), (25, 4, 2)] {
        b.fill(0, y, 32, h, s);
    }
    for x in [1, 17] {
        b.fill(x, 2, 2, 2, 2);
        b.fill(x + 2, 26, 10, 1, 3);
        b.fill(x + 2, 27, 4, 1, 1);
    }
    b
}

fn storage(key: u8) -> Block {
    let mut b = bay();
    if key == b'R' {
        b.ink[4..12].fill(6);
        for y in [8, 16] {
            for x in [0, 8, 16, 24] {
                b.fill(x, y, 1, 8, 2);
                b.fill(x, y + 7, 8, 1, 1);
                if (x + y) % 24 != 0 {
                    b.fill(x + 1, y + 2, 6, 5, 1);
                    b.fill(x + 1, y + 2, 6, 1, 0);
                    b.stamp(x + 2, y + 3, &["2..2", ".22."]);
                }
            }
        }
    } else {
        b.ink[4..12].fill(7);
        for x in [0, 16] {
            b.rim(x, 8, 16, 16, 2);
            b.fill(x + 3, 12, 10, 4, 3);
            b.fill(x + 4, 12, 8, 2, 0);
            b.fill(x + 5, 13, 5, 1, 1);
            b.fill(x + 6, 18, 4, 3, 1);
            b.fill(x + 7, 18, 2, 2, 3);
            b.dot(x + 7, 20, 3);
        }
    }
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
