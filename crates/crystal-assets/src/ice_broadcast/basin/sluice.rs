//! A split spillway feeds the screen. Its outflow continues under the
//! service bridge. Fast water and submerged metal stay outside the deck.
use super::Block;

// Slots 1 through 3 are the latched valve, shut spillway and clear pool.
pub(super) const SYMBOLS: &[u8] = b"#oh~.|!=_-:UgwFJkVcRtb";
pub(super) const ROWS: &[&str] = &[
    "#==============#",
    "|===tbbt=======!",
    "|~w~FF~w~kcVcc.!",
    "|w~~JJ~~wk.:.c.!",
    "|~w~~~~w~k.:...!",
    "|gggRggggk.:.c.!",
    "|.------------.!",
    "|gk~w~~w~kg.:..!",
    "|wkw~~w~~kc..:.!",
    "|~k~~w~~wkc..U.!",
    "#______________#",
];

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'V' | b'o' => valve(ch == b'o'),
        b'F' | b'h' => weir(ch == b'h'),
        b'w' | b'~' | b'J' => water(ch),
        b'R' | b'g' => screen(ch == b'R'),
        b'k' => divider(),
        b't' | b'b' | b'c' => manifold(ch),
        _ => return None,
    })
}

fn manifold(ch: u8) -> Block {
    let mut b = Block::solid(1, 3);
    for (y, h, color) in [(5, 22, 2), (8, 9, 1), (9, 3, 0), (22, 2, 3)] {
        b.fill(0, y, 32, h, color);
    }
    for x in [0, 24] {
        b.fill(x, 2, 8, 27, 3);
        b.fill(x + 1, 3, 6, 25, 1);
        b.fill(x + 1, 4, 6, 6, 0);
        b.fill(x + 1, 19, 6, 8, 2);
        b.fill(x + 3, 7, 2, 2, 2);
    }
    if ch == b'b' {
        b.fill(7, 12, 18, 20, 3);
        b.fill(9, 13, 14, 19, 2);
        b.fill(10, 15, 6, 17, 1);
        b.fill(12, 16, 2, 16, 0);
    } else if ch == b't' {
        b.ink[5..7].fill(2);
        b.ink[9..11].fill(2);
        b.rim(8, 8, 16, 16, 3);
        b.stamp(
            11,
            12,
            &[
                "....11....",
                "....11....",
                "....11....",
                "11..11..11",
                ".11.11.11.",
                "..111111..",
                "...1111...",
                "....11....",
            ],
        );
    }
    b
}

fn valve(shut: bool) -> Block {
    let mut b = manifold(b'c');
    b.ink.fill(if shut { 5 } else { 3 });
    b.fill(0, 0, 32, 4, 3);
    b.fill(0, 28, 32, 4, 3);
    for y in 0usize..24 {
        for x in 0usize..24 {
            let (dx, dy) = ((2 * x + 1).abs_diff(24usize), (2 * y + 1).abs_diff(24usize));
            let radius = dx * dx + dy * dy;
            let spoke = if shut {
                dx.abs_diff(dy) <= 2
            } else {
                dx < 4 || dy < 4
            };
            let shade = match radius {
                0..=10 => 0,
                11..=45 => 2,
                46..=253 if spoke => 1,
                46..=253 => 3,
                254..=324 => 2,
                325..=442 if y < 8 => 0,
                325..=504 => 1,
                _ => 3,
            };
            b.dot(x + 4, y + 4, shade);
        }
    }
    b.fill(13, 1, 6, 2, 0);
    b.fill(13, 29, 6, 2, 0);
    b
}

fn weir(shut: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.fill(8, 0, 16, 6, 2);
    b.fill(10, 0, 6, 6, 1);
    b.fill(12, 0, 2, 6, 0);
    b.rim(0, 4, 32, 7, 2);
    if shut {
        for y in [12, 16, 20, 24] {
            b.fill(1, y, 30, 3, 2);
            b.fill(1, y, 30, 1, 1);
        }
        b.ink[12..].fill(5);
        b.fill(0, 29, 32, 2, 1);
    } else {
        b.ink[8..].fill(4);
        for (i, height) in [20, 18, 15, 17, 21, 19, 22].into_iter().enumerate() {
            let x = i * 4 + 2;
            b.fill(x, 32 - height, 4, height, 2);
            b.fill(x, 34 - height, 2, height - 2, 1);
            b.fill(x, 36 - height, 1, height - 7, 0);
            b.dot(x + 2, 28, 0);
        }
    }
    b
}

fn water(ch: u8) -> Block {
    let mut b = Block::solid(4, 2);
    for (x, y) in [(1, 3), (19, 2), (6, 12), (20, 21), (4, 26), (22, 30)] {
        b.fill(x, y, 6, 1, 1);
        b.fill(x + 6, y - 1, 3, 1, 1);
        b.fill(x + 3, y, 2, 1, 0);
    }
    if ch == b'J' {
        for (i, depth) in [10, 13, 8, 11, 16, 14, 9, 13].into_iter().enumerate() {
            let x = i * 4;
            b.fill(x, 0, 4, depth, 1);
            b.fill(x + 2, 0, 1, depth - 3, 0);
            b.fill(x, depth, 4, 3, 0);
            b.fill(x + 1, depth + 3, 2, 2, 1);
            b.dot(x + 3, depth + 7, 0);
        }
    } else if ch == b'w' {
        b.stamp(
            10,
            17,
            &[
                ".....1111100",
                "...111......",
                ".111..111...",
                "10..11......",
            ],
        );
    }
    b
}

fn screen(captive: bool) -> Block {
    let mut b = water(b'~');
    for x in (0..32).step_by(4) {
        b.fill(x, 3, 2, 27, 3);
        b.fill(x, 4, 1, 25, 1);
    }
    for y in [1, 11, 24] {
        b.fill(0, y, 32, 5, 3);
        b.fill(0, y + 1, 32, 2, 1);
        for x in [3, 12, 19, 28] {
            b.dot(x, y + 1, 3);
        }
    }
    if captive {
        b.ink.fill(2);
        b.fill(2, 14, 12, 16, 3);
        b.stamp(
            3,
            17,
            &[
                "....11....",
                "...1111...",
                "..111111..",
                ".11.11.11.",
                "11..11..11",
                "....11....",
                "....11....",
                "....11....",
            ],
        );
    } else {
        b.ink.fill(1);
    }
    b
}

fn divider() -> Block {
    let mut b = Block::solid(1, 3);
    b.fill(3, 0, 24, 32, 2);
    b.fill(4, 0, 3, 32, 1);
    b.fill(24, 0, 1, 32, 0);
    for y in [0, 16] {
        b.rim(9, y, 13, 16, 3);
        for i in [3, 6, 9] {
            b.fill(10 + i, y + 4, 1, 8, 1);
        }
    }
    b
}
