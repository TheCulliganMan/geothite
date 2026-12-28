//! Native Winona limestone paths and their ochre edge courses. The exact
//! installed floor-phase recipes exclude every sign, emblem, roof and bank.
pub const BANK: &str = "johto_glacier_rail";
pub fn site(map: &str, bank: &str, x: i32, y: i32, b: u16, c: usize, r: usize, g: u16) -> bool {
    if map != "MnWinona"
        || bank != BANK
        || c >= 4
        || r >= 4
        || x.rem_euclid(4) as usize != c
        || y.rem_euclid(4) as usize != r
    {
        return false;
    }
    let block = match (x.div_euclid(4), y.div_euclid(4)) {
        (5 | 6, 3) | (9, 4) => 0xa7,
        (3, 4) | (9, 10) => 0xaa,
        (4..=6, 4) | (8, 10) => 0xab,
        (7, 4) => 0xac,
        (7, 5..=7) => 0xb1,
        (7, 8) => 0xc0,
        (2, 9) => 0xc2,
        (3..=6, 9) => 0xc3,
        (7, 9) => 0xc4,
        (7, 10) => 0xc6,
        _ => return false,
    };
    let recipe = match block {
        0xa7 => [
            124, 124, 124, 124, 124, 124, 124, 124, 124, 124, 124, 124, 87, 87, 87, 87,
        ],
        0xaa => [
            124, 124, 124, 124, 124, 124, 124, 124, 124, 124, 124, 124, 90, 90, 90, 90,
        ],
        0xab => [
            125, 125, 125, 125, 124, 124, 124, 124, 124, 124, 124, 124, 90, 90, 90, 90,
        ],
        0xac => [
            125, 125, 125, 125, 124, 124, 124, 89, 124, 124, 124, 124, 90, 124, 124, 89,
        ],
        0xb1 => [
            88, 124, 124, 89, 88, 124, 124, 89, 88, 124, 124, 89, 88, 124, 124, 89,
        ],
        0xc0 => [
            78, 79, 124, 89, 94, 95, 124, 89, 88, 124, 124, 89, 88, 124, 124, 89,
        ],
        0xc2 => [
            87, 87, 87, 87, 124, 41, 40, 124, 124, 39, 38, 124, 86, 86, 86, 86,
        ],
        0xc3 => [
            87, 87, 87, 87, 124, 124, 124, 124, 124, 124, 124, 124, 86, 86, 86, 86,
        ],
        0xc4 => [
            87, 124, 124, 89, 124, 124, 124, 89, 124, 124, 124, 124, 86, 124, 124, 89,
        ],
        0xc6 => [
            88, 124, 124, 124, 88, 124, 124, 124, 88, 124, 124, 124, 88, 90, 90, 90,
        ],
        _ => unreachable!(),
    };
    b == block && matches!(g, 86..=90 | 124 | 125) && g == recipe[r * 4 + c]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_plaza_phase_only() {
        let mut hits = 0;
        for y in 0..56 {
            for x in 0..64 {
                for b in [0xa7, 0xaa, 0xab, 0xac, 0xb1, 0xc0, 0xc2, 0xc3, 0xc4, 0xc6] {
                    for g in [86, 87, 88, 89, 90, 124, 125] {
                        if site(
                            "MnWinona",
                            BANK,
                            x,
                            y,
                            b,
                            (x % 4) as usize,
                            (y % 4) as usize,
                            g,
                        ) {
                            hits += 1;
                            assert!(!site(
                                "MnWinona",
                                "johto",
                                x,
                                y,
                                b,
                                (x % 4) as usize,
                                (y % 4) as usize,
                                g
                            ));
                        }
                    }
                }
            }
        }
        assert_eq!(hits, 328);
        assert!(!site("MnWinona", BANK, 9, 37, 0xc2, 1, 1, 41));
    }
}
