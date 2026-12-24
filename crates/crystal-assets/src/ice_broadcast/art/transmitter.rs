//! The upper truss, vacuum tubes and conductor ring form one transmitter.
//! Only the carrier and the four control blocks change when the feed goes live.
use super::pixels::Block;

pub(super) const ROWS: &[&str] = &[
    "#VVaTaVV#",
    "|p--N--p!",
    "|v.DMD.v!",
    "|L--C--J!",
    "|r1WIr2W!",
    "|.G.I.G.!",
    "|X..U..X!",
    "#_______#",
];

pub(super) fn draw(symbol: u8) -> Option<Block> {
    let signal = if symbol.is_ascii_lowercase() { 4 } else { 3 };
    Some(match symbol {
        b'T' | b't' => aerial(signal),
        b'N' | b'n' => carrier(signal),
        b'D' | b'f' => desk(signal, false),
        b'M' | b'm' => desk(signal, true),
        b'V' | b'a' => truss(symbol == b'a'),
        b'p' | b'v' => valve(symbol == b'p'),
        b'r' | b'W' => end_cap(symbol == b'W'),
        b'1' | b'2' => motor(symbol == b'1'),
        b'G' | b'X' => duct(symbol == b'G'),
        _ => return None,
    })
}

// Two copper bus bars run behind the aerial and into the outboard valves.
fn truss(insulator: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 16] {
        b.fill(x + 2, 5, 4, 22, 2);
        b.fill(x + 3, 7, 1, 17, 1);
    }
    b.ink[4..12].fill(2);
    for y in [9, 18] {
        b.fill(0, y, 32, 5, 2);
        b.fill(0, y + 1, 32, 2, 1);
        b.fill(0, y + 1, 32, 1, 0);
    }
    if insulator {
        b.ink.fill(1);
        b.ink[5..7].fill(2);
        b.ink[9..11].fill(2);
        b.fill(7, 2, 18, 28, 3);
        b.fill(12, 4, 8, 24, 2);
        for y in [4, 10, 16, 22] {
            b.rim(7, y, 18, 6, 2);
            b.fill(10, y + 2, 4, 2, 1);
        }
    }
    b
}

// Stacked hemispherical shield with arcs either side of a hot anode.
fn aerial(signal: u8) -> Block {
    let mut b = Block::solid(signal, 3);
    for (y, inset) in [(0, 14), (2, 13), (5, 12), (8, 13), (12, 14)] {
        b.fill(inset, y, 32 - 2 * inset, 4, 1);
    }
    b.fill(14, 3, 3, 5, 0);
    for i in 0..6 {
        let offset = [0, 1, 2, 2, 3, 3][i];
        for x in [3 - offset, 9 - offset, 21 + offset, 27 + offset] {
            b.fill(x, 2 + i, 2, 1, 1);
            b.fill(x, 13 - i, 2, 1, 1);
        }
    }
    b.ink[8..].fill(1);
    for (i, inset) in [0, 1, 2, 4, 7, 10].into_iter().enumerate() {
        b.fill(inset, 15 + i, 32 - 2 * inset, 1, if i == 0 { 0 } else { 1 });
    }
    b.fill(7, 21, 18, 11, 2);
    b.fill(9, 21, 3, 9, 1);
    for y in [22, 27] {
        b.rim(3, y, 26, 5, 2);
    }
    b
}

// A bright pulse inside a winding. All four turns reuse two rows of tiles.
fn carrier(signal: u8) -> Block {
    let mut b = Block::solid(signal, 3);
    b.fill(5, 0, 22, 32, 2);
    b.fill(7, 0, 18, 32, 1);
    b.fill(10, 0, 2, 32, 0);
    for y in (0..32).step_by(8) {
        for x in 0..32 {
            let v = y + (31 - x) / 8;
            b.fill(x, v, 1, 5, 3);
            b.dot(x, v + 1, if x < 5 || x > 26 { 2 } else { 1 });
            b.dot(x, v + 2, if (6..23).contains(&x) { 0 } else { 1 });
            b.dot(x, v + 3, 2);
        }
    }
    b
}

// The top and bottom halves of each tall amber power valve join at the glass.
fn valve(top: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.ink.fill(2);
    let end = if top { 0 } else { 24 };
    b.ink[end / 2..end / 2 + 4].fill(1);
    let y = if top { 8 } else { 0 };
    b.fill(3, y, 26, 24, 2);
    b.fill(5, y, 22, 24, 3);
    b.fill(7, y, 1, 24, 1);
    b.fill(24, y, 1, 24, 2);
    for x in [11, 19] {
        b.fill(x, y, 2, 24, 2);
    }
    for v in [y + 1, y + 9, y + 17] {
        b.fill(9, v, 14, 5, 2);
        b.fill(10, v + 1, 12, 2, 1);
        b.fill(11, v + 1, 4, 1, 0);
    }
    b.rim(1, end, 30, 8, 2);
    for x in [4, 25] {
        b.fill(x, end + 3, 3, 2, 1);
    }
    b
}

fn desk(signal: u8, mic: bool) -> Block {
    let mut b = Block::solid(1, 2);
    b.fill(0, 0, 32, 2, 3);
    b.fill(0, 2, 32, 1, 0);
    b.fill(0, 3, 32, 1, 1);
    b.fill(0, 27, 32, 5, 3);
    b.fill(0, 28, 32, 1, 1);
    b.ink[..4].fill(signal);
    if mic {
        b.fill(0, 0, 32, 8, 3);
        b.fill(1, 1, 30, 6, 1);
        if signal == 4 {
            b.word(8, 1, "LIVE", 3);
        } else {
            b.word(5, 1, "ON AIR", 0);
        }
        b.rim(1, 10, 14, 16, 3);
        for x in [4, 10] {
            b.fill(x, 13, 2, 11, 2);
            b.fill(x - 1, 14 + (x - 4), 4, 3, 1);
            b.fill(x - 1, 14 + (x - 4), 4, 1, 0);
        }
        b.stamp(
            17,
            9,
            &[
                "....33333....",
                "...3000003...",
                "..301111103..",
                "..301333113..",
                "..301111113..",
                "..301333113..",
                "3.301111113.3",
                "3.301333113.3",
                "3.301111113.3",
                "3.301333113.3",
                "3.311111113.3",
                ".3.3111113.3.",
                "..3.33333.3..",
                "...3333333...",
                ".....303.....",
                ".....303.....",
                "..333313333..",
                ".30000000003.",
                ".33333333333.",
            ],
        );
    } else {
        b.ink[4..8].fill(signal);
        b.fill(0, 4, 32, 12, 3);
        for i in 0..4 {
            let heights = if signal == 4 {
                [1, 2, 3, 2]
            } else {
                [2, 4, 5, 3]
            };
            for j in 0..heights[i] {
                for x in [2 + 4 * i, 28 - 4 * i] {
                    b.fill(x, 13 - j * 2, 2, 1, if j > 3 { 0 } else { 1 });
                }
            }
        }
        for x in (2..32).step_by(8) {
            b.stamp(x, 18, &[".3333.", "310013", "311123", "322223", ".3333."]);
            b.fill(x, 24, 5, 1, 1);
        }
    }
    b
}

// A pair of low cylindrical amplifiers leave the centre aisle clear.
fn end_cap(right: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for y in 0..32 {
        let d = y.min(31 - y);
        let inset = [12, 8, 6, 5, 4, 3, 2, 2, 1, 1, 1, 1, 0, 0, 0, 0][d];
        let x = if right { 0 } else { inset };
        let tone = match y {
            0 | 27.. => 3,
            4..=5 => 0,
            2..=8 | 24 => 1,
            _ => 2,
        };
        b.fill(x, y, 32 - inset, 1, tone);
    }
    for x in [8, 24] {
        b.fill(x, 2, 4, 25, 3);
        b.fill(x + 1, 3, 1, 22, 1);
    }
    for x in [14, 17, 20] {
        b.fill(x, 12, 1, 9, 3);
    }
    b
}

fn motor(dial: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.fill(0, 2, 32, 25, 2);
    b.fill(0, 4, 32, 2, 0);
    b.fill(0, 24, 32, 1, 1);
    b.ink[4..12].fill(if dial { 2 } else { 4 });
    b.fill(0, 8, 32, 16, 3);
    if dial {
        b.fill(2, 10, 28, 12, 1);
        b.fill(3, 11, 26, 10, 0);
        for x in (4..29).step_by(4) {
            b.fill(x, 11, 1, 3, 2);
        }
        for i in 0..8 {
            b.fill(15 + i, 20 - i, 2, 1, 3);
        }
        b.fill(13, 19, 6, 3, 3);
    } else {
        for y in [10, 15, 20] {
            b.fill(2, y, 28, 3, 2);
            b.fill(2, y, 10 + y / 2, 2, 1);
            b.fill(11 + y / 2, y, 2, 2, 0);
        }
    }
    b
}

fn duct(vertical: bool) -> Block {
    let mut b = Block::solid(1, 3);
    if vertical {
        for x in [4, 12, 20] {
            b.fill(x, 0, 7, 24, 2);
            b.fill(x + 1, 0, 2, 24, 1);
        }
        b.rim(1, 22, 30, 9, 2);
    } else {
        for y in [5, 13, 21] {
            b.fill(2, y, 28, 6, 2);
            b.fill(2, y, 28, 1, 1);
            b.fill(4, y + 2, 24, 3, 3);
        }
    }
    b
}
