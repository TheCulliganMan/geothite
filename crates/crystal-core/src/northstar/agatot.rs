//! Lake Superior agate beds shared by field interactions and scenery.

/// Inspectable banded stones in local walking squares (map, column, row).
/// Keep their order fixed so each encounter retains its event identity.
pub const STONES: &[(&str, u16, u16)] = &[
    ("MnR11C00R00", 48, 30),
    ("MnR11C00R01", 53, 15),
    ("MnR11C00R03", 53, 10),
];

/// True on a small stone the player can examine from an adjacent square.
pub fn stone(map: &str, x: i32, y: i32) -> bool {
    STONES.iter().any(|&(name, col, row)| {
        name == map && x == i32::from(col) && y == i32::from(row)
    })
}

/// The Silver Bay strand in local walking squares, including the sign.
/// Both renderers follow the two arms around the grass and mushroom patch.
pub fn black_sand(x: i32, y: i32) -> bool {
    matches!((x, y),
        (48..=49, 12..=13)
        | (46..=53, 14..=15)
        | (46..=57, 16..=17)
        | (46..=51 | 56..=61, 18..=19)
        | (56..=63, 20..=21)
        | (54..=59, 22..=23)
        | (54..=55, 24..=25)
    )
}

/// Small ordinary agates. The larger, inspectable stones have their own
/// sites above. Each entry is one pocket of pebbles on the dry shore.
pub fn shingle(map: &str) -> &'static [(i32, i32)] {
    match map {
        "MnR11C00R00" => &[
            (62, 13), (45, 15), (44, 20), (49, 31), (48, 34), (49, 36),
            (43, 39), (40, 40), (43, 43),
        ],
        "MnR11C00R01" => &[
            (49, 5), (51, 7), (50, 10),
            (49, 13), (46, 15), (48, 14), (50, 14), (51, 15), (52, 14),
            (47, 17), (49, 18), (51, 18), (53, 17), (54, 16), (56, 16),
            (57, 17), (56, 19), (58, 18), (60, 18), (61, 19), (63, 20),
            (62, 21), (60, 21), (57, 21), (55, 22), (59, 22), (58, 23),
            (56, 23), (54, 24), (55, 25),
            (40, 28), (43, 33), (42, 35), (55, 43), (54, 46),
        ],
        "MnR11C00R02" => &[
            (45, 1), (55, 1), (54, 4), (55, 7), (54, 9), (51, 9),
            (47, 8), (42, 10), (40, 15), (49, 18), (45, 25), (57, 38), (59, 39),
        ],
        "MnR11C00R03" => &[
            (51, 4), (50, 7), (51, 9), (52, 11), (46, 16), (41, 18),
            (43, 21), (55, 24), (53, 41), (46, 43), (49, 45),
        ],
        _ => &[],
    }
}

/// Body and band colors for common Lake Superior stones in both views.
/// The palette belongs to the shoreline. It never changes battle rarity.
pub const AGATE_INKS: [[u32; 2]; 16] = [
    [0xc75532, 0xffca8d], [0x9a4241, 0xf4c1a4], [0xaa6728, 0xffcf6b], [0x75627a, 0xe2c5bb],
    [0x447b84, 0xade0d2], [0xba6879, 0xffdbcc], [0x86402c, 0xe88a4e], [0x617699, 0xc6ddee],
    [0xcd822f, 0xffecab], [0x8b547d, 0xe5b8db], [0x5f795d, 0xcbd58f], [0x7c3841, 0xea8577],
    [0x969692, 0xf6ebd1], [0x6a4750, 0xc8a69b], [0xb77954, 0xf7d5b4], [0x835d9a, 0xdac9f9],
];

/// The three larger stones have identifiable bands even before they blink.
pub fn shell_inks(x: i32, y: i32) -> [u32; 2] {
    AGATE_INKS[match (x, y) {
        (48, 30) => 4,
        (53, 10) => 9,
        _ => 0,
    }]
}

/// Pixel offsets from the center of a walking square, size and color
/// variety. Irregular clusters follow the same distribution in both views.
pub fn pebbles(x: i32, y: i32) -> impl Iterator<Item = (i32, i32, i32, usize)> {
    let seed = (x * 307 + y * 881 + x * y * 139) as usize;
    let flip = if seed & 4 == 0 { 1 } else { -1 };
    let count = 1 + (seed / 7) % 3;
    [(flip * -3, (seed % 8) as i32 - 4, 5 + (seed / 3 % 3) as i32),
     (flip * 4, (seed / 37 % 6) as i32 - 5, 4),
     (flip * 3, 5, 3)]
        .into_iter()
        .take(count)
        .enumerate()
        .map(move |(i, (dx, dy, size))| (dx, dy, size, (seed / 11 + i * 5) % AGATE_INKS.len()))
}
