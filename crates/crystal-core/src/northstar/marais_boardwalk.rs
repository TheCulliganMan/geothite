//! Full authentic Grand Marais private mixed FLOOR plots: only their original
//! horizontally grained cedar walking glyphs. No sand, grass or water changes.
pub const BANK: &str = "mn_marais_shore";
pub fn site(
    map: &str,
    bank: &str,
    x: i32,
    y: i32,
    block: u16,
    col: usize,
    row: usize,
    glyph: u16,
) -> bool {
    if map != "MnGrandMarais"
        || bank != BANK
        || glyph != 67
        || col >= 4
        || row >= 4
        || x.rem_euclid(4) as usize != col
        || y.rem_euclid(4) as usize != row
    {
        return false;
    }
    match (x.div_euclid(4), y.div_euclid(4)) {
        (13, 10..=12) => block == 0xad && col < 2,
        (12, 12) => block == 0xb3 && col >= 2,
        (12, 13) => block == 0xb7 && col >= 2,
        (13, 13..=14) => block == 0xb8 && col < 2,
        _ => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_56_floor_glyphs_and_no_neighbouring_land_or_pier() {
        let mut count = 0;
        for y in 0..76 {
            for x in 0..80 {
                for b in [0xad, 0xb3, 0xb7, 0xb8] {
                    let (c, r) = ((x % 4) as usize, (y % 4) as usize);
                    if site("MnGrandMarais", BANK, x, y, b, c, r, 67) {
                        count += 1;
                        assert!(!site("MnGrandMarais", BANK, x, y, b, c, r, 6));
                        assert!(!site("MnGrandMarais", BANK, x, y, b, (c + 2) % 4, r, 67));
                        assert!(!site("MnGrandMarais", "johto", x, y, b, c, r, 67));
                        assert!(!site("MnWinona", BANK, x, y, b, c, r, 67));
                    }
                }
            }
        }
        assert_eq!(count, 56);
        assert!(!site("MnGrandMarais", BANK, 50, 56, 0xba, 2, 0, 67));
        assert!(!site("MnGrandMarais", BANK, 54, 40, 0xad, 2, 0, 67));
    }
}

// Original all-FLOOR sandy beach recipes including the one mixed wharf
// margin. Only the sand and original pebble glyphs are admitted here.
pub fn cobble(
    map: &str,
    bank: &str,
    x: i32,
    y: i32,
    block: u16,
    col: usize,
    row: usize,
    glyph: u16,
) -> bool {
    if map != "MnGrandMarais"
        || bank != BANK
        || col >= 4
        || row >= 4
        || x.rem_euclid(4) as usize != col
        || y.rem_euclid(4) as usize != row
    {
        return false;
    }
    let b = match (x.div_euclid(4), y.div_euclid(4)) {
        (7, 6) | (9, 7) | (3, 10) | (9, 12) | (13, 15) => 0x8a,
        (10, 6) | (14, 15) => 0x8c,
        (10, 7) | (10, 12) | (11, 13) | (16, 15) => 0x8b,
        (15, 15) => 0x8d,
        (12, 12) if col < 2 => 0xb3,
        // The same pale sand continues down the mixed boardwalk edge.
        // These exact 32 native FLOOR phases contain no pebbles, paving
        // joints, timber or vegetation. Do not leave a false concrete rim.
        (12, 13) if col < 2 => 0xb7,
        (13, 10..=12) if col >= 2 => 0xad,
        _ => return false,
    };
    if b != block {
        return false;
    }
    let art = match b {
        0x8a => [6, 6, 6, 6, 6, 6, 6, 6, 216, 217, 6, 6, 219, 6, 6, 6],
        0x8b => [6, 6, 219, 6, 6, 6, 218, 6, 6, 6, 6, 6, 6, 6, 6, 6],
        0x8c => [6, 6, 6, 6, 6, 6, 6, 6, 6, 219, 6, 6, 6, 6, 216, 217],
        0x8d => [6, 6, 6, 6, 6, 6, 6, 218, 6, 6, 6, 6, 219, 6, 6, 6],
        0xb3 => [6, 6, 67, 67, 6, 6, 67, 67, 6, 219, 67, 67, 6, 6, 67, 67],
        0xb7 => [6, 6, 67, 67, 6, 6, 67, 67, 6, 6, 67, 67, 6, 6, 67, 67],
        0xad => [67, 67, 6, 6, 67, 67, 6, 6, 67, 67, 6, 6, 67, 67, 6, 6],
        _ => return false,
    };
    art[row * 4 + col] == glyph
}

#[cfg(test)]
#[test]
fn exact_sand_cobble_and_harbor_timber_are_disjoint() {
    let mut sand = 0;
    let mut stones = 0;
    for y in 0..76 {
        for x in 0..80 {
            for b in [0x8a, 0x8b, 0x8c, 0x8d, 0xb3, 0xb7, 0xad] {
                for glyph in [6, 67, 216, 217, 218, 219] {
                    let (c, r) = ((x % 4) as usize, (y % 4) as usize);
                    if cobble("MnGrandMarais", BANK, x, y, b, c, r, glyph) {
                        sand += 1;
                        stones += usize::from(glyph != 6);
                        assert!(!site("MnGrandMarais", BANK, x, y, b, c, r, glyph));
                        assert!(!cobble("MnGrandMarais", "johto", x, y, b, c, r, glyph));
                        assert!(!cobble("MnDuluth", BANK, x, y, b, c, r, glyph));
                        assert!(!cobble(
                            "MnGrandMarais",
                            BANK,
                            x,
                            y,
                            b,
                            (c + 1) % 4,
                            r,
                            glyph
                        ));
                    }
                }
            }
        }
    }
    assert_eq!((sand, stones), (232, 32));
}
