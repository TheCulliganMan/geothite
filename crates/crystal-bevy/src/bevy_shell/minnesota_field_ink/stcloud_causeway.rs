//! Stone road span over St Cloud's actual Mississippi channel. Its source
//! floor and edge wall permissions are not a Surf underpass; simply dress
//! those existing six metatiles, keeping both shore mouths untouched.
use super::scenery::{Field, Window};
use crate::{RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};
const MAP: &str = "MnStCloud";
const BANK: &str = "mn_outdoor_modern_stairs_glacier_rail";
const WEST: [u8; 16] = [74, 6, 6, 6, 74, 6, 6, 6, 74, 6, 6, 6, 74, 6, 6, 6];
const EAST: [u8; 16] = [6, 6, 6, 74, 6, 6, 6, 74, 6, 6, 6, 74, 6, 6, 6, 74];
const ORIGIN: [i32; 2] = [22 * 16, 16 * 16];
fn authenticated(f: &Field<'_>, layout: &[u8]) -> bool {
    f.map.map_name == MAP
        && f.tileset.tileset_id == BANK
        && (f.map.attributes.width, f.map.attributes.height) == (24, 18)
        && layout.get(0x44 * 16..0x45 * 16) == Some(WEST.as_slice())
        && layout.get(0x46 * 16..0x47 * 16) == Some(EAST.as_slice())
        && (22..26).all(|x| {
            (16..22).all(|y| {
                f.block(x, y) == Some(if x < 24 { 0x44 } else { 0x46 })
                    && f.cell(x, y) == Some(if x == 22 || x == 25 { "WALL" } else { "FLOOR" })
            })
        })
}
fn ink(x: i32, y: i32, snow: bool) -> u32 {
    let edge = x.min(63 - x);
    let end = y.min(95 - y);
    let stone = if snow {
        [0xf0f7fb, 0xd3e5eb, 0xb3c7d1, 0x758c99]
    } else {
        [0xd5c5aa, 0xc3b398, 0xa28e70, 0x706659]
    };
    if edge < 16 {
        let post = (y % 24) < 6 || end < 5;
        return match edge {
            0 | 15 => 0x525457,
            1 | 7 => stone[0],
            2..=6 if post => stone[1],
            2..=6 => stone[2],
            8..=10 if post => stone[2],
            8..=10 => 0x697c84,
            11..=13 => stone[1],
            _ => stone[3],
        };
    }
    let row = y / 12;
    let col = (x + row % 2 * 7) / 14;
    let joint = (x + row % 2 * 7) % 14;
    let worn = snow && (x - 31).abs() < 7 + (y * 3).rem_euclid(5);
    let base = if worn {
        [0xc7c0b3, 0xbdb3a3, 0xc8c1b6]
    } else if snow {
        [0xe1edf2, 0xd3e3eb, 0xe9f2f7]
    } else {
        [0xc7bda7, 0xc1b098, 0xd1c1a7]
    };
    if end < 3 {
        return if end == 0 { stone[3] } else { stone[1] };
    }
    match (joint, y % 12) {
        (0, _) | (_, 0) => stone[3],
        (1, _) | (_, 1) => stone[0],
        (13, _) | (_, 11) => stone[2],
        _ => base[(row * 5 + col * 3).rem_euclid(3) as usize],
    }
}
pub(in crate::bevy_shell) fn paint(
    map: &RuntimeMapCatalogSnapshot,
    tileset: &RuntimeTilesetCatalogSnapshot,
    start: [i16; 2],
    time: &str,
    snow: bool,
    layout: &[u8],
    data: &mut [u8],
) {
    let f = Field { map, tileset };
    let w = Window::new(start, time);
    if !w.sees(ORIGIN, 64, 96) || !authenticated(&f, layout) {
        return;
    }
    for y in 0..96 {
        for x in 0..64 {
            let Some(at) = w.offset(ORIGIN[0] + x, ORIGIN[1] + y) else {
                continue;
            };
            if data.get(at + 3).is_some_and(|&a| a != 0) {
                w.paint(data, ORIGIN[0] + x, ORIGIN[1] + y, ink(x, y, snow), 255);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_masonry_changes_with_weather_not_extent() {
        assert_eq!(ink(2, 2, false), ink(61, 2, false));
        assert_ne!(ink(2, 2, false), ink(2, 2, true));
        assert_ne!(ink(26, 23, false), ink(26, 23, true));
        assert_eq!(ink(32, 0, false), ink(32, 95, false));
    }
}
