//! Duluth west fixed industrial berth, separate from the three floating
//! pontoons. Exact raw mixed WATER/FLOOR blocks from the fresh base624 pack.
pub const MAP: &str = "MnDuluth";
pub const BANK: &str = "mn_duluth_expanded";
pub fn recipe(b: u16) -> Option<([u8; 16], u16)> {
    Some(match b {
        0x97 => (
            [
                6, 6, 20, 20, 6, 6, 20, 20, 196, 196, 196, 196, 192, 193, 194, 195,
            ],
            0xff00,
        ),
        0x98 => (
            [
                20, 20, 20, 20, 20, 20, 20, 20, 196, 196, 196, 196, 192, 193, 194, 195,
            ],
            0xff00,
        ),
        0x99 => (
            [
                20, 20, 20, 20, 20, 20, 20, 20, 196, 196, 20, 20, 192, 193, 20, 20,
            ],
            0x3300,
        ),
        0x9a => (
            [
                206, 207, 206, 207, 192, 193, 194, 195, 206, 207, 206, 207, 192, 193, 194, 195,
            ],
            0xffff,
        ),
        0x95 => (
            [
                206, 207, 20, 20, 192, 193, 20, 20, 206, 207, 20, 20, 192, 193, 20, 20,
            ],
            0x3333,
        ),
        0x9b => (
            [
                206, 207, 206, 207, 198, 198, 198, 198, 6, 6, 20, 20, 6, 6, 20, 20,
            ],
            0x00ff,
        ),
        0x9c => (
            [
                206, 207, 206, 207, 198, 198, 198, 198, 20, 20, 20, 20, 20, 20, 20, 20,
            ],
            0x00ff,
        ),
        0x96 => (
            [
                206, 207, 20, 20, 198, 198, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
            ],
            0x0033,
        ),
        _ => return None,
    })
}
pub fn site(map: &str, bank: &str, x: i32, y: i32, b: u16, g: u16) -> Option<u8> {
    if map != MAP || bank != BANK {
        return None;
    }
    let (bx, by) = (x.div_euclid(4), y.div_euclid(4));
    let expect = match (bx, by) {
        (13, 36) => 0x97,
        (14..=17, 36) => 0x98,
        (18, 36) => 0x99,
        (13..=17, 37) => 0x9a,
        (18, 37) => 0x95,
        (13, 38) => 0x9b,
        (14..=17, 38) => 0x9c,
        (18, 38) => 0x96,
        _ => return None,
    };
    if b != expect {
        return None;
    }
    let (a, mask) = recipe(b)?;
    let i = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
    if mask & (1 << i) == 0 || g != u16::from(a[i]) {
        return None;
    }
    Some(
        (if x == 73 { 2 } else { 0 })
            | (if y == 146 && x >= 54 { 4 } else { 0 })
            | (if y == 153 && x >= 54 { 8 } else { 0 }),
    )
}
pub fn palette(snow: bool) -> [[u8; 3]; 4] {
    if snow {
        [
            [237, 247, 249],
            [205, 218, 221],
            [155, 155, 148],
            [78, 91, 99],
        ]
    } else {
        [[226, 174, 94], [190, 137, 71], [150, 101, 55], [80, 59, 44]]
    }
}
/// Cross-boundary vertical oak slab grain, butt joins, and inset rivet marks.
pub fn ink(x: i32, y: i32) -> u8 {
    let u = x.rem_euclid(8);
    let course = x.div_euclid(8);
    let v = (y + course.rem_euclid(2) * 8).rem_euclid(32);
    if u == 0 || v == 0 {
        3
    } else if u == 1 || v == 1 {
        0
    } else if u == 3 && matches!(v, 3 | 28) {
        3
    } else if (x + y * 13).rem_euclid(19) == 0 {
        2
    } else {
        1
    }
}
/// Narrow worn middle, frosted outer decks. Keep all native dark seams and
/// original bolt outlines, never reveal the stock orange checker.
pub fn snow_ink(old: u8, x: i32, y: i32) -> u8 {
    if old == 3 {
        return 3;
    }
    let h = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b);
    if (149 * 8 + 4..151 * 8 - 4).contains(&y) && h % 7 < 4 {
        old.min(2)
    } else if h % 11 < 9 {
        0
    } else {
        1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_176_and_no_other_piers() {
        let mut n = 0;
        let mut edge = 0;
        for y in 144..156 {
            for x in 52..76 {
                let b = match (x / 4, y / 4) {
                    (13, 36) => 0x97,
                    (14..=17, 36) => 0x98,
                    (18, 36) => 0x99,
                    (13..=17, 37) => 0x9a,
                    (18, 37) => 0x95,
                    (13, 38) => 0x9b,
                    (14..=17, 38) => 0x9c,
                    (18, 38) => 0x96,
                    _ => continue,
                };
                let (a, _) = recipe(b).unwrap();
                let g = a[(y % 4 * 4 + x % 4) as usize];
                if let Some(e) = site(MAP, BANK, x, y, b, g.into()) {
                    n += 1;
                    edge += e.count_ones();
                    assert!((52..=73).contains(&x) && (146..=153).contains(&y));
                }
            }
        }
        assert_eq!(n, 176);
        assert_eq!(edge, 48);
        assert!(site(MAP, BANK, 106, 146, 0x9d, 0xc4).is_none());
        assert!(site(MAP, BANK, 54, 144, 0x97, 0x14).is_none());
        assert_eq!(snow_ink(3, 430, 1190), 3);
    }
}
