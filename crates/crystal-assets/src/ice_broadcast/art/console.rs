//! Studio and transmission equipment. Every working indicator changes both
//! colour and shape, including the positions of the patch levers.
use super::pixels::Block;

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

pub(super) fn reels(loaded: bool) -> Block {
    let mut b = Block::solid(6, 3);
    b.rim(0, 0, 32, 30, 2);
    b.fill(2, 3, 28, 17, 3);
    b.ink[..8].fill(1);
    for x in [3, 17] {
        b.stamp(
            x,
            4,
            &[
                "...000000...",
                "..01111110..",
                ".0111331110.",
                "011133331110",
                "011113311110",
                "011110011110",
                "011110011110",
                "013311113310",
                "013331133310",
                ".0111111110.",
                "..01111110..",
                "...000000...",
            ],
        );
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
