//! The armature spans eight blocks. Windings and axle run continuously
//! behind the flywheel, below the upper service catwalk.
use super::Block;

pub(super) const SYMBOLS: &[u8] = b"#.|!=_-:UIPchbk~ABCDEFGHMNRQ";
pub(super) const ROWS: &[&str] = &[
    "#=============#",
    "|hccbhccbh..I.!",
    "|~kk~kk~kk...:!",
    "|~cc~cc~cc:.cc!",
    "|Q========P===!",
    "|-------------!",
    "|:..hbbh...:..!",
    "|:..ABCDRRRRM.!",
    "|:..EFGH...:N.!",
    "|:..kkkk...:..!",
    "|U..cchcc.....!",
    "#_____________#",
];

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'Q' => super::floor::stairs("FORK"),
        b'A'..=b'H' => armature(usize::from(ch - b'A')),
        b'h' => terminals(),
        b'c' | b'k' => windings(ch == b'k'),
        b'b' => bolt(),
        b'~' => penstock(),
        b'M' | b'N' => controller(ch == b'M'),
        b'R' => {
            let mut b = super::floor::deck(b'.');
            for y in [20, 26] {
                b.fill(0, y, 32, 4, 2);
                b.fill(0, y + 1, 32, 1, 3);
                b.fill(0, y + 2, 32, 1, 0);
            }
            b
        }
        _ => return None,
    })
}

fn controller(meter: bool) -> Block {
    let mut b = Block::solid(1, 3);
    b.rim(0, 0, 32, 32, 2);
    if meter {
        b.ink[..8].fill(4);
        b.fill(3, 3, 26, 13, 3);
        for (i, h) in [2, 3, 5, 8, 9, 7, 4, 2].into_iter().enumerate() {
            b.fill(5 + i * 3, 14 - h, 2, h, 1);
            b.fill(5 + i * 3, 14 - h, 2, 1, 0);
        }
        for x in [4, 13, 22] {
            b.rim(x, 19, 7, 8, 3);
        }
    } else {
        for x in [4, 12, 20] {
            b.fill(x, 4, 7, 24, 3);
            b.fill(x + 2, 4, 3, 23, 1);
            b.fill(x + 1, 12, 5, 5, 0);
        }
        b.ink[4..8].fill(6);
    }
    b
}

fn armature(index: usize) -> Block {
    let mut b = Block::solid(1, 3);
    let x0 = index % 4 * 32;
    let y0 = index / 4 * 32;
    for sx in 0..4 {
        for sy in 0..4 {
            let axis = (x0 + sx * 8 + 4).abs_diff(64);
            b.ink[sy * 4 + sx] = match axis {
                0..=16 => 4,
                33..=48 => 6,
                _ => 1,
            };
        }
    }
    for y in 0..32 {
        for x in 0..32 {
            let u = (x0 + x) as i32 - 64;
            let v = (y0 + y) as i32 - 32;
            let radius = u * u + v * v;
            let shade = match radius {
                0..=15 => 0,
                16..=40 => 2,
                41..=63 => 0,
                64..=98 => 3,
                99..=457 => {
                    // Inclined, swept blades are tangent to the central hub.
                    let (a, b) = if u.abs() > v.abs() { (u, v) } else { (v, -u) };
                    let pitch = (b * 32 / a + radius / 26).rem_euclid(16);
                    match pitch {
                        0..=2 => 0,
                        3..=7 => 1,
                        8..=10 => 2,
                        _ => 3,
                    }
                }
                458..=526 => 3,
                527..=603 => 0,
                604..=751 if v < -5 => 1,
                604..=751 => 2,
                752..=817 => 3,
                _ => bearing(u.abs(), v),
            };
            b.dot(x, y, shade);
        }
    }
    b
}

fn bearing(x: i32, y: i32) -> u8 {
    let height = y.abs();
    match x {
        0..=31 if height > 26 => {
            if height == 28 {
                1
            } else {
                3
            }
        }
        0..=31 => {
            if x == 30 || y == -19 {
                0
            } else {
                2
            }
        }
        32..=47 if height < 23 => match (x + y / 8).rem_euclid(5) {
            0 => 3,
            1 if height <= 17 => 0,
            2..=3 if y < 8 => 1,
            _ => 2,
        },
        49..=56 if height < 27 => match x {
            49 | 56 => 3,
            51 | 52 if y < 12 => 0,
            _ if y < 16 => 1,
            _ => 2,
        },
        57.. if height <= 9 => match y {
            -8..=-6 => 0,
            -5..=-2 => 1,
            _ => 2,
        },
        _ if height == 26 => 1,
        _ => 3,
    }
}

fn terminals() -> Block {
    let mut b = Block::solid(7, 3);
    for x in [0, 16] {
        b.fill(x + 5, 1, 6, 26, 2);
        b.fill(x + 6, 2, 2, 24, 1);
        for y in [6, 11, 16, 21] {
            b.fill(x + 2, y, 12, 3, 2);
            b.fill(x + 2, y, 12, 1, 1);
            b.fill(x + 4, y, 4, 2, 0);
        }
        b.fill(x + 3, 26, 10, 3, 1);
    }
    b.ink[12..].fill(1);
    b.fill(0, 29, 32, 2, 2);
    b
}

fn bolt() -> Block {
    let mut b = Block::solid(7, 3);
    for y in [4, 25] {
        b.fill(0, y, 32, 4, 2);
        b.fill(0, y + 1, 32, 1, 1);
    }
    for (i, y) in [
        16, 14, 12, 15, 20, 17, 14, 10, 15, 19, 18, 14, 12, 15, 17, 16,
    ]
    .into_iter()
    .enumerate()
    {
        b.fill(i * 2, y - 3, 2, 7, 2);
        b.fill(i * 2, y - 2, 2, 5, 1);
        b.fill(i * 2, y - 1, 2, 3, 0);
    }
    b
}

fn windings(foot: bool) -> Block {
    let mut b = Block::solid(if foot { 1 } else { 6 }, 3);
    for x in [0, 8, 16, 24] {
        b.fill(x, 6, 7, 20, 2);
        b.fill(x + 1, 6, 4, 15, 1);
        b.fill(x + 1, 10, 4, 4, 0);
        b.fill(x + 1, 23, 3, 1, 1);
    }
    if foot {
        b.fill(0, 0, 32, 7, 2);
        b.fill(0, 3, 32, 1, 0);
        b.fill(0, 19, 32, 13, 3);
        b.fill(0, 20, 32, 4, 2);
        b.fill(0, 21, 32, 1, 1);
    }
    b
}

fn penstock() -> Block {
    let mut b = Block::solid(4, 3);
    b.fill(3, 0, 26, 32, 2);
    b.fill(7, 0, 9, 32, 1);
    b.fill(9, 0, 3, 32, 0);
    b.ink[4..8].fill(1);
    b.rim(0, 8, 32, 8, 2);
    for x in [3, 9, 21, 27] {
        b.fill(x, 11, 2, 2, 0);
    }
    b
}
