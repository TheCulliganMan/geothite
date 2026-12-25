//! Sight lines through the two conduits and the settling basins. Live tiles
//! use the same mounting points as the broken span or valve they replace.

use super::super::lower::equipment;
use super::super::{Block, floor};

pub(super) fn fork(ch: u8) -> Option<Block> {
    Some(match ch {
        b'W' => floor::stairs("WEST"),
        b'E' => floor::stairs("EAST"),
        b'B' => floor::stairs("FALLS"),
        b'C' => floor::stairs("LOCKS"),
        b'V' | b'F' => gauge("WEST", ch == b'F'),
        b'A' | b'G' => gauge("EAST", ch == b'G'),
        _ => return common(ch),
    })
}

pub(super) fn narrows(ch: u8) -> Option<Block> {
    Some(match ch {
        b'W' | b'E' => floor::stairs("FALLS"),
        b'a' | b'b' => collar(ch == b'b'),
        b'Q' => supplies(),
        _ => return common(ch),
    })
}

pub(super) fn falls(ch: u8) -> Option<Block> {
    Some(match ch {
        b'm' => fish_run(false),
        b'u' => fish_run(true),
        b'B' => floor::stairs("FORK"),
        b'W' | b'F' => wheel(ch == b'F'),
        b'E' | b'G' => equipment::switch("FISH", ch == b'G'),
        _ => return common(ch),
    })
}

pub(super) fn locks(ch: u8) -> Option<Block> {
    Some(match ch {
        b'R' | b'F' => equipment::switch("REEDS", ch == b'F'),
        b'L' | b'G' => equipment::switch("LAKE", ch == b'G'),
        b'd' => {
            let mut b = equipment::draw(b'w')?;
            b.ink.fill(6);
            b
        }
        b's' => grate(),
        _ => return common(ch),
    })
}

fn common(ch: u8) -> Option<Block> {
    Some(match ch {
        b'D' => notice(),
        b'v' => overhang(),
        b'+' => rock(),
        b'~' | b'w' => water(ch == b'w'),
        b'r' => main_pipe(),
        b'm' => reeds(),
        // Keep each returning ladder's dry upper half clear for arrivals.
        b'U' => floor::stairs("LIFT"),
        _ => return equipment::draw(ch),
    })
}

fn notice() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [4, 24] {
        b.fill(x, 4, 4, 26, 2);
        b.fill(x, 6, 1, 23, 0);
    }
    b.rim(0, 2, 32, 23, 2);
    b.ink[5..7].fill(2);
    b.ink[9..11].fill(2);
    b.fill(8, 8, 16, 14, 0);
    for (y, width) in [(10, 9), (13, 12), (16, 11), (19, 6)] {
        b.fill(10, y, width, 1, 2);
    }
    b
}

fn gauge(side: &str, high: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 32, 2);
    b.fill(4, 3, 24, 26, 3);
    b.ink[..8].fill(if high { 5 } else { 2 });
    b.word(8, 5, side, 0);
    b.ink[9..11].fill(4);
    b.ink[13..15].fill(4);
    let top = if high { 14 } else { 25 };
    b.fill(10, top, 12, 29 - top, 1);
    b.fill(9, top - 1, 14, 2, 0);
    for y in [14, 18, 22, 26] {
        b.fill(5, y, 3, 1, 0);
        b.fill(24, y, 3, 1, 0);
    }
    b
}

fn main_pipe() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 24] {
        b.fill(x + 2, 0, 4, 32, 2);
        b.fill(x + 2, 0, 1, 32, 1);
    }
    for row in 0..4 {
        b.ink[row * 4 + 1] = 6;
        b.ink[row * 4 + 2] = 6;
    }
    b.fill(8, 0, 16, 32, 2);
    b.fill(9, 0, 9, 32, 1);
    b.fill(11, 0, 2, 32, 0);
    b.fill(21, 0, 1, 32, 1);
    b.rim(6, 24, 20, 6, 2);
    b
}

// A pair of bolted sleeves spans the screen between the two tunnels.
fn collar(right: bool) -> Block {
    let mut b = main_pipe();
    b.fill(if right { 0 } else { 16 }, 6, 16, 20, 3);
    b.fill(if right { 0 } else { 16 }, 8, 16, 16, 1);
    b.fill(if right { 0 } else { 16 }, 10, 16, 2, 0);
    b.rim(4, 3, 24, 26, 3);
    for x in [6, 23] {
        for y in [6, 23] {
            b.fill(x, y, 3, 2, 1);
            b.dot(x, y, 0);
        }
    }
    b.ink[5..7].fill(4);
    b.ink[9..11].fill(4);
    b.fill(9, 11, 14, 10, 2);
    b.fill(11, 9, 10, 14, 2);
    b.fill(12, 13, 8, 6, 1);
    b.fill(12, 12, 5, 2, 0);
    b
}

fn supplies() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(1, 8, 30, 22, 1);
    b.rim(9, 3, 14, 6, 3);
    b.ink[4..12].fill(3);
    b.fill(4, 11, 24, 13, 0);
    b.fill(10, 15, 12, 4, 1);
    b.fill(14, 12, 4, 10, 1);
    b
}

fn wheel(open: bool) -> Block {
    let mut b = main_pipe();
    for row in 0..4 {
        b.ink[4 * row + 1] = if open { 5 } else { 2 };
        b.ink[4 * row + 2] = if open { 5 } else { 2 };
    }
    for y in 2..30usize {
        for x in 2..30usize {
            let r = x.abs_diff(16).pow(2) + y.abs_diff(16).pow(2);
            if (86..=178).contains(&r) || r <= 86 && (x.abs_diff(16) < 2 || y.abs_diff(16) < 2) {
                b.dot(
                    x,
                    y,
                    if r > 150 {
                        3
                    } else if y < 12 {
                        0
                    } else {
                        1
                    },
                );
            }
        }
    }
    b.rim(12, 12, 9, 9, 2);
    b
}

// Broken reflections between reed stems. On opening the lake return the
// brown pools below the screens clear to the same blue as the lake.
fn reeds() -> Block {
    let mut b = Block::solid(4, 2);
    b.ink[..12].fill(5);
    b.fill(0, 0, 32, 24, 3);
    for (x, tip) in [(2, 6), (7, 10), (12, 1), (18, 7), (23, 3), (28, 9)] {
        b.fill(x, tip, 2, 24 - tip, 1);
        b.fill(x, tip, 1, 6, 0);
        for y in 0..9 {
            b.fill(x + 2 - y / 4, 13 + y, 2, 1, 2);
        }
        b.fill(x - 1, 24 + tip % 4, 4, 1, 1);
    }
    b.fill(8, 30, 9, 1, 3);
    b
}

fn grate() -> Block {
    let mut b = Block::solid(1, 3);
    for x in (1..32).step_by(4) {
        b.fill(x, 0, 2, 32, 2);
        b.fill(x, 0, 1, 32, 1);
    }
    for y in [2, 23] {
        b.fill(0, y, 32, 6, 2);
        b.fill(0, y + 1, 32, 1, 0);
        b.fill(8, y + 2, 3, 2, 3);
    }
    b
}

// Calm stretches sit in shadow. The brightest crests belong at the falls.
fn water(ripple: bool) -> Block {
    let mut b = Block::solid(4, 2);
    if ripple {
        b.fill(6, 7, 5, 1, 1);
        b.fill(11, 8, 8, 1, 3);
        b.fill(19, 7, 3, 1, 1);
        b.fill(20, 25, 6, 1, 1);
    } else {
        b.fill(1, 20, 7, 1, 3);
        b.fill(6, 19, 6, 1, 1);
        b.fill(22, 5, 5, 1, 3);
    }
    b
}

fn overhang() -> Block {
    let mut b = water(false);
    b.ink[..4].fill(1);
    b.fill(0, 0, 32, 13, 3);
    b.fill(0, 0, 32, 4, 2);
    b.fill(0, 1, 32, 1, 1);
    for x in [2, 26] {
        b.fill(x, 0, 4, 7, 1);
        b.fill(x, 0, 1, 7, 0);
        b.dot(x + 2, 4, 3);
    }
    b.fill(6, 12, 17, 1, 2);
    b
}

fn rock() -> Block {
    let mut b = water(true);
    b.ink[..12].fill(1);
    for (y, (x, w)) in [(9, 8), (6, 17), (3, 21), (1, 28), (1, 29), (6, 25)]
        .into_iter()
        .enumerate()
    {
        b.fill(0, y * 4, 32, 4, 3);
        b.fill(x, y * 4, w, 4, 2);
        b.fill(x, y * 4, w / 3, 3, 1);
        b.fill(x + w / 3, y * 4, 1, 4, 3);
    }
    b.fill(3, 25, 10, 1, 1);
    b.fill(13, 26, 14, 1, 3);
    b
}

// The fish run has concrete cheeks and descending pools. The free-flowing
// version keeps the same banks, with a crest over each step.
fn fish_run(flowing: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 24] {
        b.fill(x + 1, 0, 6, 32, 2);
        b.fill(x + 2, 0, 2, 32, 1);
        b.fill(x + 2, 0, 1, 32, 0);
    }
    for y in [0, 16] {
        let row = y / 2;
        b.ink[row + 1..row + 3].fill(if flowing { 4 } else { 6 });
        b.ink[row + 5..row + 7].fill(4);
        b.fill(8, y, 16, 14, 2);
        b.fill(8, y, 16, 3, 1);
        b.fill(8, y, 16, 1, 0);
        if flowing {
            b.fill(10, y, 12, 16, 1);
            for (x, len) in [(11, 8), (13, 5), (16, 9), (20, 4)] {
                b.fill(x, y, 1, len, 0);
            }
            b.fill(12, y + 12, 6, 1, 0);
        } else {
            b.fill(8, y + 4, 16, 6, 3);
            b.fill(14, y + 10, 6, 1, 1);
        }
    }
    b
}
