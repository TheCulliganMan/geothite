//! The quay is timber against steel, with a folded boom, grab chains and
//! the loaded shuttle boats. Only the pier and raised pontoon can be walked.
use super::{Block, FLOOR, patch};

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'_' | b'P' | b'+' | b'<' | b'>' => pier(ch),
        b'B' | b'V' | b'W' => hull(ch),
        b'v' | b'u' => deckhouse(ch == b'v'),
        b'l' | b'C' => crane(ch == b'C'),
        b'J' | b'w' => tackle(ch == b'w'),
        b'Y' => drum(),
        _ => return None,
    })
}

fn pier(ch: u8) -> Block {
    let mut b = Block::solid(6, 1);
    b.collision = [FLOOR; 4];
    for i in 0..4 {
        let x = i * 8;
        if ch == b'P' || ch == b'>' {
            b.fill(0, x, 32, 1, 2);
            b.fill(0, x + 1, 32, 1, 0);
            b.dot(4, x + 3, 3);
            b.dot(27, x + 3, 3);
        } else {
            b.fill(x, 0, 1, 32, 2);
            b.fill(x + 1, 0, 1, 32, 0);
            b.dot(x + 4, 3, 2);
            b.dot(x + 4, 28, 2);
        }
    }
    if ch == b'>' {
        for i in 0..4 {
            patch(
                &mut b,
                i * 4,
                6,
                [
                    "32111111", "32000000", "32111111", "32112111", "32111111", "32111111",
                    "32111111", "32111111",
                ],
            );
            patch(
                &mut b,
                i * 4 + 3,
                6,
                [
                    "11111223", "00000223", "11111223", "11121223", "11111223", "11111223",
                    "11111223", "11111223",
                ],
            );
        }
    } else if ch != b'P' {
        for i in 0..4 {
            patch(
                &mut b,
                i + 12,
                6,
                [
                    "20111111", "20112111", "22222222", "11111111", "33333333", "22222222",
                    "22222222", "33333333",
                ],
            );
            if ch != b'<' {
                patch(
                    &mut b,
                    i,
                    6,
                    [
                        "33333333", "00000000", "11111111", "22222222", "20111111", "20111111",
                        "20111111", "20111111",
                    ],
                );
            }
        }
        if ch == b'+' {
            for i in [12, 15] {
                patch(
                    &mut b,
                    i,
                    1,
                    [
                        "31111113", "30111113", "32222223", "33111133", "33112233", "33222233",
                        "33333333", "33333333",
                    ],
                );
            }
            for i in [0, 3] {
                patch(
                    &mut b,
                    i,
                    2,
                    [
                        "33333333", "31000013", "31111113", "32222223", "33211233", "33222233",
                        "32222223", "33333333",
                    ],
                );
            }
        }
    }
    b
}

fn hull(ch: u8) -> Block {
    let mut b = Block::solid(1, 3);
    b.ink[..4].fill(2);
    b.ink[12..].fill(4);
    b.fill(0, 1, 32, 5, 1);
    b.fill(0, 1, 32, 1, 0);
    b.fill(0, 7, 32, 15, 2);
    b.fill(0, 21, 32, 1, 1);
    for x in [0, 16] {
        b.fill(x + 4, 10, 8, 8, 3);
        b.fill(x + 5, 11, 6, 6, 1);
        b.fill(x + 6, 12, 4, 4, 3);
        b.fill(x + 6, 11, 3, 1, 0);
        b.fill(x + 1, 26, 9, 1, 2);
    }
    if ch != b'V' {
        let bow = ch == b'B';
        for y in 0..24 {
            let width = if bow { y * 2 / 3 } else { y / 3 };
            let x = if bow { 0 } else { 32 - width };
            b.fill(x, y, width, 1, 3);
        }
    }
    b
}

fn deckhouse(cabin: bool) -> Block {
    let mut b = Block::solid(if cabin { 1 } else { 6 }, 3);
    b.ink[..4].fill(4);
    if cabin {
        b.fill(5, 2, 7, 6, 2);
        b.fill(6, 2, 2, 6, 0);
        b.fill(1, 8, 30, 23, 0);
        b.fill(0, 8, 32, 3, 1);
        b.ink[4..8].fill(4);
        for x in [0, 8, 16, 24] {
            b.fill(x + 1, 12, 6, 9, 3);
            b.fill(x + 2, 13, 4, 4, 1);
            b.fill(x + 3, 14, 1, 1, 0);
        }
        b.fill(11, 23, 10, 9, 2);
        b.fill(13, 24, 6, 4, 3);
    } else {
        b.fill(0, 8, 32, 3, 1);
        for x in (0..32).step_by(4) {
            b.fill(x, 12, 3, 18, 2);
            b.fill(x, 12, 1, 18, 1);
        }
        b.fill(0, 26, 32, 1, 0);
    }
    b
}

fn crane(horizontal: bool) -> Block {
    let mut b = Block::solid(2, 3);
    for i in 0..16 {
        let row = if horizontal { i / 4 } else { i % 4 };
        match row {
            0 | 3 if horizontal => patch(
                &mut b,
                i,
                2,
                [
                    "33333333", "11111111", "00000000", "11111111", "22233222", "22222222",
                    "33333333", "33333333",
                ],
            ),
            0 | 3 => patch(
                &mut b,
                i,
                2,
                [
                    "31011223", "31011223", "31011223", "31011333", "31011333", "31011223",
                    "31011223", "31011223",
                ],
            ),
            _ if (i / 4 + i % 4) % 2 == 0 => patch(
                &mut b,
                i,
                2,
                [
                    "11333333", "11133333", "21113333", "32111333", "33211133", "33321113",
                    "33332111", "33333211",
                ],
            ),
            _ => patch(
                &mut b,
                i,
                2,
                [
                    "33333311", "33333111", "33331112", "33311123", "33111233", "31112333",
                    "11123333", "11233333",
                ],
            ),
        }
    }
    b
}

fn tackle(hook: bool) -> Block {
    let mut b = Block::solid(4, 3);
    for x in [11, 19] {
        b.fill(x, 0, 2, if hook { 16 } else { 32 }, 1);
        b.fill(x, 0, 1, if hook { 16 } else { 32 }, 0);
    }
    b.ink[5..7].fill(2);
    b.ink[9..11].fill(2);
    b.rim(8, 9, 16, 13, 2);
    b.fill(10, 13, 12, 4, 1);
    b.fill(12, 13, 8, 1, 0);
    if hook {
        b.stamp(
            11,
            22,
            &[
                "....00....",
                "....00....",
                "....001...",
                "......01..",
                ".......01.",
                "11.....01.",
                "01....01..",
                ".000000...",
            ],
        );
    }
    b
}

fn drum() -> Block {
    let mut b = Block::solid(1, 3);
    b.fill(0, 3, 32, 25, 2);
    b.ink[4..12].fill(2);
    for x in (0..32).step_by(4) {
        b.fill(x, 8, 3, 16, 2);
        b.fill(x, 10, 3, 7, 1);
        b.fill(x, 11, 2, 2, 0);
    }
    for x in [2, 26] {
        b.fill(x, 2, 4, 27, 1);
        b.fill(x, 3, 1, 17, 0);
    }
    b
}
