//! Floor plates, steel partitions and the row of clerestory lamps.
use super::super::art::{
    fixtures,
    pixels::{Block, FLOOR},
};

// All markings are flush with the floor. A dark lip beneath each north or
// west partition separates an aisle from the machinery that casts the shadow.
pub(super) fn pavement(kind: u8) -> Block {
    let mut b = Block::solid(0, 1);
    b.collision = [FLOOR; 4];
    let shade = matches!(kind, b':' | b'+');
    let side = matches!(kind, b',' | b'+');
    b.fill(0, 0, 32, if shade { 7 } else { 1 }, 2);
    b.fill(0, 0, if side { 5 } else { 1 }, 32, 2);
    if shade {
        b.fill(0, 0, 32, 2, 3);
    }
    if side {
        b.fill(0, 0, 1, 32, 3);
    }
    for x in [7, 25] {
        b.dot(x, 28, 2);
    }
    if shade {
        for x in [7, 23] {
            b.fill(x, 0, 3, 3, 3);
            b.dot(x + 1, 4, 1);
        }
    }
    if side {
        b.fill(0, 0, 5, 32, 3);
        for y in (1..32).step_by(4) {
            b.fill(1, y, 4, 1, 2);
        }
        b.fill(5, 0, 1, 32, 2);
    }
    if kind == b'>' || kind == b'<' || kind == b'@' {
        for step in 0..2 {
            for i in 0..6 {
                let (x, y) = match kind {
                    b'>' => (20 - step * 7 - i, 15),
                    b'<' => (10 + step * 7 + i, 15),
                    _ => (15, 10 + step * 7 + i),
                };
                if kind == b'@' {
                    b.fill(x - i, y, 2, 2, 0);
                    b.fill(x + i, y, 2, 2, 0);
                } else {
                    b.fill(x, y - i, 2, 2, 0);
                    b.fill(x, y + i, 2, 2, 0);
                }
            }
        }
    }
    if kind == b'-' {
        for y in [5, 26] {
            b.fill(0, y, 32, 2, 2);
            b.fill(0, y, 19, 1, 0);
        }
    }
    if kind == b'I' {
        b.fill(0, 0, 7, 32, 3);
        for x in [1, 3, 5] {
            b.fill(x, 0, 1, 32, 2);
        }
        for y in [3, 26] {
            b.fill(0, y, 7, 2, 1);
        }
        b.fill(9, 0, 1, 26, 0);
    }
    b
}

pub(super) fn light() -> Block {
    let mut b = fixtures::ceiling();
    b.ink[4..12].fill(2);
    b.rim(0, 8, 32, 16, 3);
    b.fill(3, 11, 26, 8, 2);
    for x in [4, 17] {
        b.fill(x, 12, 11, 6, 1);
        b.fill(x, 13, 11, 3, 0);
    }
    b
}

// Ribbed steel bulkheads share a cap, a recessed centre and a kick plate.
// The exposed ends stop the pipe chase and the middle sections continue it.
pub(super) fn bulkhead(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    let down = matches!(key, b'D' | b'B');
    let y = if matches!(key, b'F' | b'B') { 0 } else { 7 };
    let end = if down { 32 } else { 24 };
    for x in [0, 26] {
        b.fill(x, y, 6, end - y, 2);
        b.fill(x + 1, y, 1, end - y, 1);
    }
    for x in [9, 17] {
        b.fill(x, y, 6, end - y, 2);
        b.fill(x + 1, y, 2, end - y, 1);
        for pos in [11, 19] {
            b.fill(x - 1, pos, 8, 3, 3);
            b.fill(x, pos + 1, 6, 1, 1);
        }
    }
    for i in [5, 6, 9, 10] {
        b.ink[i] = 6;
    }
    if y == 7 {
        b.fill(0, 0, 32, 8, 3);
        b.fill(0, 1, 32, 5, 2);
        b.fill(0, 1, 32, 1, 1);
        b.fill(0, 4, 32, 1, 1);
    }
    if !down {
        b.fill(0, 24, 32, 6, 2);
        b.fill(0, 24, 32, 1, 1);
        b.fill(0, 26, 32, 2, 3);
    }
    if key == b'K' || key == b'L' {
        b.ink[4..12].fill(1);
        for y in [8, 16] {
            b.fill(0, y, 32, 8, 3);
            b.fill(0, y + 1, 32, 5, 2);
            b.fill(0, y + 2, 32, 1, 1);
            b.fill(3, y, 4, 7, 3);
            b.fill(4, y + 1, 2, 5, 1);
        }
        if key == b'L' {
            b.ink[5..7].fill(2);
            b.ink[9..11].fill(2);
            b.rim(8, 8, 16, 16, 3);
            b.word(12, 13, "B5", 0);
        }
    }
    b
}

pub(super) fn signal() -> Block {
    let mut b = bulkhead(b'B');
    b.ink[5..7].fill(3);
    b.rim(5, 0, 22, 26, 3);
    b.rim(7, 2, 18, 22, 2);
    b.fill(8, 4, 16, 18, 3);
    b.stamp(
        11,
        6,
        &[
            "..111111..",
            ".11111111.",
            "1100011111",
            "1101111111",
            "1111111111",
            "1111111111",
            ".11111111.",
            "..111111..",
        ],
    );
    b.fill(12, 16, 8, 4, 2);
    b.fill(9, 25, 14, 4, 1);
    b.fill(13, 25, 6, 7, 2);
    b
}

pub(super) fn switch() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 31, 2);
    b.ink[..4].fill(2);
    b.fill(2, 2, 28, 6, 3);
    b.word(6, 2, "TOKEN", 0);
    b.ink[4..12].fill(3);
    b.fill(3, 9, 26, 14, 2);
    b.fill(4, 10, 24, 11, 1);
    b.rim(6, 12, 20, 8, 3);
    b.fill(9, 17, 14, 1, 2);
    for x in [5, 24] {
        b.fill(x, 24, 3, 3, 3);
        b.dot(x + 1, 25, 0);
    }
    b
}

// The middle of each conveyor route passes through a destination hood.
// The lettered slots sit above the same rollers as the adjoining belt.
pub(super) fn chute(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    b.fill(0, 0, 32, 3, 2);
    b.fill(0, 1, 32, 1, 1);
    b.ink[4..12].fill(if key == b'{' || key == b'}' { 4 } else { 6 });
    b.fill(0, 5, 32, 19, 2);
    b.fill(0, 8, 32, 1, 1);
    let edge = if key == b'(' || key == b'{' { 0 } else { 24 };
    b.rim(edge, 2, 8, 28, 2);
    let x = if edge == 0 { 8 } else { 0 };
    b.rim(x, 9, 24, 13, 3);
    b.word(
        x + 4,
        13,
        match key {
            b'(' => "CITY",
            b'{' => "AIR",
            _ => "MAIL",
        },
        0,
    );
    for p in (0..32).step_by(4) {
        b.fill(p, 25, 3, 5, 2);
        b.fill(p, 25, 1, 5, 1);
    }
    b
}

pub(super) fn aerial(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 27] {
        b.fill(x, 0, 5, 32, 2);
        b.fill(x + 1, 0, 1, 32, 1);
    }
    for x in [8, 20] {
        b.fill(x, 0, 4, 32, 2);
        b.fill(x, 0, 1, 32, 1);
    }
    b.ink[1..3].fill(4);
    b.ink[5..7].fill(4);
    b.ink[9..11].fill(4);
    b.ink[13..15].fill(4);
    for i in 0..4 {
        let y = i * 8;
        for x in 0..14 {
            let p = if i % 2 == 0 { x } else { 13 - x };
            for shade in 0..2 {
                b.dot(9 + x, y + p / 2 + shade, shade as u8);
            }
        }
    }
    if key == b'Y' {
        b.ink[4..12].fill(2);
        b.rim(2, 8, 28, 16, 3);
        b.stamp(
            7,
            11,
            &[
                "..0............0..",
                ".0..0........0..0.",
                "0..0....00....0..0",
                "0.0....0000....0.0",
                "0.0....0000....0.0",
                "0..0....00....0..0",
                ".0..0...00...0..0.",
                "..0....0000....0..",
                ".......0000.......",
            ],
        );
    }
    b
}
