//! Modular steelwork and acoustic treatment. Rails and pipework sit entirely
//! on walls. Only flush inlaid conduits run beneath the player's feet.
use super::pixels::{Block, FLOOR, LADDER, WALL};

pub(super) fn deck(kind: u8, wood: bool) -> Block {
    let mut b = Block::solid(0, 1);
    b.collision = [FLOOR; 4];
    for y in [0, 16] {
        for x in [0, 16] {
            b.fill(x, y, 16, 1, 2);
            b.fill(x, y, 1, 16, 2);
            b.dot(x + 1, y + 1, 0);
            b.dot(x + 14, y + 14, 2);
            if wood {
                b.fill(x, y + 8, 16, 1, 2);
                b.fill(x + 5, y + 3, 5, 1, 2);
                b.fill(x + 9, y + 11, 3, 1, 0);
            }
        }
    }
    // Paired leads sit in a recessed trough. Curved elbows turn from the
    // northern channels into the cross-room loom in the receiving hall.
    if matches!(kind, b'I' | b'L' | b'J' | b'C') {
        let h = if matches!(kind, b'I' | b'C') { 32 } else { 6 };
        for (x, shade) in [(3, 2), (4, 3), (5, 0), (6, 3), (7, 2)] {
            b.fill(x, 0, 1, h, shade);
        }
    }
    if matches!(kind, b'-' | b'L' | b'J' | b'+' | b'C') {
        let (x, w) = match kind {
            b'L' => (5, 27),
            b'J' => (0, 6),
            _ => (0, 32),
        };
        for (y, shade) in [(3, 2), (4, 3), (5, 0), (6, 3), (7, 2)] {
            b.fill(x, y, w, 1, shade);
        }
        if kind != b'-' {
            b.fill(3, 3, 5, 5, 3);
            b.fill(4, 4, 3, 3, 1);
            b.dot(5, 5, 0);
        }
    }
    if kind == b'+' {
        for y in [12, 26] {
            b.fill(0, y, 32, 2, 2);
            for x in (2..32).step_by(4) {
                b.dot(x, y, 0);
            }
        }
    }
    if !wood && matches!(kind, b'I' | b'-' | b'C') {
        for n in [12, 26] {
            if kind != b'-' {
                b.fill(2, n, 7, 2, 2);
                b.fill(3, n, 4, 1, 0);
            }
            if kind != b'I' {
                b.fill(n, 2, 2, 7, 2);
                b.fill(n, 3, 1, 4, 0);
            }
        }
    }
    b
}

pub(super) fn stairs(kind: u8, wood: bool) -> Block {
    let mut b = deck(b'.', wood);
    if kind != b'U' {
        b.collision = [WALL, WALL, FLOOR, LADDER];
        b.ink[..8].fill(if kind == b'A' { 4 } else { 3 });
        b.rim(0, 0, 32, 15, 3);
        b.word(11, 5, if kind == b'A' { "REC" } else { "AIR" }, 0);
        for x in [4, 25] {
            b.fill(x, 5, 3, 5, 1);
            b.dot(x + 1, 6, 0);
        }
    } else {
        b.collision[3] = LADDER;
    }
    for i in [10, 11, 14, 15] {
        b.ink[i] = 2;
    }
    b.rim(16, 16, 16, 16, 3);
    for n in 0..4 {
        let y = if kind == b'U' { 19 + 3 * n } else { 28 - 3 * n };
        b.fill(19 + n, y, 10 - 2 * n, 2, 2);
        b.fill(19 + n, y, 10 - 2 * n, 1, 0);
    }
    b
}

pub(super) fn riser(right: bool, wood: bool) -> Block {
    let mut b = Block::solid(if wood { 6 } else { 1 }, 3);
    let x = if right { 0 } else { 16 };
    for (dx, w, s) in [(1, 14, 2), (3, 2, 1), (7, 1, 3), (10, 3, 1), (11, 1, 0)] {
        b.fill(x + dx, 0, w, 32, s);
    }
    for y in [0, 16] {
        b.fill(x, y, 16, 5, 3);
        b.fill(x + 1, y + 1, 14, 3, 1);
        b.dot(x + 3, y + 2, 3);
        b.dot(x + 12, y + 2, 3);
        b.fill(x + 9, y + 1, 4, 1, 0);
    }
    b
}

pub(super) fn ceiling(studio: bool) -> Block {
    let mut b = Block::solid(if studio { 6 } else { 1 }, 3);
    for x in [0, 16] {
        b.fill(x, 4, 16, 7, 2);
        b.fill(x, 5, 16, 2, 1);
        b.fill(x + 1, 4, 2, 7, 3);
        b.rim(x, 12, 16, 16, 2);
        for n in 0..4 {
            b.fill(x + 3, 16 + n * 2, 10, 1, 3);
            b.fill(x + 4, 17 + n * 2, 8, 1, 1);
        }
    }
    b
}

pub(super) fn rail() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 16] {
        b.fill(x, 1, 16, 9, 2);
        b.fill(x, 2, 16, 2, 1);
        b.fill(x + 2, 5, 12, 3, 3);
        b.fill(x + 6, 9, 4, 6, 2);
        b.dot(x + 7, 11, 1);
    }
    b
}

pub(super) fn rack() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 16] {
        b.rim(x, 0, 16, 30, 2);
        for y in [5, 12, 19] {
            b.fill(x + 2, y, 12, 6, 3);
            b.fill(x + 3, y + 1, 10, 1, 1);
            b.fill(x + 3, y + 3, 2, 1, 0);
            for dx in [7, 9, 11] {
                b.dot(x + dx, y + 3, 1);
            }
        }
    }
    b.ink[4..8].fill(4);
    b
}

// The modulation monitor has a single wide CRT over a ventilated chassis.
// The graticule stays dark behind the bright carrier trace.
pub(super) fn scope() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 30, 2);
    b.ink[..8].fill(4);
    b.fill(3, 3, 26, 13, 3);
    for x in (6..28).step_by(4) {
        for y in [5, 9, 13] {
            b.dot(x, y, 2);
        }
    }
    let trace = [9, 9, 8, 7, 8, 10, 10, 8, 5, 4, 6, 10, 13, 14, 11, 8, 7, 8, 10, 11, 10, 9, 9, 9];
    for (i, &y) in trace.iter().enumerate() {
        let last: usize = trace[i.saturating_sub(1)];
        b.fill(i + 4, last.min(y), 1, last.abs_diff(y) + 1, 1);
    }
    for x in [4, 10] {
        b.stamp(x, 19, &[".333.", "31013", "31113", "32223", ".333."]);
    }
    for x in (17..29).step_by(2) {
        b.fill(x, 19, 1, 7, 3);
    }
    b
}

pub(super) fn gauges() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 30, 2);
    b.ink[..8].fill(2);
    for x in [2, 16] {
        b.fill(x, 3, 14, 13, 3);
        b.fill(x + 1, 5, 12, 9, 1);
        b.fill(x + 2, 4, 10, 9, 0);
        for dx in [3, 5, 7, 9, 11] {
            b.fill(x + dx, 5, 1, if dx == 7 { 3 } else { 2 }, 2);
        }
        for n in 0..6 {
            b.dot(x + if x == 2 { 7 - n / 2 } else { 7 + n / 2 }, 12 - n, 3);
        }
        b.fill(x + 5, 12, 5, 2, 3);
        for y in [18, 21, 24] {
            b.fill(x + 1, y, 12, 2, 3);
            b.fill(x + 2, y, 10, 1, 1);
        }
    }
    b
}

pub(super) fn post() -> Block {
    let mut b = rack();
    b.collision = [WALL, FLOOR, WALL, FLOOR];
    for y in 0..4 {
        b.ink[y * 4 + 2..y * 4 + 4].fill(0);
    }
    // A doorway exactly one step wide, flush with the adjacent floor.
    for y in [0, 16] {
        b.fill(16, y, 16, 16, 1);
        b.fill(16, y, 1, 16, 2);
        b.fill(16, y, 16, 1, 2);
        b.dot(17, y + 1, 0);
        b.dot(30, y + 14, 2);
    }
    b
}

pub(super) fn shutter() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 16] {
        for y in (2..26).step_by(4) {
            b.fill(x + 1, y, 14, 3, 2);
            b.fill(x + 1, y, 14, 1, 1);
        }
    }
    b.ink[5..7].fill(3);
    b.ink[9..11].fill(3);
    b.fill(8, 8, 16, 16, 3);
    b.stamp(10, 9, &[
        "...111111...", "..11....11..", "..10....11..", "..11....11..",
        "..11....11..", "111111111111", "100000000001", "111113311111",
        "111133331111", "111113311111", "111113311111", "111111111111",
    ]);
    b.ink[12..16].fill(2);
    for x in 0..32 {
        for y in 26..30 {
            if (x + y) % 8 < 4 {
                b.dot(x, y, 1);
            }
        }
    }
    b
}

pub(super) fn compressor() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 30, 2);
    for x in [3, 17] {
        b.stamp(x, 5, &[
            "...333333...", ".3322112233.", ".3222101223.", "322222112223",
            "311223322223", "301133332213", "311233331103", "322223322113",
            "322211222223", ".3221012223.", ".3322112233.", "...333333...",
        ]);
        b.fill(x, 21, 12, 5, 3);
        for n in (1..11).step_by(2) {
            b.fill(x + n, 22, 1, 3, 1);
        }
    }
    b
}

pub(super) fn speaker(studio: bool) -> Block {
    let mut b = Block::solid(if studio { 6 } else { 7 }, 3);
    for x in [0, 16] {
        b.rim(x, 0, 16, 30, 3);
        b.stamp(x + 5, 4, &[".1111.", "12..21", "12..21", ".1111."]);
        b.stamp(x + 2, 11, &[
            "...111111...", "..12222221..", ".12......21.", "12..2222..21",
            "12.221122.21", "12.210012.21", "12.211112.21", "12.221122.21",
            "12..2222..21", ".12......21.", "..12222221..", "...111111...",
        ]);
        b.fill(x + 5, 25, 6, 1, 1);
    }
    b
}

pub(super) fn coils() -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 16] {
        b.rim(x, 0, 16, 30, 3);
        b.fill(x + 5, 3, 6, 22, 2);
        for y in [5, 9, 13, 17, 21] {
            b.fill(x + 3, y, 10, 3, 2);
            b.fill(x + 4, y, 8, 1, 1);
            b.fill(x + 6, y, 2, 2, 0);
        }
        b.fill(x + 4, 25, 8, 2, 1);
    }
    b.ink[4..12].fill(2);
    b
}

pub(super) fn mast() -> Block {
    let mut b = Block::solid(4, 3);
    b.rim(0, 1, 32, 29, 3);
    b.ink[5..7].fill(3);
    b.ink[9..11].fill(3);
    for y in 0..14 {
        let d = y / 3;
        b.fill(15 - d, 11 + y, 2, 1, 1);
        b.fill(15 + d, 11 + y, 2, 1, 1);
    }
    b.fill(10, 24, 12, 1, 1);
    b.fill(14, 8, 4, 4, 0);
    for d in [5, 9] {
        for y in 0..10 {
            let x = d + y.min(9 - y) / 2;
            b.dot(15 - x, y + 5, 1);
            b.dot(16 + x, y + 5, 1);
        }
    }
    b
}
