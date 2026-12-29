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
