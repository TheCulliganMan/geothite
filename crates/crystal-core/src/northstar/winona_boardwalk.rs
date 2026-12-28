//! Exact ten dry native timber-wharf blocks used by the Winona LCD
//! Boardwalk painter. The Mississippi and mixed stone bank are not decking.
pub const BANK: &str = "johto_glacier_rail";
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
    if map != "MnWinona"
        || bank != BANK
        || col >= 4
        || row >= 4
        || x.rem_euclid(4) as usize != col
        || y.rem_euclid(4) as usize != row
    {
        return false;
    }
    let b = match (x.div_euclid(4), y.div_euclid(4)) {
        (11, 4..=6 | 9) => 0xad,
        (11, 7..=8 | 10) | (10, 10) => 0xbc,
        (12, 7..=8) => 0xbd,
        _ => return false,
    };
    let recipe = match b {
        0xad => [
            85, 84, 84, 83, 85, 84, 84, 83, 85, 84, 84, 83, 85, 84, 84, 83,
        ],
        0xbc => [84; 16],
        0xbd => [
            84, 84, 84, 82, 84, 84, 84, 81, 84, 84, 84, 81, 84, 84, 84, 82,
        ],
        _ => unreachable!(),
    };
    block == b && glyph == recipe[row * 4 + col]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_installed_wharf_is_160_floor_phases() {
        let mut hits = 0;
        for y in 0..56 {
            for x in 0..64 {
                for b in [0xad, 0xbc, 0xbd] {
                    for g in 81..=85 {
                        let c = (x % 4) as usize;
                        let r = (y % 4) as usize;
                        if site("MnWinona", BANK, x, y, b, c, r, g) {
                            hits += 1;
                            assert!(!site("MnWinona", BANK, x, y, b, (c + 1) % 4, r, g));
                            assert!(!site("MnWinona", "johto", x, y, b, c, r, g));
                            assert!(!site("MnRochester", BANK, x, y, b, c, r, g));
                        }
                    }
                }
            }
        }
        assert_eq!(hits, 160);
        assert!(!site("MnWinona", BANK, 52, 28, 0x0a, 0, 0, 43));
        assert!(!site("MnWinona", BANK, 48, 16, 0x84, 0, 0, 5));
    }
}
