//! The west Voyageurs causeway in the actual 2801 source contains WALK/WALL
//! rather than a navigable underpass. Dress it in its existing base layer:
//! never change a collision token, shoreline opening, or mandatory encounter.
use super::scenery::{Field, Window};
use crate::{RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};
const MAP: &str = "MnR20C00R00";
const BANK: &str = "mn_winter_tamarack";
const NORTH: [u8; 16] = [32, 32, 32, 32, 48, 48, 48, 48, 6, 6, 6, 6, 6, 6, 6, 6];
const SOUTH: [u8; 16] = [6, 6, 6, 6, 6, 6, 6, 6, 32, 32, 32, 32, 48, 48, 48, 48];
const ORIGIN: [i32; 2] = [38 * 16, 40 * 16];
const WIDTH: i32 = 192;
const HEIGHT: i32 = 64;

fn authenticated(field: &Field<'_>, layout: &[u8]) -> bool {
    field.map.map_name == MAP
        && field.tileset.tileset_id == BANK
        && (field.map.attributes.width, field.map.attributes.height) == (32, 24)
        && layout.get(0x82 * 16..0x83 * 16) == Some(NORTH.as_slice())
        && layout.get(0x81 * 16..0x82 * 16) == Some(SOUTH.as_slice())
        && (38..50).all(|x| {
            (40..44).all(|y| {
                let b = if y < 42 { 0x82 } else { 0x81 };
                let role = if y == 40 || y == 43 { "WALL" } else { "FLOOR" };
                field.block(x, y) == Some(b) && field.cell(x, y) == Some(role)
            })
        })
}

// Rail courses remain entirely within the existing blocked 16px strips.
// Alternating grain, exposed bolts, and end sill dovetails avoid the flat
// repeated sandy-road treatment. Snow accumulates on rail caps and along
// both sides of an exposed deck; a worn middle lane retains wood grain.
fn ink(x: i32, y: i32, snow: bool) -> u32 {
    let edge = y.min(63 - y);
    let end = x.min(191 - x);
    let frost = if snow {
        [0xe6f1f6, 0xc5d9e1, 0x90a6b2]
    } else {
        [0xffd38b, 0xba8050, 0x704424]
    };
    let timber = [0xc38a55, 0xd49d64, 0xbf804a, 0xd8a46e, 0xc88f50];
    if edge < 16 {
        let post = x % 32;
        let cap = post < 5 || end < 5;
        return if edge == 0 || edge == 15 {
            0x483539
        } else if cap {
            match edge {
                1..=3 => frost[0],
                4..=8 => frost[1],
                9..=12 => 0x876342,
                _ => 0x65402c,
            }
        } else if edge == 1 || edge == 6 {
            frost[0]
        } else if edge == 2 || edge == 7 {
            frost[1]
        } else if edge == 5 || edge == 9 {
            0x63442f
        } else if edge < 6 || edge < 10 {
            0x996940
        } else if edge < 13 {
            if snow { frost[2] } else { 0x8b6844 }
        } else {
            0x664930
        };
    }
    let slat = x / 8;
    let cross = x % 8;
    let seam = y == 16 || y == 47 || cross == 0;
    let snow_cover =
        snow && (edge < 19 + (x * 7 + x / 9).rem_euclid(7) || (x / 19 + y / 7).rem_euclid(13) == 0);
    if end < 4 {
        return if end == 0 || end == 3 {
            0x58463d
        } else if snow {
            frost[1]
        } else {
            0x9e7656
        };
    }
    if seam {
        return if snow_cover { frost[2] } else { 0x68452f };
    }
    if (y == 20 || y == 43) && cross == 2 {
        return 0x654c38;
    }
    let grain = (x * 17 + y * 3 + slat * 13).rem_euclid(43);
    if snow_cover {
        if grain < 6 { frost[1] } else { frost[0] }
    } else if cross == 1 {
        if snow { 0xd5b38b } else { 0xefd19a }
    } else if grain < 2 {
        0xa26d42
    } else {
        timber[(slat * 7).rem_euclid(5) as usize]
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
    let field = Field { map, tileset };
    let window = Window::new(start, time);
    if !window.sees(ORIGIN, WIDTH, HEIGHT) || !authenticated(&field, layout) {
        return;
    }
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let Some(at) = window.offset(ORIGIN[0] + x, ORIGIN[1] + y) else {
                continue;
            };
            if data.get(at + 3).is_some_and(|&alpha| alpha != 0) {
                window.paint(data, ORIGIN[0] + x, ORIGIN[1] + y, ink(x, y, snow), 255);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_deck_and_rails_are_distinct_and_seasonal() {
        assert_eq!(NORTH[8..], [6; 8]);
        assert_eq!(SOUTH[..8], [6; 8]);
        assert_eq!(WIDTH * HEIGHT, 12 * 4 * 16 * 16);
        assert_ne!(ink(21, 32, false), ink(24, 32, false));
        assert_ne!(ink(2, 2, false), ink(2, 2, true));
        assert_ne!(ink(19, 17, false), ink(19, 17, true));
        assert_eq!(ink(32, 0, false), ink(32, 63, false));
        assert_eq!(ink(2, 30, false), ink(189, 30, false));
    }
}
