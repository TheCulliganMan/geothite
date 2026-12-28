//! Exact Winona source-authentication shared by the classic-to-voxel bridge
//! and whole-lot model admission. These are the three runtime-inserted houses
//! and the original Mart. Donor aliases are valid elsewhere, never inside
//! these authored parcels: the generic Johto doorway loses the local façade.
pub const BANK: &str = "johto_glacier_rail";
pub const HOUSE_ORIGINS: [[i32; 2]; 3] = [[36, 20], [12, 24], [40, 8]];
pub const MART_ORIGIN: [i32; 2] = [12, 40];
const HOUSE_DOOR: [u16; 16] = [26, 7, 7, 7, 26, 7, 7, 7, 26, 7, 55, 56, 1, 2, 57, 58];
const MART: [[u16; 16]; 4] = [
    [
        32, 33, 33, 33, 33, 33, 33, 33, 33, 33, 105, 106, 33, 33, 107, 108,
    ],
    [
        33, 33, 33, 109, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33,
    ],
    [
        48, 48, 48, 48, 53, 53, 53, 53, 91, 91, 101, 102, 96, 96, 103, 104,
    ],
    [48, 48, 48, 48, 53, 53, 53, 53, 24, 25, 7, 28, 23, 23, 2, 22],
];
pub fn house(x: usize, y: usize) -> Option<(u16, u16)> {
    if x >= 8 || y >= 8 {
        return None;
    }
    let b = [[8, 9], [0x1a, 0x11]][y / 4][x / 4];
    Some((
        b,
        if b == 0x1a {
            HOUSE_DOOR[y % 4 * 4 + x % 4]
        } else {
            0
        },
    ))
}
pub fn mart(x: usize, y: usize) -> Option<(u16, u16)> {
    if x >= 8 || y >= 8 {
        return None;
    }
    let i = y / 4 * 2 + x / 4;
    Some((
        [[0xa0, 0x98], [0xa1, 0xa2]][y / 4][x / 4],
        MART[i][y % 4 * 4 + x % 4],
    ))
}
/// Actual SugarLoaf right rock column, beside four untouched native conifer
/// blocks. Final $89 would otherwise project to the generic Johto lawn.
pub const SUGARLOAF_ORIGIN: [i32; 2] = [4, 20];
const BLUFF: [[u16; 16]; 4] = [
    [
        191, 190, 189, 188, 187, 186, 185, 184, 183, 182, 180, 179, 178, 176, 175, 174,
    ],
    [
        173, 172, 171, 170, 169, 168, 167, 166, 183, 182, 180, 179, 178, 176, 175, 174,
    ],
    [
        173, 172, 171, 170, 169, 168, 167, 166, 165, 164, 163, 162, 161, 160, 156, 155,
    ],
    [
        214, 213, 206, 205, 212, 211, 204, 203, 210, 209, 202, 201, 208, 207, 127, 126,
    ],
];
pub fn sugarloaf(x: usize, y: usize) -> Option<(u16, u16)> {
    if x >= 4 || y >= 16 {
        return None;
    }
    Some(([0xa4, 0xb5, 0xb8, 0x89][y / 4], BLUFF[y / 4][y % 4 * 4 + x]))
}
pub fn sugarloaf_capture(
    map: &str,
    bank: &str,
    x: i32,
    y: i32,
    block: u16,
    column: usize,
    row: usize,
    glyph: u16,
) -> bool {
    if map != "MnWinona" || bank != BANK || column >= 4 || row >= 4 {
        return false;
    }
    let (dx, dy) = (x - SUGARLOAF_ORIGIN[0], y - SUGARLOAF_ORIGIN[1]);
    (0..4).contains(&dx)
        && (0..16).contains(&dy)
        && dx as usize == column
        && dy as usize % 4 == row
        && sugarloaf(dx as usize, dy as usize) == Some((block, glyph))
}
#[cfg(test)]
#[test]
fn sugarloaf_only_64_rock_phases_keep_their_native_identity() {
    for y in 0..16 {
        for x in 0..4 {
            let (b, g) = sugarloaf(x, y).unwrap();
            assert!(sugarloaf_capture(
                "MnWinona",
                BANK,
                4 + x as i32,
                20 + y as i32,
                b,
                x,
                y % 4,
                g
            ));
            assert!(!sugarloaf_capture(
                "MnWinona",
                BANK,
                x as i32,
                20 + y as i32,
                b,
                x,
                y % 4,
                g
            ));
            assert!(!sugarloaf_capture(
                "MnWinona",
                BANK,
                4 + x as i32,
                20 + y as i32,
                b,
                x,
                y % 4,
                g ^ 1
            ));
        }
    }
}
/// Preserve native source identity only after exact bank, map, absolute
/// coordinate, whole-recipe phase and indexed glyph preimage are verified.
pub fn capture(
    map: &str,
    bank: &str,
    x: i32,
    y: i32,
    block: u16,
    column: usize,
    row: usize,
    glyph: u16,
) -> bool {
    if map != "MnWinona" || bank != BANK || column >= 4 || row >= 4 {
        return false;
    }
    let matches = |o: [i32; 2], f: fn(usize, usize) -> Option<(u16, u16)>| {
        let (a, b) = (x - o[0], y - o[1]);
        (0..8).contains(&a)
            && (0..8).contains(&b)
            && a as usize % 4 == column
            && b as usize % 4 == row
            && f(a as usize, b as usize) == Some((block, glyph))
    };
    HOUSE_ORIGINS.iter().any(|&o| matches(o, house)) || matches(MART_ORIGIN, mart)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_256_exact_phase_preimages_and_nearby_aliases() {
        let mut n = 0;
        for (o, f) in HOUSE_ORIGINS
            .into_iter()
            .map(|o| (o, house as fn(usize, usize) -> Option<(u16, u16)>))
            .chain([(MART_ORIGIN, mart as fn(usize, usize) -> Option<(u16, u16)>)])
        {
            for y in 0..8 {
                for x in 0..8 {
                    let (b, g) = f(x, y).unwrap();
                    assert!(capture(
                        "MnWinona",
                        BANK,
                        o[0] + x as i32,
                        o[1] + y as i32,
                        b,
                        x % 4,
                        y % 4,
                        g
                    ));
                    assert!(!capture(
                        "MnWinona",
                        BANK,
                        o[0] + x as i32,
                        o[1] + y as i32,
                        b,
                        x % 4,
                        y % 4,
                        g ^ 1
                    ));
                    assert!(!capture(
                        "MnRochester",
                        BANK,
                        o[0] + x as i32,
                        o[1] + y as i32,
                        b,
                        x % 4,
                        y % 4,
                        g
                    ));
                    assert!(!capture(
                        "MnWinona",
                        "johto",
                        o[0] + x as i32,
                        o[1] + y as i32,
                        b,
                        x % 4,
                        y % 4,
                        g
                    ));
                    n += 1;
                }
            }
        }
        assert_eq!(n, 256);
        assert!(!capture("MnWinona", BANK, 0, 0, 0x1a, 0, 0, 26));
    }
}
