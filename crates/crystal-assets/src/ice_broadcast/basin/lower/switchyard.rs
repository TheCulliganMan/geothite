//! Copper feed rails enter a bank of oil-cooled transformers. A pair of
//! porcelain stand-offs and their discharge share a continuous centre line.
use super::super::Block;
use super::equipment;

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'b' | b'B' => arc(ch == b'B'),
        b'A' | b'C' => electrode(ch == b'C'),
        b'D' | b'E' | b'F' => tank(ch),
        b't' | b'q' => bar(ch == b'q'),
        _ => return equipment::draw(ch),
    })
}

fn electrode(right: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.ink[..12].fill(7);
    let x = if right { 20 } else { 6 };
    b.fill(x, 5, 6, 21, 2);
    for y in [8, 13, 18] {
        b.fill(x - 3, y, 12, 4, 2);
        b.fill(x - 3, y, 12, 2, 1);
        b.fill(x - 1, y, 5, 1, 0);
    }
    b.rim(x - 5, 1, 16, 6, 2);
    b.rim(x - 6, 23, 18, 9, 2);
    let feed = if right { 0 } else { 15 };
    b.fill(feed, 10, 17, 9, 2);
    b.fill(feed, 12, 17, 4, 1);
    b.fill(feed, 13, 17, 2, 0);
    b.fill(if right { 14 } else { 15 }, 6, 3, 15, 1);
    b.fill(0, 30, 32, 2, 1);
    b
}

fn arc(fork: bool) -> Block {
    let mut b = Block::solid(7, 3);
    let profile = if fork {
        [
            14, 13, 10, 7, 11, 15, 19, 16, 14, 17, 15, 12, 10, 13, 15, 14,
        ]
    } else {
        [14, 12, 11, 14, 18, 21, 19, 14, 10, 7, 9, 12, 15, 17, 16, 14]
    };
    for (i, y) in profile.into_iter().enumerate() {
        let x = i * 2;
        b.fill(x, y - 5, 2, 11, 2);
        b.fill(x, y - 2, 2, 5, 1);
        b.fill(x, y - 1, 2, 3, 0);
    }
    if fork {
        for (i, y) in [20, 21, 22, 22, 22, 21, 20, 20, 20, 20, 21, 22, 23, 24, 25]
            .into_iter()
            .enumerate()
        {
            b.dot(12 + i, y, 1);
        }
    }
    b.ink[12..].fill(1);
    b.fill(0, 30, 32, 2, 1);
    b
}

fn tank(part: u8) -> Block {
    let mut b = Block::solid(1, 3);
    b.fill(0, 0, 32, 30, 2);
    b.fill(0, 1, 32, 2, 1);
    b.fill(0, 27, 32, 2, 1);
    for x in (0..32).step_by(4) {
        b.fill(x, 5, 3, 20, 3);
        b.fill(x + 1, 5, 2, 18, 1);
        b.fill(x + 1, 6, 1, 3, 0);
    }
    if part == b'E' {
        b.ink[5..7].fill(2);
        b.ink[9..11].fill(2);
        b.rim(8, 8, 16, 16, 3);
        b.stamp(
            11,
            10,
            &[
                ".....1111.",
                "....1111..",
                "...1111...",
                "..1111....",
                ".1111.....",
                "1111111111",
                "111111111.",
                ".....111..",
                "....111...",
                "...111....",
                "...11.....",
                "..1.......",
            ],
        );
    } else {
        let x = if part == b'D' { 0 } else { 24 };
        for i in 0..4 {
            b.ink[x / 8 + i * 4] = 6;
        }
        b.fill(x, 0, 8, 32, 3);
        b.fill(x + 1, 0, 6, 32, 2);
        b.fill(x + 2, 0, 2, 32, 0);
        for y in [4, 22] {
            b.fill(x, y, 8, 5, 3);
            b.fill(x + 1, y + 1, 6, 2, 1);
        }
    }
    b
}

fn bar(joint: bool) -> Block {
    let mut b = Block::solid(6, 3);
    for y in [3, 14, 25] {
        b.fill(0, y, 32, 5, 2);
        b.fill(0, y, 32, 3, 1);
        b.fill(0, y + 1, 32, 1, 0);
    }
    if joint {
        for i in 0..4 {
            b.ink[i * 4 + 1..i * 4 + 3].fill(1);
        }
        b.fill(10, 0, 12, 32, 3);
        b.fill(11, 0, 10, 32, 2);
        for y in [1, 12, 23] {
            b.rim(8, y, 16, 8, 2);
            b.fill(14, y + 3, 4, 3, 3);
            b.fill(14, y + 3, 4, 1, 0);
        }
    }
    b
}
