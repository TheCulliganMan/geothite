//! Grand Rapids' actual built waterfront. The private dock blocks contain
//! WATER on their other halves: these rules never claim those glyphs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deck {
    Cedar,
    Granite,
}
pub const MAP: &str = "MnGrandRapids";
pub const BANK: &str = "mn_winter_grand_rapids";
pub fn recipe(b: u16) -> Option<([u8; 16], u16)> {
    Some(match b {
        0x06 => (
            [
                254, 253, 254, 253, 252, 251, 252, 251, 254, 253, 254, 253, 252, 251, 252, 251,
            ],
            0xffff,
        ),
        0x80 => (
            [
                20, 20, 129, 129, 20, 20, 129, 129, 20, 20, 129, 129, 20, 20, 129, 129,
            ],
            0xcccc,
        ),
        0x81 => (
            [
                129, 129, 20, 20, 129, 129, 20, 20, 129, 129, 20, 20, 129, 129, 20, 20,
            ],
            0x3333,
        ),
        0x82 => (
            [
                129, 129, 129, 129, 129, 129, 129, 129, 20, 20, 20, 20, 20, 20, 20, 20,
            ],
            0x00ff,
        ),
        _ => return None,
    })
}
pub fn site(map: &str, bank: &str, x: i32, y: i32, b: u16, g: u16) -> Option<Deck> {
    if map != MAP || bank != BANK {
        return None;
    }
    let bx = x.div_euclid(4);
    let by = y.div_euclid(4);
    let i = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
    let (expected, mask) = recipe(b)?;
    if mask & (1 << i) == 0 || g != u16::from(expected[i]) {
        return None;
    }
    match (bx, by, b) {
        (10..=11 | 14..=19, 17, 0x06) => Some(Deck::Cedar),
        (12, 17..=18, 0x80) | (13, 17..=18, 0x81) | (12..=13, 19, 0x82) => Some(Deck::Granite),
        _ => None,
    }
}
pub fn palette(deck: Deck, snow: bool) -> [[u8; 3]; 4] {
    match (deck, snow) {
        (Deck::Cedar, false) => [[183, 129, 77], [152, 103, 63], [116, 78, 52], [69, 52, 43]],
        (Deck::Granite, false) => [
            [173, 177, 174],
            [145, 153, 152],
            [112, 124, 128],
            [70, 85, 95],
        ],
        (Deck::Cedar, true) => [
            [226, 238, 240],
            [192, 202, 202],
            [151, 143, 131],
            [94, 93, 93],
        ],
        (Deck::Granite, true) => [
            [231, 241, 244],
            [205, 219, 225],
            [156, 174, 184],
            [104, 126, 143],
        ],
    }
}
pub fn ink(deck: Deck, x: i32, y: i32) -> u8 {
    match deck {
        Deck::Cedar => {
            let p = y.rem_euclid(5);
            let joint = (x + y.div_euclid(5) * 17).rem_euclid(43);
            if p == 0 || joint == 0 {
                3
            } else if p == 1 {
                2
            } else if (x + y * 13).rem_euclid(29) == 0 {
                1
            } else {
                0
            }
        }
        Deck::Granite => {
            let row = y.div_euclid(12);
            let p = y.rem_euclid(12);
            let joint = (x + row * 9).rem_euclid(19);
            if p == 0 || joint == 0 {
                3
            } else if p == 1 || joint == 1 {
                2
            } else if (x * 13 + y * 19).rem_euclid(23) == 0 {
                1
            } else {
                0
            }
        }
    }
}
/// True walkable footprint, useful to model fascia only on the water-facing
/// edge. North end of the pier meets the original plaza.
pub fn granite(x: i32, y: i32) -> bool {
    ((50..=53).contains(&x) && (68..=75).contains(&y))
        || ((48..=55).contains(&x) && (76..=77).contains(&y))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_total_and_water_guard() {
        let mut timber = 0;
        let mut granite_count = 0;
        for y in 68..80 {
            for x in 40..80 {
                let b = match (x / 4, y / 4) {
                    (10..=11 | 14..=19, 17) => 6,
                    (12, 17..=18) => 0x80,
                    (13, 17..=18) => 0x81,
                    (12..=13, 19) => 0x82,
                    _ => continue,
                };
                let i = (y % 4 * 4 + x % 4) as usize;
                let a = recipe(b).unwrap().0;
                match site(MAP, BANK, x, y, b, a[i] as u16) {
                    Some(Deck::Cedar) => timber += 1,
                    Some(Deck::Granite) => {
                        granite_count += 1;
                        assert!(granite(x, y));
                    }
                    None => assert_eq!(a[i], 20),
                }
            }
        }
        assert_eq!((timber, granite_count), (128, 48));
        assert!(site(MAP, BANK, 48, 68, 0x80, 20).is_none());
        assert!(site(MAP, BANK, 40, 64, 6, 254).is_none());
    }
}
