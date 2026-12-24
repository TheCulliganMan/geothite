//! Studio and transmission equipment. Every working indicator changes both
//! colour and shape, including the positions of the patch levers.
use super::fixtures::deck;
use super::pixels::Block;

pub(super) fn channel(number: u8) -> Block {
    let mut b = deck(b'-', true);
    b.fill(11, 1, 10, 9, 3);
    b.fill(12, 2, 8, 7, 2);
    b.word(15, 3, match number {
        b'1' => "1",
        b'2' => "2",
        _ => "3",
    }, 0);
    b
}

pub(super) fn order() -> Block {
    let mut b = Block::solid(2, 3);
    b.rim(0, 0, 32, 29, 3);
    b.fill(3, 4, 26, 20, 2);
    b.fill(4, 5, 24, 18, 3);
    b.word(6, 9, "2>3>1", 0);
    for x in [6, 14, 22] {
        b.fill(x, 17, 3, 2, 1);
    }
    b.fill(14, 26, 4, 1, 0);
    b
}

pub(super) fn patch(on: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 30, 2);
    b.ink[0..8].fill(2);
    b.fill(3, 3, 26, 12, 3);
    b.fill(4, 4, 24, 10, 0);
    for x in (7..26).step_by(3) {
        b.fill(x, 5, 1, if x == 16 { 3 } else { 2 }, 3);
    }
    for k in 0..7 {
        let x = if on { 16 + k } else { 16 - k };
        b.fill(x, 12 - k, 2, 1, 2);
    }
    b.fill(14, 12, 4, 2, 3);
    for x in [3, 9] {
        b.fill(x, 17, 4, 10, 3);
        b.fill(x, if on { 18 } else { 23 }, 4, 3, 1);
        b.fill(x, if on { 19 } else { 24 }, 4, 1, 0);
    }
    for i in [10, 11, 14, 15] {
        b.ink[i] = if on { 5 } else { 3 };
    }
    b.fill(16, 16, 14, 13, 3);
    b.fill(17, if on { 17 } else { 21 }, 12, 7, 1);
    b.fill(18, if on { 17 } else { 21 }, 10, 1, 0);
    if on {
        b.stamp(20, 18, &["....33", "...33.", "3.33..", "333...", ".3...."]);
    } else {
        b.fill(20, 24, 6, 1, 3);
    }
    b
}

pub(super) fn reels(loaded: bool) -> Block {
    let mut b = Block::solid(6, 3);
    b.rim(0, 0, 32, 30, 2);
    b.fill(2, 3, 28, 17, 3);
    b.ink[..8].fill(1);
    for x in [3, 17] {
        b.stamp(x, 4, &[
            "...000000...", "..01111110..", ".0111331110.", "011133331110",
            "011113311110", "011110011110", "011110011110", "013311113310",
            "013331133310", ".0111111110.", "..01111110..", "...000000...",
        ]);
    }
    b.fill(6, 16, 1, 3, 1);
    b.fill(25, 16, 1, 3, 1);
    b.fill(7, 18, 18, 1, 1);
    b.fill(12, 16, 8, 3, 0);
    for x in [4, 10, 16, 22] {
        b.fill(x, 22, 5, 5, 3);
        b.fill(x, if loaded { 23 } else { 22 }, 5, 2, 1);
    }
    b
}

pub(super) fn recorder(loaded: bool) -> Block {
    let mut b = reels(loaded);
    b.ink[8..].fill(if loaded { 5 } else { 3 });
    b.fill(3, 20, 26, 8, 3);
    if loaded {
        b.stamp(5, 21, &["1....", "111..", "11111", "111..", "1...."]);
        b.word(12, 21, "SET", 0);
    } else {
        b.stamp(5, 21, &[".111.", "11111", "11111", "11111", ".111."]);
        b.word(12, 21, "REC", 0);
    }
    b
}

pub(super) fn beacon() -> Block {
    let mut b = Block::solid(4, 3);
    b.rim(0, 0, 32, 30, 3);
    b.fill(3, 4, 26, 18, 2);
    b.fill(4, 5, 24, 16, 3);
    b.word(12, 11, "FM", 0);
    for i in 0..5 {
        b.fill(5, 8 + i * 2, 2 + i.min(4 - i), 1, 1);
        b.fill(25 - i.min(4 - i), 8 + i * 2, 2 + i.min(4 - i), 1, 1);
    }
    for x in [5, 11, 17, 23] {
        b.fill(x, 25, 4, 1, 1);
    }
    b
}

pub(super) fn mic(off: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 31, 2);
    b.ink[..4].fill(if off { 5 } else { 3 });
    b.fill(4, 1, 24, 7, 3);
    if off {
        b.word(8, 2, "LIVE", 1);
    } else {
        b.word(5, 2, "ON AIR", 0);
    }
    // The suspended ribbon microphone sits directly over its interaction
    // square, with the folded paper script to the left.
    b.fill(3, 12, 11, 14, 3);
    b.fill(4, 11, 9, 13, 0);
    for y in [13, 15, 17, 21] {
        b.fill(5, y, 6, 1, 1);
    }
    b.stamp(17, 9, &[
        "....33333....", "...3000003...", "..300111103..", "..301333113..",
        "..301111113..", "..301333113..", "3.301111113.3", "3.301333113.3",
        "3.301111113.3", "3.301333113.3", "3.311111113.3", ".3.3111113.3.",
        "..3.33333.3..", "...3333333...", ".....303.....", ".....303.....",
        "..333313333..", ".30000000003.", ".33333333333.",
    ]);
    b
}

pub(super) fn levels(off: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 31, 2);
    b.fill(2, 3, 28, 12, 3);
    b.ink[..8].fill(if off { 5 } else { 4 });
    for (i, n) in [3, 5, 2, 4, 3, 2, 5, 4, 1].into_iter().enumerate() {
        for step in 0..if off { 3 } else { n } {
            b.fill(3 + i * 3, 13 - step * 2, 2, 1, if step == 4 { 0 } else { 1 });
        }
    }
    for (i, y) in [21, 17, 20, 23, 19].into_iter().enumerate() {
        let x = i * 5 + 4;
        b.fill(x + 1, 17, 2, 11, 3);
        b.fill(x, if off { 24 } else { y }, 4, 3, 1);
        b.fill(x, if off { 25 } else { y + 1 }, 4, 1, 0);
    }
    b
}
