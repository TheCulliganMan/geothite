//! The control room looks through double glazing at the live room. The
//! long foreground desk is a single surface split across four metatiles.
use super::fixtures::deck;
use super::pixels::Block;

pub(super) const ROWS: &[&str] = &[
    "#tggnggt#",
    "|a..N..M!",
    "|.s.s.s.!",
    "|.1-2-3.!",
    "|a.dkhea!",
    "|U..q..t!",
    "#_______#",
];

pub(super) fn draw(symbol: u8) -> Option<Block> {
    Some(match symbol {
        b't' => baffles(),
        b'g' | b'n' => glass(symbol == b'n'),
        b's' | b'O' => strip(symbol == b'O'),
        b'1'..=b'3' => channel(symbol),
        b'd' | b'k' | b'h' | b'e' => desk(symbol),
        b'q' => chair(),
        _ => return None,
    })
}

fn baffles() -> Block {
    let mut b = Block::solid(6, 3);
    for x in [0, 16] {
        for y in [0, 16] {
            b.rim(x, y, 16, 16, 2);
            for i in [3, 7, 11] {
                if x == y {
                    b.fill(x + i, y + 2, 2, 12, 3);
                    b.fill(x + i, y + 3, 1, 10, 1);
                } else {
                    b.fill(x + 2, y + i, 12, 2, 3);
                    b.fill(x + 3, y + i, 10, 1, 1);
                }
            }
        }
    }
    b
}

fn glass(booth: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.fill(0, 3, 32, 2, 1);
    b.fill(1, 6, 30, 18, 2);
    b.fill(2, 7, 28, 3, 3);
    b.fill(2, 21, 28, 2, 3);
    b.ink[12..].fill(6);
    b.fill(0, 25, 32, 4, 2);
    b.fill(0, 25, 32, 1, 0);
    b.fill(0, 26, 32, 1, 1);
    if booth {
        // An overhead vocal mic, shock mount and cable behind the glass.
        b.ink[5..7].fill(4);
        b.ink[9..11].fill(4);
        b.fill(15, 5, 2, 6, 0);
        b.stamp(
            9,
            9,
            &[
                "1...333333...1",
                "1..30000003..1",
                "1..30111103..1",
                "1..30000003..1",
                "1..30111103..1",
                ".1.30000003.1.",
                "..1301111031..",
                "...30000003...",
                "....311113....",
                ".....3333.....",
            ],
        );
    } else {
        for i in 0..15 {
            b.fill(18 - i, 8 + i, 3, 1, 1);
            b.dot(23 - i, 8 + i, 1);
        }
    }
    b
}

// Keep the number to the left of the player's position at each fader.
fn channel(number: u8) -> Block {
    let mut b = deck(b'.', true);
    let left = if number == b'1' { 8 } else { 0 };
    let end = if number == b'3' { 23 } else { 32 };
    for (i, shade) in [2, 3, 0, 3, 2].into_iter().enumerate() {
        b.fill(left, i + 3, end - left, 1, shade);
        b.fill(18 + i, 0, 1, 6, shade);
    }
    b.fill(17, 2, 7, 7, 3);
    b.fill(19, 4, 3, 3, 1);
    b.dot(20, 5, 0);
    b.fill(3, 0, 11, 11, 3);
    b.fill(4, 1, 9, 9, 2);
    b.word(
        7,
        3,
        match number {
            b'1' => "1",
            b'2' => "2",
            _ => "3",
        },
        0,
    );
    b
}

fn strip(live: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 1, 32, 28, 2);
    b.ink[..4].fill(4);
    for (i, segments) in [2, 5, 3, 4, 6, 3, 1, 2, 4].into_iter().enumerate() {
        b.fill(3 + i * 3, 3, 2, 6, 3);
        b.fill(3 + i * 3, 9 - segments, 2, segments, 1);
    }
    for (x, y) in [(4, 13), (10, 17), (16, 12)] {
        b.fill(x, 11, 3, 14, 3);
        b.fill(x + 1, 12, 1, 12, 1);
        b.fill(x - 1, y, 5, 4, 3);
        b.fill(x - 1, y, 5, 2, 0);
    }
    for i in [7, 11] {
        b.ink[i] = if live { 5 } else { 3 };
    }
    b.fill(23, 9, 8, 15, 3);
    let y = if live { 10 } else { 16 };
    b.fill(24, y, 6, 7, 1);
    b.fill(24, y, 6, 1, 0);
    if live {
        b.stamp(
            24,
            y + 1,
            &[".....0", "....00", "0..00.", "0000..", ".00..."],
        );
    } else {
        b.fill(25, y + 3, 4, 1, 3);
    }
    b.fill(18, 28, 5, 4, 3);
    b.fill(20, 29, 1, 3, 0);
    b
}

fn desk(part: u8) -> Block {
    let mut b = Block::solid(6, 3);
    b.fill(0, 1, 32, 2, 1);
    b.fill(0, 4, 32, 19, 2);
    b.fill(0, 24, 32, 5, 2);
    b.fill(0, 24, 32, 1, 0);
    b.fill(0, 25, 32, 1, 1);
    match part {
        b'k' => microphone(&mut b),
        b'h' => headphones(&mut b),
        _ => {
            b.ink[..12].fill(1);
            b.rim(1, 2, 30, 21, 2);
            for i in 0..7 {
                let x = 3 + i * 4;
                b.fill(x, 5, 2, 3, 3);
                b.dot(x, 5, 0);
                b.fill(x, 10, 2, 10, 3);
                let y = 10 + (i * 5) % 8;
                b.fill(x, y, 3, 3, 1);
                b.fill(x, y, 3, 1, 0);
            }
        }
    }
    b
}

fn microphone(b: &mut Block) {
    b.ink[..12].fill(1);
    b.fill(0, 4, 32, 19, 3);
    // Two parallel sprung arms pivot on the left edge of the console.
    for n in 0..14 {
        b.fill(3 + n, 15 - n, 2, 2, 1);
        b.dot(4 + n, 18 - n, 0);
    }
    b.fill(2, 16, 4, 6, 2);
    b.fill(1, 20, 7, 2, 1);
    b.fill(15, 2, 10, 2, 1);
    b.stamp(
        13,
        3,
        &[
            ".....000000.....",
            "....01111110....",
            "...0122222210...",
            "...0100000010...",
            "...0122222210...",
            "...0100000010...",
            "01.0122222210.10",
            "01.0100000010.10",
            "01.0122222210.10",
            "01.0100000010.10",
            "01.0122222210.10",
            "01..01111110..10",
            ".01..000000..10.",
            "..01........10..",
            "...0111111110...",
            "....00000000....",
            ".......00.......",
            ".......00.......",
            "....11111111....",
        ],
    );
}

fn headphones(b: &mut Block) {
    b.ink[..12].fill(0);
    b.fill(2, 5, 12, 16, 3);
    b.fill(1, 4, 12, 16, 0);
    for (y, w) in [(6, 6), (9, 8), (11, 7), (13, 8), (16, 4)] {
        b.fill(3, y, w, 1, 2);
    }
    b.stamp(
        15,
        5,
        &[
            "....33333333....",
            "..330000000033..",
            ".30333333333303.",
            "3033........3303",
            "303..........303",
            "303..........303",
            "303..........303",
            "30333......33303",
            "331103....301133",
            "301103....301103",
            "301103....301103",
            "301103....301103",
            ".31103....30113.",
            "..333......333..",
        ],
    );
    b.fill(18, 19, 1, 3, 3);
    b.fill(19, 21, 13, 1, 3);
}

fn chair() -> Block {
    let mut b = Block::solid(6, 3);
    b.fill(3, 1, 26, 12, 2);
    b.fill(5, 2, 22, 4, 1);
    for x in [0, 26] {
        b.rim(x, 7, 6, 12, 2);
    }
    b.rim(6, 8, 20, 17, 2);
    b.fill(9, 11, 14, 10, 1);
    for x in [11, 15, 19] {
        b.fill(x, 13, 2, 7, 2);
    }
    b.fill(14, 24, 4, 4, 1);
    b.fill(6, 27, 20, 2, 2);
    for x in [5, 14, 23] {
        b.fill(x, 29, 4, 2, 1);
    }
    b
}
