//! Submerged spans have paired brass piles just visible above the surface.
//! Their silhouettes match the service bridge when it rises.
use super::super::super::art::pixels::FLOOR;
use super::super::{Block, floor};

pub(in crate::ice_broadcast::basin) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'B' => floor::stairs("SUB"),
        b'Y' => floor::stairs("DOCKS"),
        b'H' => floor::stairs("LIFT >"),
        b'X' => switch("LOCK", false),
        b'D' => switch("DRAIN", false),
        b'Z' => switch("CUT", false),
        b'A' => switch("START", false),
        b'V' => switch("CABLE", false),
        b'i' => switch("CUT", true),
        b'o' => switch("ON", true),
        b'q' => switch("SET", true),
        b'z' | b'~' | b'w' => pool(ch),
        b'f' | b'g' | b'j' | b't' => falls(ch),
        b'c' | b'h' | b'k' => transformer(ch),
        b'p' => pontoon(),
        _ => return None,
    })
}

pub(in crate::ice_broadcast::basin) fn switch(name: &str, on: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 31, 2);
    b.ink[..8].fill(if on { 5 } else { 2 });
    b.fill(3, 3, 26, 11, 3);
    b.word(16 - 2 * name.len(), 6, name, 0);
    for x in [5, 24] {
        b.fill(x, 15, 3, 13, 3);
        b.fill(x + 1, 16, 1, 10, 1);
    }
    for i in [9, 10, 13, 14] {
        b.ink[i] = if on { 5 } else { 3 };
    }
    b.fill(8, 15, 16, 14, 3);
    let y = if on { 16 } else { 21 };
    b.fill(9, y, 14, 6, 1);
    b.fill(10, y, 12, 1, 0);
    b
}

fn pool(ch: u8) -> Block {
    let mut b = Block::solid(4, 2);
    for (x, y) in [(3, 3), (18, 8), (9, 14), (21, 21), (1, 27)] {
        b.fill(x, y, 8, 1, 3);
        b.fill(x + 2, y - 1, 8, 1, 1);
        b.fill(x + 4, y - 1, 3, 1, 0);
    }
    if ch == b'w' {
        b.stamp(
            2,
            18,
            &["....111100......", "..11......11..11", "01..........01.."],
        );
        b.fill(24, 1, 4, 1, 1);
    }
    if ch == b'z' {
        for x in [0, 24] {
            b.ink[x / 8] = 2;
            b.rim(x, 0, 8, 8, 2);
            b.fill(x + 2, 2, 4, 2, 0);
        }
        for x in [9, 21] {
            for y in [2, 10, 18, 26] {
                b.fill(x, y, 2, 4, 3);
            }
        }
    }
    b
}

fn falls(ch: u8) -> Block {
    let mut b = Block::solid(4, 2);
    if ch == b't' {
        b.ink.fill(1);
        for y in [0, 16] {
            b.fill(0, y, 32, 2, 3);
            b.fill(0, y + 2, 32, 1, 1);
            b.fill(4, y + 4, 2, 2, 1);
            b.fill(28, y + 4, 2, 2, 1);
        }
        b.ink[4..8].fill(4);
        b.fill(0, 12, 32, 1, 1);
        return b;
    }
    for (i, drop) in [3, 12, 6, 1, 9, 2, 14, 5].into_iter().enumerate() {
        let x = i * 4;
        if ch == b'j' {
            b.fill(x, 0, 4, drop + 4, 1);
            b.fill(x, drop, 4, 5, 0);
            b.fill(x + 1, drop + 5, 2, 3, 1);
            b.dot(x + 3, drop + 10, 0);
            b.fill(x, 26 + i % 4, 3, 1, 1);
        } else {
            b.fill(x, 0, 3, 32, 1);
            b.fill(x + 1, drop, 1, 15, 0);
            b.fill(x, drop + 4, 1, 6, 0);
            b.dot(x + 1, drop + 17, 0);
        }
    }
    if ch == b'f' {
        b.ink[..8].fill(1);
        b.fill(0, 0, 32, 16, 3);
        b.fill(0, 2, 32, 5, 2);
        b.fill(0, 3, 32, 1, 0);
        for x in [0, 8, 16, 24] {
            b.fill(x, 8, 3, 8, 1);
        }
        b.fill(0, 16, 32, 2, 0);
    }
    b
}

fn transformer(ch: u8) -> Block {
    let mut b = Block::solid(1, 3);
    if ch == b'k' {
        b.fill(4, 0, 24, 32, 2);
        b.fill(5, 0, 2, 32, 1);
        b.fill(25, 0, 2, 32, 1);
        for y in [0, 16] {
            b.fill(8, y, 16, 4, 3);
            for n in 0..12 {
                b.fill(9 + n, y + n + 4, 3, 1, 1);
                b.fill(20 - n, y + n + 4, 3, 1, 3);
            }
        }
    } else if ch == b'h' {
        b.ink.fill(7);
        b.fill(0, 2, 32, 3, 1);
        for x in [2, 18] {
            b.fill(x + 3, 4, 6, 22, 2);
            for y in [6, 11, 16, 21] {
                b.fill(x, y, 12, 3, 1);
                b.fill(x + 2, y, 6, 1, 0);
            }
            b.rim(x, 25, 12, 7, 2);
        }
    } else {
        b.ink[4..12].fill(6);
        for x in (0..32).step_by(4) {
            b.fill(x, 5, 3, 22, 2);
            b.fill(x, 8, 3, 12, 1);
            b.fill(x, 9, 2, 5, 0);
        }
        for y in [2, 26] {
            b.fill(0, y, 32, 4, 2);
            b.fill(0, y + 1, 32, 1, 1);
        }
    }
    b
}

fn pontoon() -> Block {
    let mut b = Block::solid(0, 2);
    b.collision = [FLOOR; 4];
    for y in (0..32).step_by(8) {
        b.fill(0, y, 32, 7, 1);
        b.fill(0, y, 32, 1, 0);
        for x in [3, 28] {
            b.fill(x, y + 2, 2, 3, 3);
            b.dot(x, y + 2, 0);
        }
    }
    b
}
