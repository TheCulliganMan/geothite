//! The pale concrete switch deck forms the continuous dry route. Dropped
//! spans show only their bronze bolt heads above the black water.
use super::{Block, FLOOR, WALL, floor, patch};

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'U' => floor::stairs("LIFT"),
        b'L' => floor::stairs("LIFT >"),
        b'X' => control("LOCK", false),
        b'Z' => control("E CUT", false),
        b'A' => control("W START", false),
        b'F' => control("WINCH", false),
        b'D' => control("DRAIN", false),
        b'o' => control("W ON", true),
        b'i' => control("E OFF", true),
        b'N' => sign("DAM", 4),
        b'S' => sign("WEST", 7),
        b'G' => sign("MAP B2", 2),
        b'T' => sign("DOCKS", 6),
        b'-' | b':' | b'.' | b'%' | b'M' => deck(ch),
        b'K' | b'k' | b'H' => pipe(ch),
        b'E' | b'e' => field(ch),
        b'I' | b'0' => capacitor(ch == b'I'),
        _ => return None,
    })
}

// Cooling fins between the steel clamps of a copper oil tank. The arcs
// stay on the bus above the tank, clear of the walkable switch faces.
fn capacitor(clamp: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for i in 0..16 {
        match (i / 4, i % 4) {
            (0, _) => patch(
                &mut b,
                i,
                1,
                [
                    "33333333", "11111111", "00000000", "11111111", "22232222", "22222222",
                    "33333333", "33333333",
                ],
            ),
            (3, _) => patch(
                &mut b,
                i,
                1,
                [
                    "33333333", "11111111", "12222222", "22222222", "33333333", "33333333",
                    "33333333", "33333333",
                ],
            ),
            (_, 1 | 2) if clamp => patch(
                &mut b,
                i,
                1,
                [
                    "30111223", "30111223", "30111223", "30111223", "30111223", "30111223",
                    "30111223", "30111223",
                ],
            ),
            (1, _) => patch(
                &mut b,
                i,
                6,
                [
                    "33333333", "22132213", "11131113", "10131013", "10131013", "11131113",
                    "11131113", "11131113",
                ],
            ),
            _ => patch(
                &mut b,
                i,
                6,
                [
                    "11131113", "11131113", "11131113", "21132113", "22132213", "22232223",
                    "22232223", "33333333",
                ],
            ),
        }
    }
    b
}

fn sign(text: &str, ink: u8) -> Block {
    let mut b = Block::solid(1, 3);
    b.ink[4..12].fill(ink);
    b.fill(0, 2, 32, 3, 2);
    b.fill(0, 6, 32, 1, 1);
    b.fill(0, 9, 32, 2, 1);
    b.fill(0, 22, 32, 1, 1);
    b.fill(0, 25, 32, 4, 2);
    b.fill(0, 25, 32, 1, 1);
    b.word(16 - 2 * text.len(), 11, text, 0);
    b
}

fn control(text: &str, done: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.ink[..4].fill(2);
    b.word(16 - 2 * text.len(), 2, text, 0);
    b.fill(0, 8, 32, 1, 0);
    for x in [0, 24] {
        b.fill(x, 9, 8, 21, 2);
        b.fill(x + 2, 11, 4, 16, 3);
        b.fill(x + 3, 12, 2, 13, 1);
    }
    for i in [5, 6, 9, 10, 13, 14] {
        b.ink[i] = if done { 5 } else { 3 };
    }
    let y = if done { 11 } else { 18 };
    let face = if text.ends_with("OFF") { 2 } else { 1 };
    b.fill(9, y, 14, 9, face);
    b.fill(10, y, 12, 1, 0);
    b.fill(10, y + 7, 12, 2, 2);
    b
}

fn deck(ch: u8) -> Block {
    let mut b = Block::solid(0, 1);
    b.collision = [FLOOR; 4];
    for x in [0, 8, 16, 24] {
        if ch == b'-' {
            patch(
                &mut b,
                x / 8,
                0,
                [
                    "22222222", "00000000", "11111111", "11121111", "11111111", "11111111",
                    "11111111", "11111111",
                ],
            );
            patch(
                &mut b,
                12 + x / 8,
                0,
                [
                    "11111111", "11111111", "11111111", "11121111", "11111111", "22222222",
                    "22222222", "33333333",
                ],
            );
        } else if ch == b':' || ch == b'M' {
            b.fill(0, x, 2, 8, 2);
            b.fill(2, x, 1, 8, 0);
            b.fill(29, x, 3, 8, 2);
            b.dot(27, x + 3, 0);
        } else if ch == b'%' {
            b.fill(3, x, 26, 1, 0);
            b.fill(3, x + 5, 26, 3, 2);
        }
    }
    if ch == b'M' {
        b.collision = [WALL, FLOOR, WALL, FLOOR];
        for y in 0..4 {
            patch(
                &mut b,
                y * 4,
                1,
                [
                    "33333333", "00000000", "11111111", "22222222", "22222222", "22222222",
                    "33333333", "33333333",
                ],
            );
            patch(
                &mut b,
                y * 4 + 1,
                2,
                [
                    "33333333", "33333331", "33333111", "33311113", "31111333", "11133333",
                    "13333333", "33333333",
                ],
            );
        }
    }
    if ch == b'.' {
        for i in [3, 28] {
            b.dot(i, 3, 2);
            b.dot(i, 28, 2);
        }
    }
    b
}

fn pipe(ch: u8) -> Block {
    let mut b = Block::solid(1, 3);
    if ch != b'k' {
        for (y, h, shade) in [(7, 18, 2), (9, 8, 1), (10, 2, 0), (21, 1, 3)] {
            b.fill(0, y, 32, h, shade);
        }
    }
    if ch != b'K' {
        for (x, w, shade) in [(6, 20, 2), (8, 9, 1), (10, 3, 0), (22, 1, 3)] {
            b.fill(x, 0, w, 32, shade);
        }
    }
    if ch == b'H' {
        b.ink[5..7].fill(2);
        b.ink[9..11].fill(2);
        b.rim(5, 5, 22, 22, 2);
        b.rim(9, 9, 14, 14, 3);
        b.fill(14, 11, 4, 10, 1);
        b.fill(11, 14, 10, 4, 1);
        b.fill(14, 14, 4, 4, 0);
    }
    b
}

fn field(ch: u8) -> Block {
    let mut b = Block::solid(7, 3);
    if ch == b'E' {
        b.fill(0, 5, 32, 4, 2);
        b.fill(0, 6, 32, 1, 1);
        for x in [0, 16] {
            b.fill(x + 5, 2, 6, 25, 2);
            for y in [4, 10, 16, 22] {
                b.fill(x + 2, y, 12, 4, 2);
                b.fill(x + 2, y, 12, 2, 1);
                b.fill(x + 4, y, 5, 2, 0);
            }
        }
        b.fill(0, 28, 32, 3, 1);
    } else {
        for (i, y) in [6, 8, 10, 13, 15, 11, 9, 13, 17, 20, 17, 14, 10, 8, 6, 6]
            .into_iter()
            .enumerate()
        {
            b.fill(i * 2, y - 5, 2, 11, 2);
            b.fill(i * 2, y - 2, 2, 5, 1);
            b.fill(i * 2, y - 1, 2, 3, 0);
        }
        for y in [27, 30] {
            b.fill(0, y, 32, 1, 1);
        }
    }
    b
}
