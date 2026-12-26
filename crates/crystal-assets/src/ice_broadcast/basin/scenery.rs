//! Shared shore fittings. Each plate is a native 32px metatile. Keep
//! the permanent piles on the same grid as the moving pontoons.
use super::Block;
use crate::ice_broadcast::art::pixels::FLOOR;

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'~' => pool(4),
        b'z' => posts(),
        b'f' | b'g' | b'j' | b't' => falls(ch),
        b'p' => pontoon(),
        b'=' => grate(),
        b'h' | b'k' => cliff(ch == b'k'),
        b'^' => underside(),
        b'[' => shadow(),
        b']' => shoal(),
        b';' => Block::solid(4, 2),
        ch if EDGES.contains(&ch) => path(EDGES.iter().position(|&c| c == ch)?),
        b'X' => switch("LOCK", false),
        b'r' => main_pipe(),
        _ => return None,
    })
}

pub(super) fn notice(label: &str) -> Block {
    let mut b = Block::solid(1, 3);
    for x in [4, 24] {
        b.fill(x, 4, 4, 26, 2);
        b.fill(x, 6, 1, 23, 0);
    }
    b.rim(0, 2, 32, 23, 2);
    b.ink[5..7].fill(2);
    b.ink[9..11].fill(2);
    // A standard yellow operating sign, rather than a tiny paper scrap.
    // The heading identifies the destination even without the dialogue.
    b.fill(3, 6, 26, 12, 3);
    b.ink[4..8].fill(2);
    b.word(16 - 2 * label.len(), 9, label, 0);
    b.fill(4, 19, 24, 2, 0);
    b.fill(8, 22, 16, 3, 2);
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

pub(super) fn supplies() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(1, 8, 30, 22, 1);
    b.rim(9, 3, 14, 6, 3);
    b.ink[4..12].fill(3);
    b.fill(4, 11, 24, 13, 0);
    b.fill(10, 15, 12, 4, 1);
    b.fill(14, 12, 4, 10, 1);
    b
}

pub(super) fn wheel(open: bool) -> Block {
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
pub(super) fn reeds() -> Block {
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

pub(super) fn mesh() -> Block {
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

pub(super) fn run(flowing: bool) -> Block {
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

fn grate() -> Block {
    let mut b = Block::solid(0, 2);
    b.collision = [FLOOR; 4];
    for y in [0, 16] {
        b.fill(0, y, 32, 14, 1);
        b.fill(0, y + 1, 32, 1, 0);
        for x in (0..32).step_by(4) {
            b.fill(x, y + 4, 2, 8, 2);
            b.fill(x, y + 4, 1, 6, 3);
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
pub(super) fn switch(name: &str, on: bool) -> Block {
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

pub(super) fn pool(ink: u8) -> Block {
    let mut b = Block::solid(ink, 2);
    b.fill(1, 5, 5, 1, 3);
    b.fill(4, 4, 4, 1, 1);
    b.fill(5, 5, 3, 1, 2);
    b.fill(22, 23, 5, 1, 3);
    b
}

fn posts() -> Block {
    let mut b = pool(4);
    for x in [0, 24] {
        for y in [0, 16] {
            b.ink[x / 8 + y / 2] = 2;
            b.fill(x, y, 8, 8, 3);
            b.fill(x + 1, y + 1, 6, 5, 2);
            b.fill(x + 1, y + 1, 6, 2, 1);
            b.fill(x + 2, y + 1, 2, 1, 0);
        }
    }
    b
}

pub(super) fn gauge(up: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for x in [0, 24] {
        b.fill(x + 2, 1, 5, 31, 2);
        b.fill(x + 3, 1, 1, 31, 1);
    }
    for y in [1, 9, 17, 25] {
        b.fill(8, y, 16, 1, 1);
        b.fill(8, y, 4, 2, 0);
    }
    let y = if up { 0 } else { 24 };
    b.ink[y / 2 + 1..y / 2 + 3].fill(if up { 5 } else { 2 });
    b.fill(8, y, 16, 8, 3);
    b.fill(9, y + 1, 14, 6, 2);
    b.fill(9, y + 1, 14, 4, 1);
    b.fill(11, y + 1, 10, 1, 0);
    b
}

pub(super) fn bait() -> Block {
    let mut b = Block::solid(6, 3);
    for y in [0, 16] {
        b.fill(0, y + 1, 32, 13, 2);
        b.fill(1, y + 1, 30, 5, 1);
        b.fill(1, y + 1, 30, 1, 0);
        for x in [2, 26] {
            b.fill(x, y, 4, 15, 3);
            b.fill(x + 1, y, 2, 14, 1);
            b.dot(x + 1, y + 2, 0);
        }
    }
    b.fill(8, 8, 16, 8, 3);
    b.word(8, 9, "BAIT", 0);
    b
}

pub(super) fn exchanger() -> Block {
    let mut b = Block::solid(6, 3);
    for y in [0, 16] {
        b.fill(0, y + 2, 32, 12, 2);
        b.fill(0, y + 3, 32, 6, 1);
        b.fill(0, y + 4, 32, 2, 0);
    }
    for x in [0, 24] {
        for y in 0..4 {
            b.ink[x / 8 + 4 * y] = 1;
        }
        b.fill(x, 0, 8, 32, 3);
        b.fill(x + 1, 0, 6, 32, 2);
        b.fill(x + 2, 0, 1, 32, 1);
    }
    b
}

// One native tile bank covers every corner of the boardwalk. The rim
// follows the authored coastline, leaving all bridge sockets flush.
const EDGES: &[u8; 16] = b".123456789!$%&*+";
pub(super) fn surface(rows: &[&str], x: usize, y: usize, ch: u8) -> u8 {
    let at = |dx, dy| {
        rows.get(y.wrapping_add_signed(dy))
            .and_then(|row| row.as_bytes().get(x.wrapping_add_signed(dx)))
            .copied()
            .unwrap_or(b'#')
    };
    let bank = |k: u8| b"~#jfgmdrsatu".contains(&k);
    let north = at(0, -1);
    let south = at(0, 1);
    match ch {
        b'.' => {
            let mask = usize::from(bank(north))
                | usize::from(bank(at(1, 0))) << 1
                | usize::from(bank(south)) << 2
                | usize::from(bank(at(-1, 0))) << 3;
            EDGES[mask]
        }
        b'#' if south != b'#' => b'k',
        b'#' if at(1, 0) != b'#' || at(-1, 0) != b'#' || north != b'#' => b'h',
        b'~' if matches!(north, b'.' | b'=') => b'^',
        b'~' if north == b'#' => b'[',
        b'~' if (x + 2 * y) % 4 == 0
            && (at(1, 0) == b'#' || at(-1, 0) == b'#' || south == b'#') =>
        {
            b']'
        }
        b'~' if (x + 2 * y) % 5 == 0 || (x + 3 * y) % 7 == 3 => b';',
        _ => ch,
    }
}

fn path(mask: usize) -> Block {
    let mut b = Block::solid(0, 1);
    b.collision = [FLOOR; 4];
    for y in [0, 8, 16, 24] {
        b.fill(0, y, 32, 1, 2);
        let join = (y + 8) % 16;
        b.fill(join, y, 1, 8, 2);
        b.dot(join + 2, y + 2, 0);
        b.fill(join + 4, y + 5, 3, 1, 2);
    }
    for x in [0, 24] {
        if (x == 0 && mask & 8 != 0) || (x == 24 && mask & 2 != 0) {
            b.fill(x, 0, 8, 32, 3);
            b.fill(x + 1, 0, 5, 32, 2);
            b.fill(x + 2, 0, 1, 32, 0);
            b.fill(x + 3, 0, 2, 32, 1);
            for y in [0, 16] {
                b.fill(x, y, 8, 4, 3);
                b.fill(x + 1, y, 6, 2, 1);
                b.dot(x + 2, y, 0);
            }
        }
    }
    if mask & 1 != 0 {
        b.ink[..4].fill(1);
        b.fill(0, 0, 32, 8, 3);
        b.fill(0, 1, 32, 5, 2);
        b.fill(0, 1, 32, 1, 0);
        for x in [0, 16] {
            b.fill(x, 0, 4, 8, 3);
            b.fill(x, 0, 3, 5, 1);
            b.dot(x + 1, 1, 0);
        }
    }
    if mask & 4 != 0 {
        b.ink[12..].fill(1);
        b.fill(0, 24, 32, 8, 3);
        b.fill(0, 24, 32, 6, 2);
        b.fill(0, 24, 32, 1, 0);
        b.fill(0, 25, 32, 1, 1);
        for x in [0, 16] {
            b.fill(x, 24, 4, 8, 3);
            b.fill(x, 24, 3, 5, 1);
            b.dot(x + 1, 25, 0);
        }
    }
    b
}

fn cliff(face: bool) -> Block {
    let mut b = Block::solid(7, 3);
    for (y, shift) in [(0, 0), (16, 1)] {
        for x in [0, 8, 16, 24] {
            let n = if (x / 8 + shift) % 2 == 0 { 2 } else { 5 };
            b.fill(x, y + n, 7, 13 - n, 2);
            b.fill(x + 1, y + n - 1, 5, 1, 2);
            b.fill(x + 1, y + n, 3, 7, 1);
            b.fill(x + 4, y + n, 2, 2, 1);
            b.fill(x + 1, y + 13, 3, 2, 2);
            b.fill(x + 2, y + 10, 1, 3, 3);
        }
    }
    if face {
        b.fill(0, 16, 32, 16, 3);
        for x in [0, 8, 16, 24] {
            b.fill(x, 16, 6, 13, 2);
            b.fill(x + 1, 16, 2, 9, 1);
            b.fill(x, 17, 7, 3, 2);
            b.fill(x + 1, 17, 6, 1, 1);
            b.fill(x + 4, 24, 2, 7, 3);
        }
    }
    b
}

fn shadow() -> Block {
    let mut b = Block::solid(4, 2);
    b.fill(0, 0, 32, 9, 3);
    b.fill(0, 8, 7, 5, 3);
    b.fill(17, 7, 13, 4, 3);
    b.fill(22, 11, 4, 3, 3);
    b.fill(10, 13, 7, 1, 1);
    b.fill(12, 15, 4, 1, 3);
    b
}

fn shoal() -> Block {
    let mut b = pool(4);
    for (x, y) in [(0, 16), (8, 8), (16, 16)] {
        b.ink[y / 2 + x / 8] = 7;
        b.fill(x, y, 8, 8, 3);
        b.fill(x + 1, y + 3, 6, 4, 2);
        b.fill(x + 2, y + 2, 3, 3, 1);
        b.fill(x + 1, y + 8, 6, 1, 1);
    }
    b
}

fn underside() -> Block {
    let mut b = pool(4);
    b.ink[..4].fill(1);
    b.fill(0, 0, 32, 14, 3);
    b.fill(0, 0, 32, 5, 2);
    for x in [0, 16] {
        b.fill(x, 0, 4, 8, 1);
        b.fill(x + 2, 0, 2, 8, 2);
        b.fill(x, 14, 7, 1, 1);
    }
    b
}
