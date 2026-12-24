//! The two circuits share a steel tray. A pair of upright winders takes
//! the cable from the side walls down to the lower patch bays.
use super::pixels::Block;

pub(super) const ROWS: &[&str] = &[
    "#VVTVVTVV#",
    "|A..EHKBP!",
    "|.---X--.!",
    "|PI..EKIY!",
    "|.IEHHKXZ!",
    "|.L----J.!",
    "|YEKGEHKY!",
    "|Z..U..PZ!",
    "#________#",
];

pub(super) fn draw(symbol: u8) -> Option<Block> {
    match symbol {
        b'E' | b'H' | b'K' => Some(tray(symbol)),
        b'P' => Some(drum()),
        b'Y' | b'Z' => Some(winder(symbol == b'Y')),
        _ => None,
    }
}

// Straight spans and both end plates share the same cable cross-section.
// Use one palette per eight-pixel course, including at the plug collars.
fn tray(part: u8) -> Block {
    let mut b = Block::solid(1, 3);
    b.ink[4..8].fill(4);
    b.ink[8..12].fill(6);
    let start = if part == b'E' { 2 } else { 0 };
    let end = if part == b'K' { 30 } else { 32 };
    for (y, h, shade) in [(1, 6, 2), (2, 1, 1), (24, 6, 2), (24, 1, 1)] {
        b.fill(start, y, end - start, h, shade);
    }
    for x in [6, 22] {
        b.fill(x, 4, 4, 1, 3);
        b.fill(x, 27, 4, 1, 3);
    }
    for y in [8, 16] {
        for x in 0..32 {
            // The free span sags a little between the retaining clips.
            let drop = usize::from(part == b'H' && (5..27).contains(&x));
            for dy in [0, 4] {
                b.dot(x, y + dy + drop, 1);
                b.dot(x, y + dy + drop + 1, 2);
            }
        }
    }
    if part == b'H' {
        for x in [13, 17] {
            b.fill(x, 4, 2, 24, 3);
            b.fill(x, 4, 1, 23, 1);
            b.dot(x, 5, 0);
        }
        return b;
    }
    let left = part == b'E';
    let bay = if left { 0 } else { 16 };
    let collar = if left { 17 } else { 12 };
    let bolt = if left { 13 } else { 17 };
    b.ink[4 + bay / 8..6 + bay / 8].fill(1);
    b.ink[8 + bay / 8..10 + bay / 8].fill(1);
    b.rim(bay, 0, 16, 30, 2);
    for y in [8, 16] {
        // Empty socket next to each plugged pair.
        b.stamp(
            if left { 2 } else { 24 },
            y,
            &[".1111.", "103321", "133332", "133332", "123321", ".2222."],
        );
        b.fill(if left { 9 } else { 16 }, y - 1, 7, 8, 3);
        for offset in [0, 4] {
            b.fill(if left { 10 } else { 16 }, y + offset, 6, 2, 1);
            b.dot(bolt, y + offset, 0);
            b.fill(collar, y + offset, 3, 2, 1);
            b.dot(collar + 1, y + offset, 0);
        }
    }
    b.fill(bay + 3, 4, 10, 2, 3);
    b.fill(bay + 4, 4, if left { 7 } else { 3 }, 1, 0);
    b
}

// A horizontal drum on a low stand. Deep flanges hold the diagonal
// copper windings, with a bare steel axle at each end.
fn drum() -> Block {
    let mut b = Block::solid(1, 3);
    for row in 0..3 {
        b.ink[row * 4 + 1..row * 4 + 3].fill(2);
    }
    for y in 5..24 {
        for x in 8..24 {
            let wire = (x + y / 5) % 3;
            let shade = match (y, wire) {
                (19.., 0) => 3,
                (_, 0) | (19.., _) => 2,
                (8..=10, _) => 0,
                _ => 1,
            };
            b.dot(x, y, shade);
        }
    }
    for x in [3, 24] {
        b.fill(x + 1, 2, 3, 25, 2);
        b.fill(x, 5, 5, 19, 2);
        b.fill(x, 6, 1, 16, 1);
        b.fill(x + 1, 3, 3, 2, 1);
        b.fill(x + 1, 4, 1, 6, 0);
        b.fill(x + 3, 7, 1, 15, 3);
        b.rim(x - 2, 11, 8, 7, 2);
        b.fill(x + 1, 18, 2, 9, 1);
    }
    b.fill(2, 27, 28, 3, 2);
    b.fill(3, 27, 26, 1, 1);
    b
}

// Upper and lower rollers face one another across the block boundary.
// The cyan pair descends one side and returns on the other.
fn winder(top: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for row in 0..4 {
        b.ink[row * 4 + 1..row * 4 + 3].fill(4);
    }
    for x in [1, 26] {
        b.fill(x, 0, 5, 32, 2);
        b.fill(x + 1, 0, 1, 32, 1);
        b.rim(x - 1, if top { 10 } else { 14 }, 7, 8, 2);
    }
    let y = if top { 12 } else { 20 };
    for x in [8, 11, 19, 22] {
        b.fill(x, if top { y } else { 0 }, 2, 20, 2);
        b.fill(x, if top { y } else { 0 }, 1, 20, 1);
    }
    for dy in 0..8 {
        let inset = [5, 3, 2, 1, 1, 0, 0, 0][dy];
        let row = if top { y - 7 + dy } else { y + 6 - dy };
        b.fill(8 + inset, row, 16 - 2 * inset, 1, 2);
        b.fill(9 + inset, row, 14 - 2 * inset, 1, 1);
    }
    let hub = y - 1;
    b.rim(11, hub - 3, 10, 9, 3);
    b.fill(15, hub, 2, 3, 1);
    b.dot(15, hub, 0);
    b.fill(4, if top { 1 } else { 27 }, 24, 3, 2);
    b.fill(5, if top { 1 } else { 27 }, 22, 1, 1);
    b
}
