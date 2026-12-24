//! Platform edges, mail cars, the return belt and banks of receivers.
use super::super::{
    art::{
        fixtures,
        pixels::{Block, FLOOR},
    },
    mail::fittings,
};
use super::platform;
pub(super) fn draw(key: u8) -> Block {
    match key {
        b'#' => Block::solid(1, 3),
        b'.' | b'I' | b'-' | b':' | b',' | b'+' => platform::pavement(key),
        b'^' => platform::light(),
        b'B' | b'D' | b'F' | b'K' | b'L' => platform::bulkhead(key),
        b'M' => platform::signal(),
        b'0' | b'1' | b'2' => sorter(key),
        b'4' | b'5' => mail(key),
        b'3' => dish(),
        b'|' | b'!' => fixtures::riser(key == b'!', false),
        b'_' => fixtures::rail(),
        b'V' => fixtures::ceiling(),
        b'U' => fixtures::stairs(b'U', false),
        b'X' => fixtures::shutter(),
        b'S' => fittings::desk(key),
        b'Q' => {
            let mut b = fittings::desk(key);
            b.ink[4..12].fill(3);
            b.rim(3, 7, 26, 17, 0);
            b.fill(13, 9, 6, 13, 1);
            b.fill(9, 13, 14, 5, 1);
            b
        }
        b'P' => platform::switch(),
        b'<' | b'>' | b'@' => platform::pavement(key),
        b'(' | b')' | b'{' | b'}' => platform::chute(key),
        b'Y' | b'y' => platform::aerial(key),
        b'E' => fittings::lift(b'E'),
        b'e' => {
            // The return landing is above this car. Keep the plate beside
            // the car so the passenger never stands on the lift sign.
            let mut b = fittings::lift(b'E');
            b.collision[1] = FLOOR;
            b.ink[..8].fill(0);
            for y in [0, 4] {
                b.ink[y] = 3;
                b.ink[y + 1] = 3;
            }
            b.fill(16, 0, 16, 16, 1);
            b.fill(16, 0, 16, 1, 2);
            b.fill(16, 0, 1, 16, 2);
            b.rim(0, 0, 16, 16, 3);
            b.word(2, 5, "E >", 0);
            b
        }
        b'6' | b'7' | b'8' => {
            let mut b = fixtures::stairs(b'A', false);
            b.fill(8, 4, 16, 7, 3);
            b.word(
                12,
                5,
                match key {
                    b'6' => "B6",
                    b'7' => "B7",
                    _ => "B8",
                },
                0,
            );
            b
        }
        b'R' => freight(),
        b'a' | b'b' | b'c' | b'f' => crane(key),
        b't' => drums(),
        b'g' | b'j' | b'i' => wagon(key),
        b'[' | b']' => platform(key),
        b'H' | b'h' | b'v' | b'w' | b'q' => belt(key),
        b'Z' => receiver(),
        b'p' => trunk(),
        b'r' | b's' => relay(key),
        b'N' | b'W' => scope(key),
        b'A' => amplifier(),
        b'~' | b'=' | b'l' | b'm' | b'o' | b'u' => rail(key),
        _ => unreachable!("rail glyph"),
    }
}

fn rail(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    for x in (1..32).step_by(8) {
        b.fill(x, 2, 5, 29, 2);
        b.fill(x, 2, 1, 29, 1);
        for y in [4, 12, 19, 23] {
            b.dot(x + 6, y, 1);
            b.dot(x + 5, y + 2, 2);
            b.dot(x + 6, y + 3, 2);
        }
    }
    for y in [7, 26] {
        b.fill(0, y, 32, 4, 3);
        b.fill(0, y, 32, 1, 0);
        b.fill(0, y + 1, 32, 2, 1);
    }
    if key == b'~' {
        return b;
    }
    if key == b'=' {
        b.collision = [FLOOR; 4];
        for y in (0..32).step_by(4) {
            b.fill(0, y, 32, 3, 1);
        }
        for x in [0, 29] {
            b.fill(x, 0, 3, 32, 0);
        }
        b.ink.fill(2);
        return b;
    }
    b.ink[4..12].fill(3);
    let left = if key == b'l' { 3 } else { 0 };
    let right = if key == b'o' { 28 } else { 32 };
    b.fill(left, 2, right - left, 24, 3);
    b.fill(left, 4, right - left, 3, 1);
    b.fill(left, 8, right - left, 14, 1);
    b.fill(left, 18, right - left, 2, 0);
    for x in [5, 17] {
        b.rim(x, 8, 10, 9, 3);
        b.fill(x + 2, 10, 5, 4, 2);
        b.fill(x + 2, 10, 2, 3, 0);
        b.fill(x, 23, 9, 6, 3);
        b.fill(x + 2, 24, 5, 4, 1);
        b.fill(x + 3, 25, 3, 2, 2);
    }
    if key == b'u' {
        b.rim(0, 8, 32, 10, 2);
        b.word(6, 11, "UNION", 0);
    }
    if key == b'o' {
        b.ink[7] = 2;
        b.ink[11] = 2;
        b.fill(26, 13, 4, 10, 2);
        b.fill(28, 15, 3, 3, 0);
        b.fill(27, 22, 5, 2, 3);
    }
    b
}

fn freight() -> Block {
    let mut b = Block::solid(6, 3);
    for y in [0, 16] {
        b.rim(0, y, 32, 15, 2);
        b.fill(3, y + 4, 26, 9, 1);
        for x in [6, 23] {
            b.fill(x, y + 2, 3, 12, 3);
            b.fill(x, y + 2, 1, 11, 2);
        }
        b.fill(13, y + 6, 7, 4, 0);
        b.fill(14, y + 7, 4, 1, 3);
    }
    b
}

// Overhead chain hoist with a striped header and a hanging cargo basket.
// Each quadrant stays inside the same two-by-two fenced loading bay.
fn crane(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    let left = matches!(key, b'a' | b'c');
    let top = matches!(key, b'a' | b'b');
    let edge = if left { 0 } else { 24 };
    let end = if left { 24 } else { 0 };
    b.rim(edge, 0, 8, 32, 2);
    for y in (4..32).step_by(8) {
        b.fill(edge, y, 8, 3, 3);
        b.dot(edge + 3, y + 1, 0);
    }
    for x in [end + 2, end + 5] {
        b.fill(x, 0, 1, 32, 1);
        for y in (0..32).step_by(4) {
            b.fill(x - 1, y, 3, 2, 2);
            b.dot(x, y, 0);
        }
    }
    if top {
        b.ink[..8].fill(2);
        b.fill(0, 0, 32, 16, 3);
        b.fill(1, 1, 30, 2, 0);
        b.fill(0, 13, 32, 2, 2);
        for x in (0..32).step_by(8) {
            for y in 0..8 {
                b.fill(x + 7 - y, y + 4, 1, 3, 1);
            }
        }
        b.rim(end, 6, 8, 12, 2);
    } else {
        b.ink[9..11].fill(6);
        b.ink[13..15].fill(6);
        b.rim(8, 10, 16, 20, 2);
        for y in [12, 20] {
            b.fill(9, y, 14, 5, 1);
            b.fill(10, y + 1, 12, 1, 0);
        }
        b.fill(if left { 22 } else { 0 }, 24, 10, 4, 2);
        b.fill(if left { 22 } else { 0 }, 24, 10, 1, 0);
    }
    b
}

fn drums() -> Block {
    let mut b = Block::solid(4, 3);
    for x in [0, 16] {
        b.rim(x, 2, 16, 28, 2);
        b.fill(x + 3, 6, 4, 21, 1);
        for y in [3, 12, 22] {
            b.fill(x + 1, y, 14, 5, 3);
            b.fill(x + 2, y, 12, 2, 1);
            b.fill(x + 3, y, 5, 1, 0);
        }
        b.fill(x + 6, 7, 4, 2, 3);
    }
    b
}

fn wagon(key: u8) -> Block {
    let mut b = Block::solid(5, 3);
    b.fill(0, 1, 32, 3, 1);
    b.fill(0, 4, 32, 1, 0);
    b.fill(0, 6, 32, 16, 2);
    b.fill(0, 22, 32, 2, 1);
    b.ink[12..].fill(1);
    for x in (0..32).step_by(8) {
        b.fill(x + 1, 6, 2, 16, 3);
        b.fill(x + 3, 6, 1, 16, 1);
    }
    if key == b'j' {
        b.rim(0, 5, 32, 18, 3);
        b.word(8, 11, "MAIL", 0);
    } else {
        b.fill(if key == b'g' { 0 } else { 29 }, 0, 3, 24, 3);
        for x in [5, 17] {
            b.rim(x, 24, 10, 8, 2);
            b.fill(x + 4, 27, 3, 2, 0);
        }
    }
    b
}

fn platform(key: u8) -> Block {
    let mut b = platform::pavement(b'.');
    let y = if key == b'[' { 24 } else { 0 };
    b.ink[y / 2..y / 2 + 4].fill(2);
    b.fill(0, y, 32, 8, 3);
    for x in (0..32).step_by(8) {
        for i in 0..5 {
            b.fill(x + 4 - i, y + 1 + i, 4, 1, 1);
        }
    }
    b
}
fn belt(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    if key == b'q' {
        // The square turntable is deliberately heavier than a straight run.
        b.rim(0, 0, 32, 32, 2);
        for y in [2, 26] {
            for x in [2, 26] {
                b.fill(x, y, 4, 4, 3);
                b.fill(x + 1, y + 1, 2, 2, 1);
            }
        }
        for y in 0..28i32 {
            for x in 0..28i32 {
                let d = (x - 14).pow(2) + (y - 14).pow(2);
                let shade = match d {
                    0..=8 => 0,
                    9..=40 => 3,
                    41..=92 => 1,
                    93..=132 => 2,
                    133..=161 => 0,
                    162..=196 => 3,
                    _ => continue,
                };
                b.dot(x as usize + 2, y as usize + 2, shade);
            }
        }
        return b;
    }
    let vertical = matches!(key, b'v' | b'w');
    for p in 0..32 {
        for k in 0..32 {
            let shade = match k {
                1 | 28 => 0,
                2..=4 | 27 | 29..=30 => 2,
                6..=25 => [3, 1, 2, 2][p % 4],
                _ => 3,
            };
            if vertical {
                b.dot(k, p, shade)
            } else {
                b.dot(p, k, shade)
            }
        }
    }
    if matches!(key, b'H' | b'w') {
        for i in [5, 6, 9, 10] {
            b.ink[i] = 2;
        }
        b.rim(7, 7, 18, 18, 2);
        b.fill(8, 9, 15, 12, 1);
        b.fill(14, 8, 3, 15, 0);
        b.fill(8, 13, 15, 2, 0);
        b.fill(9, 17, 4, 3, 0);
        b.fill(9, 18, 3, 1, 2);
    }
    b
}

fn receiver() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(1, 0, 30, 31, 2);
    b.ink[4..8].fill(4);
    for x in [4, 16] {
        b.fill(x, 4, 11, 13, 3);
        b.fill(x + 1, 5, 9, 10, 1);
        for j in 0..8 {
            b.dot(x + 1 + j, 12 - j % 4, 0);
        }
        for y in [20, 23, 26] {
            b.fill(x, y, 11, 2, 3);
            b.dot(x + 1, y, 0);
        }
    }
    b
}

fn trunk() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 8, 16, 24] {
        b.fill(x + 1, 0, 6, 32, 2);
        b.fill(x + 2, 0, 3, 32, 1);
        b.fill(x + 2, 0, 1, 32, 0);
        for y in [2, 26] {
            b.fill(x, y, 8, 4, 3);
            b.fill(x, y + 1, 8, 1, 1);
        }
    }
    for idx in [1, 5, 9, 13] {
        b.ink[idx] = 6;
    }
    b
}

fn relay(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    for x in [2, 25] {
        b.fill(x, 0, 5, 32, 2);
        b.fill(x + 1, 0, 1, 32, 0);
    }
    if key == b'r' {
        // Concentric polished windings on a tuning coil.
        b.rim(0, 0, 32, 7, 2);
        b.fill(8, 7, 16, 25, 2);
        b.ink[4..].fill(6);
        for y in (8..32).step_by(4) {
            b.fill(4, y, 24, 4, 3);
            b.fill(5, y, 22, 3, 2);
            b.fill(6, y, 17, 2, 1);
            b.fill(9, y, 5, 2, 0);
        }
    } else {
        b.rim(0, 0, 32, 7, 2);
        b.rim(0, 8, 32, 24, 2);
        b.ink[5..7].fill(3);
        b.ink[9..11].fill(3);
        b.rim(8, 8, 16, 16, 3);
        b.stamp(
            12,
            10,
            &[
                "...00000", "..00000.", ".00000..", "00000...", "00000000", "...0000.", "..0000..",
                "..000...", ".000....", ".00.....", "00......",
            ],
        );
        b.fill(4, 26, 24, 3, 3);
        for x in (4..28).step_by(3) {
            b.fill(x, 26, 1, 3, 1);
        }
    }
    b
}

fn scope(key: u8) -> Block {
    let mut b = Block::solid(4, 3);
    b.fill(0, 0, 32, 2, 1);
    b.fill(0, 3, 32, 16, 2);
    for x in (0..32).step_by(8) {
        b.fill(x, 3, 1, 16, 3);
    }
    for x in 0..32 {
        let y = match (x + if key == b'N' { 0 } else { 5 }) % 17 {
            3 => 7,
            4 => 4,
            5 => 8,
            6 => 13,
            7 => 15,
            8 => 12,
            _ => 10,
        };
        b.fill(x, y, 1, 2, 0);
    }
    b.ink[12..].fill(1);
    b.rim(0, 21, 32, 11, 2);
    for x in (4..29).step_by(6) {
        b.fill(x, 24, 3, 5, 3);
        b.dot(x + 1, 25, 0);
    }
    b
}

fn amplifier() -> Block {
    let mut b = Block::solid(3, 3);
    b.rim(0, 0, 32, 32, 2);
    b.rim(2, 7, 28, 18, 3);
    b.word(4, 13, "ON AIR", 0);
    for x in [3, 9, 15, 21, 27] {
        b.fill(x, 4, 2, 2, 0);
        b.fill(x, 26, 2, 2, 3);
    }
    b
}

// The outer belt carries canvas mail sacks. The inner conveyors sort
// addressed letters, with the emergency parcel in its own marked bay.
fn mail(key: u8) -> Block {
    let mut b = belt(if key == b'4' { b'h' } else { b'v' });
    b.ink[5..7].fill(6);
    b.ink[9..11].fill(6);
    b.stamp(
        8,
        8,
        &[
            ".....11111......",
            "......121.......",
            ".....33333......",
            "....2111112.....",
            "...201111112....",
            "..20111111112...",
            ".2011111111112..",
            ".2010000111112..",
            "211100001111112.",
            "211111111111112.",
            "211111111111122.",
            ".21111111111222.",
            ".2211111111222..",
            "..22222222222...",
            "...333333333....",
        ],
    );
    b
}

fn sorter(key: u8) -> Block {
    let mut b = Block::solid(1, 3);
    if key == b'0' {
        for y in [1, 29] {
            b.fill(0, y, 32, 2, 1);
        }
        for y in [5, 11, 17, 23] {
            b.fill(2, y, 28, 4, 2);
            b.fill(2, y, 28, 1, 1);
        }
        b.rim(5, 8, 22, 16, 0);
        for x in 0..9 {
            b.dot(7 + x, 10 + x * 2 / 3, 2);
            b.dot(24 - x, 10 + x * 2 / 3, 2);
        }
    } else if key == b'1' {
        b.rim(0, 0, 32, 31, 2);
        b.ink[0..4].fill(2);
        for x in [3, 11, 19] {
            for i in 0..6 {
                b.fill(x + i, i + 2, 3, 1, 1);
            }
        }
        b.fill(3, 9, 26, 13, 3);
        for y in [11, 15, 19] {
            b.fill(4, y, 24, 1, 2);
        }
        b.fill(4, 24, 24, 3, 1);
        b.fill(7, 24, 18, 2, 0);
    } else {
        // Ahead of each spur the scanner beam passes over the belt.
        b.rim(0, 0, 32, 32, 2);
        b.ink[4..12].fill(5);
        b.fill(2, 8, 28, 16, 3);
        b.fill(3, 13, 26, 5, 2);
        b.fill(3, 15, 26, 1, 1);
        b.fill(9, 14, 12, 3, 0);
        for x in [3, 25] {
            b.rim(x, 4, 5, 24, 2);
        }
    }
    b
}

fn dish() -> Block {
    let mut b = Block::solid(1, 3);
    b.fill(13, 15, 6, 14, 2);
    b.rim(1, 25, 30, 7, 2);
    for x in 0..26 {
        let y = 20 - (x as i32 - 13).pow(2) as usize / 18;
        b.fill(3 + x, 11, 1, y - 8, 2);
        b.fill(3 + x, y, 1, 2, 1);
        b.dot(3 + x, y + 2, 2);
        b.dot(3 + x, 11, 0);
        if x % 6 == 0 {
            b.fill(3 + x, 12, 1, y - 9, 1);
        }
    }
    b.fill(15, 2, 2, 13, 0);
    b.ink[1..3].fill(3);
    b.rim(12, 0, 8, 7, 1);
    b
}
