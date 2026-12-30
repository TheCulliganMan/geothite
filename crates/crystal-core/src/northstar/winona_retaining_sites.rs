//! The western Winona terraces and the narrow shelf beside the canal.
pub const BANK: &str = "johto_glacier_rail";
pub const PLOTS: [([i32; 2], usize); 2] = [([4, 40], 4), ([8, 44], 8)];
const A4: [u16; 16] = [
    191, 190, 189, 188, 187, 186, 185, 184, 183, 182, 180, 179, 178, 176, 175, 174,
];
const B8: [u16; 16] = [
    173, 172, 171, 170, 169, 168, 167, 166, 165, 164, 163, 162, 161, 160, 156, 155,
];
pub fn source(x: i32, y: i32) -> Option<(u16, u16)> {
    let (b, g) = match (x.div_euclid(4), y.div_euclid(4)) {
        (1, 10) | (2, 11) => (0xa4, &A4),
        (2, 12) => (0xb8, &B8),
        _ => return None,
    };
    Some((b, g[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize]))
}
pub fn capture(map: &str, bank: &str, x: i32, y: i32, b: u16, c: usize, r: usize, g: u16) -> bool {
    map == "MnWinona"
        && bank == BANK
        && c == x.rem_euclid(4) as usize
        && r == y.rem_euclid(4) as usize
        && source(x, y) == Some((b, g))
}

/// The two blocks at the canal bend share a stand of trees with a narrow
/// stone shelf. The towpath below them is all FLOOR, including its rim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanalEdge {
    Tree,
    Stone,
}

/// Recognizes the two halves of the original all-WALL canal bend.
/// Coordinates and drawing phases are in eight-pixel source cells.
pub fn canal_edge(
    map: &str,
    bank: &str,
    [x, y]: [i32; 2],
    block: u16,
    [column, row]: [usize; 2],
    glyph: u16,
) -> Option<CanalEdge> {
    if map != "MnWinona"
        || bank != BANK
        || !(48..52).contains(&x)
        || !matches!((y, block), (8..=11, 0x82) | (12..=15, 0x83))
        || column != x.rem_euclid(4) as usize
        || row != y.rem_euclid(4) as usize
    {
        return None;
    }
    let expected = match column {
        0 | 1 => [0x1e, 0x2e, 0x2e, 0x3e][row] + column as u16,
        2 => [0xc4, 0xc5, 0xc5, 0xc6][row],
        _ if y == 8 => 0x5c,
        _ => 0xc7,
    };
    (glyph == expected).then_some(if column < 2 { CanalEdge::Tree } else { CanalEdge::Stone })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exactly_three_complete_terrace_blocks_excluding_bluff_and_canal() {
        let mut n = 0;
        for y in 0..56 {
            for x in 0..64 {
                if let Some((b, g)) = source(x, y) {
                    n += 1;
                    let (c, r) = ((x % 4) as usize, (y % 4) as usize);
                    assert!(capture("MnWinona", BANK, x, y, b, c, r, g));
                    assert!(!capture("MnWinona", BANK, x, y, b, c, r, g ^ 1));
                    assert!(!capture("MnRochester", BANK, x, y, b, c, r, g));
                }
            }
        }
        assert_eq!(n, 48);
        assert!(source(4, 20).is_none());
        assert!(source(52, 24).is_none());
        assert!(source(4, 44).is_none());
    }
}
