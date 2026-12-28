//! Exact exposed mineral shelf recipes; does not change movement or elevation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stone {
    Shield,
    Granite,
}
pub fn owner(map: &str, bank: &str) -> Option<Stone> {
    match (map, bank) {
        ("MnR13C00R00", "mn_outdoor_winter_stairs") | ("MnR13C00R01", "mn_winter_north_shore") => {
            Some(Stone::Shield)
        }
        ("MnStCloud", "mn_outdoor_modern_stairs_glacier_rail") => Some(Stone::Granite),
        _ => None,
    }
}
pub fn recipe(map: &str, bank: &str, b: u16) -> Option<([u8; 16], u16)> {
    owner(map, bank)?;
    Some(match (map, b) {
        ("MnR13C00R00", 0x68) => (
            [
                59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60,
            ],
            0xcccc,
        ),
        ("MnR13C00R00", 0x69) => (
            [
                60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61,
            ],
            0x3333,
        ),
        ("MnR13C00R00", 0x6c) => (
            [
                59, 59, 60, 60, 59, 59, 60, 60, 59, 75, 76, 76, 75, 76, 76, 76,
            ],
            0x00cc,
        ),
        ("MnR13C00R00", 0x6d) => (
            [
                60, 60, 61, 61, 60, 60, 61, 61, 76, 76, 77, 61, 76, 76, 76, 77,
            ],
            0x0033,
        ),
        ("MnR13C00R00", 0x6f) => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 60, 60, 61, 76,
            ],
            0x33ff,
        ),
        ("MnR13C00R00", 0x70) => (
            [
                44, 44, 44, 44, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
            ],
            0xff00,
        ),
        ("MnR13C00R00", 0x72) => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 76, 76, 76, 76, 76, 76,
            ],
            0x00ff,
        ),
        ("MnR13C00R00", 0xa1) => (
            [
                60, 104, 103, 104, 104, 104, 104, 104, 104, 102, 104, 104, 104, 104, 60, 104,
            ],
            0xffff,
        ),
        ("MnR13C00R00", 0xa3) => (
            [
                104, 104, 60, 104, 104, 103, 104, 104, 60, 104, 104, 102, 104, 104, 104, 60,
            ],
            0xffff,
        ),
        ("MnR13C00R00", 0xa4) => (
            [
                104, 60, 104, 104, 104, 104, 104, 102, 104, 104, 60, 104, 103, 104, 104, 104,
            ],
            0xffff,
        ),
        ("MnR13C00R01", 0x68) => (
            [
                59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60,
            ],
            0xcccc,
        ),
        ("MnR13C00R01", 0x69) => (
            [
                60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61,
            ],
            0x3333,
        ),
        ("MnR13C00R01", 0x6c) => (
            [
                59, 59, 60, 60, 59, 59, 60, 60, 59, 75, 76, 76, 75, 76, 76, 76,
            ],
            0x00cc,
        ),
        ("MnR13C00R01", 0x6d) => (
            [
                60, 60, 61, 61, 60, 60, 61, 61, 76, 76, 77, 61, 76, 76, 76, 77,
            ],
            0x0033,
        ),
        ("MnR13C00R01", 0x6f) => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 60, 60, 61, 76,
            ],
            0x33ff,
        ),
        ("MnR13C00R01", 0x70) => (
            [
                44, 44, 44, 44, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
            ],
            0xff00,
        ),
        ("MnR13C00R01", 0x72) => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 76, 76, 76, 76, 76, 76,
            ],
            0x00ff,
        ),
        ("MnR13C00R01", 0xab) => (
            [
                60, 96, 96, 96, 96, 96, 96, 96, 96, 96, 96, 96, 96, 96, 60, 96,
            ],
            0xffff,
        ),
        ("MnR13C00R01", 0xac) => (
            [
                96, 60, 96, 96, 96, 96, 96, 96, 96, 96, 60, 96, 96, 96, 96, 96,
            ],
            0xffff,
        ),
        ("MnR13C00R01", 0xad) => (
            [
                96, 96, 60, 96, 96, 96, 96, 96, 60, 96, 96, 96, 96, 96, 96, 60,
            ],
            0xffff,
        ),
        ("MnStCloud", 0x68) => (
            [
                59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60,
            ],
            0xcccc,
        ),
        ("MnStCloud", 0x69) => (
            [
                60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61,
            ],
            0x3333,
        ),
        ("MnStCloud", 0x6c) => (
            [
                59, 59, 60, 60, 59, 59, 60, 60, 59, 75, 76, 76, 75, 76, 76, 76,
            ],
            0x00cc,
        ),
        ("MnStCloud", 0x6d) => (
            [
                60, 60, 61, 61, 60, 60, 61, 61, 76, 76, 77, 61, 76, 76, 76, 77,
            ],
            0x0033,
        ),
        ("MnStCloud", 0x70) => (
            [
                44, 44, 44, 44, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
            ],
            0xff00,
        ),
        ("MnStCloud", 0x71) => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
            ],
            0xffff,
        ),
        ("MnStCloud", 0x72) => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 76, 76, 76, 76, 76, 76,
            ],
            0x00ff,
        ),
        ("MnStCloud", 0x83) => (
            [
                60, 60, 44, 44, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
            ],
            0xff33,
        ),
        _ => return None,
    })
}
pub fn cap(map: &str, bank: &str, b: u16, x: u8, y: u8, g: u16) -> bool {
    if x >= 4 || y >= 4 {
        return false;
    }
    let i = usize::from(y) * 4 + usize::from(x);
    recipe(map, bank, b).is_some_and(|(a, m)| m & (1 << i) != 0 && u16::from(a[i]) == g)
}
pub fn palette(stone: Stone, snow: bool) -> [[u8; 3]; 4] {
    match (stone, snow) {
        (Stone::Shield, false) => [
            [161, 154, 137],
            [139, 133, 119],
            [111, 109, 105],
            [84, 88, 91],
        ],
        (Stone::Granite, false) => [
            [187, 157, 147],
            [164, 133, 128],
            [129, 104, 105],
            [89, 80, 86],
        ],
        (Stone::Shield, true) => [
            [229, 237, 240],
            [201, 214, 220],
            [163, 179, 188],
            [113, 132, 144],
        ],
        (Stone::Granite, true) => [
            [232, 238, 240],
            [213, 221, 225],
            [167, 168, 173],
            [125, 122, 132],
        ],
    }
}
/// Continuous irregular foliation and glacial pluck seams, in chart pixels.
pub fn ink(stone: Stone, x: i32, y: i32, snow: bool) -> u8 {
    let shift = if stone == Stone::Shield { 0 } else { 17 };
    let bend = [0, 1, 3, 4, 3, 1, 0, -1][((x + shift).div_euclid(14)).rem_euclid(8) as usize];
    let band = (y + (x + shift).div_euclid(4) + bend).rem_euclid(31);
    let joint = (x - y.div_euclid(31) * 19 + shift).rem_euclid(61);
    let h = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b);
    if band == 0 && joint > 8 {
        if snow { 2 } else { 3 }
    } else if band < 4 && joint > 8 || joint == 0 && band < 15 {
        if snow { 1 } else { 2 }
    } else if h % 23 == 0 || band > 25 {
        1
    } else {
        0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_and_weather() {
        assert!(cap(
            "MnR13C00R00",
            "mn_outdoor_winter_stairs",
            0xa1,
            1,
            0,
            0x68
        ));
        assert!(!cap(
            "MnR13C00R00",
            "mn_outdoor_winter_stairs",
            0x68,
            0,
            0,
            0x3b
        ));
        assert!(!cap(
            "MnStCloud",
            "mn_outdoor_modern_stairs_glacier_rail",
            0x70,
            1,
            1,
            0x3c
        ));
        assert!(!cap(
            "MnR13C00R01",
            "mn_winter_north_shore",
            0xab,
            0,
            0,
            0x60
        ));
        assert!(!cap(
            "MnR13C00R02",
            "mn_winter_north_shore",
            0xab,
            0,
            0,
            0x3c
        ));
        assert_ne!(palette(Stone::Shield, true), palette(Stone::Shield, false));
        assert!((0..170).any(|x| ink(Stone::Shield, x, 40, false) == 3));
    }
}
