//! The winch rides a full-width beam. Its paired chains pick up a striped
//! freight cradle above the dispatch post, in line with the passenger cage.
use super::super::art::pixels::FLOOR;
use super::{Block, floor};

// Slot 1 is the raised gate, restored by MnBasinLiftTiles.
pub(super) const SYMBOLS: &[u8] = b"#oTD.|!=_-:SUPXclrabdefgCvms";
pub(super) const ROWS: &[&str] = &[
    "#============#",
    "|S..labdr.CXX!",
    "|..clefgrc...!",
    "|X==vcvvc==X=!",
    "|:..m...s..:.!",
    "|------------!",
    "|..s..:..m..c!",
    "|=====P======!",
    "|sv..l:r..cc.!",
    "|cc..lUr..vs.!",
    "#____________#",
];

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'o' | b'X' => gate(ch == b'o'),
        b'D' => floor::stairs("DOCKS"),
        b'C' => floor::stairs("CISTERN"),
        b'l' | b'r' => guide(ch == b'r'),
        b'c' => freight(),
        b'v' => conveyor(),
        b'm' => dispatch(),
        b's' => spools(),
        b'a' | b'b' | b'd' => winch(ch),
        b'e' | b'f' | b'g' => load(ch),
        b'U' => {
            let mut b = floor::stairs("LIFT");
            b.ink[8..10].fill(2);
            b.ink[12..14].fill(2);
            b.rim(0, 17, 16, 14, 3);
            b.word(1, 22, "LIFT", 0);
            b
        }
        _ => return None,
    })
}

fn gate(open: bool) -> Block {
    let mut b = Block::solid(1, 3);
    if open {
        b.collision = [FLOOR; 4];
        b.ink.fill(0);
        b.fill(0, 0, 32, 32, 1);
        for y in [1, 26] {
            b.fill(0, y, 32, 5, 2);
            b.fill(0, y + 1, 32, 1, 0);
        }
        for i in [4, 7, 8, 11] {
            b.ink[i] = 5;
        }
        for x in [0, 24] {
            b.fill(x, 8, 8, 16, 3);
            b.fill(x + 2, 10, 4, 12, 1);
            b.fill(x + 3, 11, 1, 9, 0);
        }
    } else {
        for y in (0..24).step_by(4) {
            b.fill(1, y, 30, 3, 2);
            b.fill(1, y, 30, 1, 1);
        }
        b.ink[5..7].fill(3);
        b.ink[9..11].fill(3);
        b.fill(8, 8, 16, 16, 3);
        b.stamp(
            10,
            9,
            &[
                "...111111...",
                "..10000001..",
                "..11....11..",
                "..11....11..",
                "..11....11..",
                "111111111111",
                "100000000001",
                "111133331111",
                "111133331111",
                "111113311111",
                "111113311111",
                "111111111111",
            ],
        );
        b.ink[12..].fill(2);
        stripes(&mut b, 25);
    }
    b
}

fn stripes(b: &mut Block, y: usize) {
    for x in 0..32 {
        for n in 0..6 {
            b.dot(x, y + n, if (x + n) % 8 < 4 { 1 } else { 3 });
        }
    }
}

fn guide(right: bool) -> Block {
    let mut b = Block::solid(1, 3);
    let x = if right { 1 } else { 19 };
    b.fill(x, 0, 12, 32, 2);
    b.fill(x + 3, 0, 5, 32, 1);
    b.fill(x + 3, 0, 1, 32, 0);
    for y in [2, 18] {
        b.rim(x - 1, y, 14, 6, 2);
        b.dot(x + 3, y + 3, 0);
        b.dot(x + 8, y + 3, 0);
    }
    let c = if right { 19 } else { 3 };
    for y in (0..32).step_by(8) {
        b.stamp(
            c,
            y,
            &[
                "..1111..", ".12..21.", ".12..21.", ".111111.", "...01...", "...01...", "...01...",
                "...01...",
            ],
        );
    }
    b
}

fn conveyor() -> Block {
    let mut b = Block::solid(1, 3);
    for x in (0..32).step_by(8) {
        b.fill(x, 5, 7, 22, 2);
        b.fill(x + 1, 6, 4, 20, 1);
        b.fill(x + 2, 6, 1, 18, 0);
    }
    for y in [1, 26] {
        b.fill(0, y, 32, 5, 2);
        b.fill(0, y, 32, 1, 0);
        for x in [4, 20] {
            b.fill(x, y + 1, 2, 2, 3);
        }
    }
    b
}

fn dispatch() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 30, 2);
    b.ink[..8].fill(4);
    b.fill(3, 3, 26, 12, 3);
    b.word(7, 6, "LOAD", 0);
    for x in [4, 12, 20] {
        b.fill(x, 17, 6, 9, 3);
        b.fill(x + 1, 18, 4, 3, 0);
        b.fill(x + 1, 22, 4, 2, 1);
    }
    b
}

fn spools() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 16] {
        b.rim(x, 1, 16, 27, 2);
        for y in (7..23).step_by(3) {
            b.fill(x + 3, y, 10, 3, 3);
            b.fill(x + 3, y, 9, 2, 1);
            b.fill(x + 4, y, 3, 1, 0);
        }
    }
    b.ink[4..12].fill(6);
    b
}

fn freight() -> Block {
    let mut b = Block::solid(6, 3);
    b.rim(1, 1, 30, 28, 2);
    for x in [4, 10, 16, 22] {
        b.fill(x, 4, 5, 21, 1);
        b.fill(x, 4, 1, 21, 0);
    }
    for d in 0..21 {
        for x in [4 + d, 24 - d] {
            b.fill(x, d + 4, 4, 1, 2);
            b.fill(x, d + 4, 2, 1, 0);
        }
    }
    for y in [6, 22] {
        b.fill(2, y, 28, 3, 3);
        b.fill(2, y, 28, 1, 2);
        for x in [4, 27] {
            b.dot(x, y + 1, 0);
        }
    }
    b
}

fn winch(part: u8) -> Block {
    let mut b = Block::solid(1, 3);
    b.ink[..8].fill(2);
    b.fill(0, 2, 32, 11, 2);
    b.fill(0, 3, 32, 2, 0);
    stripes(&mut b, 6);
    b.fill(0, 15, 32, 2, 1);
    if part == b'b' {
        b.fill(0, 15, 32, 11, 2);
        for x in (0..32).step_by(4) {
            b.fill(x, 14, 3, 12, 1);
            b.fill(x, 15, 2, 4, 0);
            b.fill(x, 23, 3, 2, 2);
        }
        for x in [1, 28] {
            b.fill(x, 26, 3, 6, 1);
            b.fill(x, 26, 1, 6, 0);
        }
    } else {
        let x = if part == b'a' { 15 } else { 0 };
        b.rim(x, 10, 17, 19, 2);
        b.fill(x + 4, 14, 9, 9, 3);
        b.fill(x + 6, 16, 5, 5, 1);
        b.fill(x + 7, 17, 3, 2, 0);
    }
    b
}

fn load(part: u8) -> Block {
    let mut b = Block::solid(1, 3);
    if part == b'f' {
        for x in [1, 28] {
            b.fill(x, 0, 3, 12, 1);
            b.fill(x, 0, 1, 12, 0);
        }
        b.ink[4..].fill(2);
        b.fill(0, 11, 32, 16, 2);
        b.fill(0, 12, 32, 2, 0);
        b.fill(3, 16, 26, 8, 3);
        b.word(8, 18, "LODE", 1);
        stripes(&mut b, 25);
    } else {
        let x = if part == b'e' { 16 } else { 0 };
        b.ink[4..].fill(2);
        b.fill(x, 11, 16, 20, 2);
        b.fill(x, 12, 16, 2, 0);
        b.fill(x, 25, 16, 6, 1);
        for i in [2, 7, 12] {
            b.fill(x + i, 16, 3, 7, 3);
            b.fill(x + i, 16, 1, 7, 1);
        }
    }
    b
}
