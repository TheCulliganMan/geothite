//! Every barge has a separate machinery deck and a deep hull with a
//! rubbing strake. The east capstan sits across the pier from the lever.
use super::super::super::art::pixels::FLOOR;
use super::super::Block;
use super::equipment;

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'L' | b'm' | b'r' => hull(ch),
        b'a' | b'b' => container(ch == b'a'),
        b'd' => cabin(),
        b'T' => boom(),
        b'J' => {
            let mut b = boom();
            b.ink[12..].fill(2);
            b.fill(0, 24, 32, 8, 3);
            b.fill(2, 25, 28, 5, 1);
            b
        }
        b'G' => trestle(),
        b'K' => hook(),
        b'W' => capstan(),
        b'M' => cleat(),
        b'-' => wharf(),
        b'u' => {
            let mut b = wharf();
            b.fill(14, 0, 4, 32, 3);
            b.fill(15, 0, 1, 32, 0);
            b
        }
        _ => return equipment::draw(ch),
    })
}

fn hull(part: u8) -> Block {
    let mut b = Block::solid(1, 3);
    b.ink[..4].fill(2);
    b.ink[12..].fill(4);
    for x in 0..32 {
        // A high flared bow at the left, square transom at the right.
        let rise = if part == b'L' { (31 - x) / 4 } else { 0 };
        let inset = if part == b'L' {
            (31 - x) / 2
        } else if part == b'r' {
            x / 8
        } else {
            0
        };
        b.fill(x, 0, 1, 5 - rise.min(5), 1);
        b.fill(x, 6 - rise.min(6), 1, 2, 0);
        b.fill(x, 9 - rise, 1, 13 + rise - inset, 2);
        b.fill(x, 10 - rise, 1, 2, 1);
        b.fill(x, 25 - inset, 1, 7 + inset, 2);
        if inset > 0 {
            b.fill(x, 25 - inset, 1, 2, 1);
        }
    }
    for x in [8, 24] {
        if x == 8 && part == b'L' {
            continue;
        }
        b.fill(x - 3, 12, 6, 7, 3);
        b.fill(x - 2, 13, 4, 5, 1);
        b.fill(x - 1, 14, 2, 3, 3);
        b.fill(x - 2, 13, 2, 1, 0);
        b.fill(x + 4, 10, 2, 1, 0);
    }
    b.fill(0, 29, 7, 1, 1);
    b.fill(22, 27, 8, 1, 1);
    b
}

fn container(ochre: bool) -> Block {
    let mut b = Block::solid(if ochre { 6 } else { 7 }, 3);
    b.ink[..4].fill(4);
    b.fill(0, 0, 32, 8, 2);
    b.rim(0, 8, 32, 24, 2);
    b.fill(2, 10, 28, 3, 1);
    for x in (3..30).step_by(4) {
        b.fill(x, 14, 3, 14, 3);
        b.fill(x, 14, 2, 14, 1);
    }
    for y in [12, 27] {
        b.fill(1, y, 30, 2, 3);
        b.fill(2, y, 28, 1, 0);
    }
    b
}

fn cabin() -> Block {
    let mut b = Block::solid(1, 3);
    b.ink[..4].fill(4);
    b.fill(0, 0, 32, 8, 2);
    b.fill(20, 1, 6, 9, 3);
    b.fill(21, 2, 2, 7, 1);
    b.fill(5, 4, 3, 5, 0);
    b.fill(2, 8, 28, 23, 0);
    b.fill(0, 9, 32, 3, 1);
    b.ink[4..8].fill(4);
    for x in [4, 10, 16, 22] {
        b.fill(x, 13, 5, 7, 3);
        b.fill(x + 1, 14, 3, 3, 1);
    }
    b.fill(13, 22, 6, 10, 2);
    b.fill(14, 23, 4, 3, 3);
    b.fill(19, 26, 10, 1, 1);
    b
}

fn boom() -> Block {
    let mut b = Block::solid(2, 3);
    b.ink[..4].fill(4);
    b.ink[12..].fill(4);
    for y in [0, 24] {
        b.fill(0, y, 32, 8, 2);
    }
    b.fill(0, 8, 32, 2, 1);
    b.fill(0, 9, 32, 1, 0);
    b.fill(0, 21, 32, 2, 1);
    for x in [0, 16] {
        for i in 0..8 {
            b.fill(x + i, 11 + i, 2, 2, 1);
            b.fill(x + 14 - i, 11 + i, 2, 2, 1);
        }
        b.fill(x + 7, 17, 2, 4, 1);
    }
    b
}

fn trestle() -> Block {
    let mut b = Block::solid(2, 3);
    for x in [0, 24] {
        b.fill(x, 0, 8, 32, 2);
        b.fill(x + 2, 0, 4, 32, 1);
        b.fill(x + 3, 0, 1, 32, 0);
    }
    for y in [0, 16] {
        for n in 0..14 {
            b.fill(8 + n, y + n, 3, 1, 1);
            b.fill(21 - n, y + n, 3, 1, 2);
        }
        b.fill(8, y + 14, 16, 2, 1);
    }
    b
}

fn hook() -> Block {
    let mut b = Block::solid(4, 2);
    for x in [11, 19] {
        b.fill(x, 0, 3, 15, 3);
        b.fill(x + 1, 0, 1, 12, 0);
    }
    b.ink[9..11].fill(2);
    b.fill(8, 13, 16, 9, 3);
    for n in [9, 14, 19] {
        b.fill(n, 16, 3, 5, 1);
    }
    b.stamp(
        11,
        22,
        &[
            "....33....",
            "....03....",
            "....03....",
            "....0333..",
            "......003.",
            "33.....03.",
            "03.....03.",
            ".0333303..",
            "..00003...",
        ],
    );
    b
}

fn capstan() -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 32, 2);
    b.ink[4..12].fill(2);
    b.fill(1, 8, 30, 16, 3);
    for x in (5..27).step_by(3) {
        b.fill(x, 9, 2, 14, 2);
        b.fill(x, 11, 2, 8, 1);
        b.dot(x, 12, 0);
    }
    for x in [2, 27] {
        b.fill(x, 5, 3, 22, 1);
    }
    b.fill(14, 17, 4, 15, 3);
    b.fill(15, 17, 1, 15, 0);
    b
}

fn cleat() -> Block {
    let mut b = Block::solid(4, 2);
    b.ink[5..7].fill(2);
    b.ink[9..11].fill(2);
    for x in [12, 18] {
        b.fill(x, 0, 2, 32, 3);
        b.fill(x, 0, 1, 32, 0);
    }
    b.rim(8, 8, 16, 16, 3);
    b.fill(10, 14, 12, 4, 1);
    b.fill(11, 14, 10, 1, 0);
    b
}

fn wharf() -> Block {
    let mut b = Block::solid(0, 1);
    b.collision = [FLOOR; 4];
    for x in [0, 8, 16, 24] {
        b.fill(x, 0, 1, 32, 2);
        for y in [7, 24] {
            b.dot(x + 3, y, 3);
        }
    }
    for y in [0, 27] {
        b.fill(0, y, 32, 5, 2);
        b.fill(0, y + 1, 32, 1, 0);
        b.fill(0, y + 4, 32, 1, 3);
    }
    b
}
