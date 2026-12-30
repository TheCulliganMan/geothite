//! Four by four walking squares, half under the fly. A soft bedroll and
//! the zipped gear bag flank the two center exit tiles.

use crystal_core::northstar::boundary_tents::BOUNDARY_TENTS;

use super::{BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment};

const INK: u32 = 0x242638;
const EDGE: u32 = 0x403549;
const SUN: u32 = 0xffc258;
const CANVAS: u32 = 0xf06c30;
const SHADE: u32 = 0xa83822;
const CORD: u32 = 0xffedbe;

fn wall(x: i32, y: i32) -> u32 {
    let dx = (x - 32).abs();
    let edge = y - dx * dx / 50;
    let seam = dx - (4 + y * 4 / 5);
    if edge < 0 {
        return 0x292634;
    }
    if edge < 2 || y >= 30 {
        return INK;
    }
    // A single vent looking back to the spruce line.
    let sill = 10 + dx * dx / 14;
    if (sill..=24).contains(&y) {
        return match y {
            24 => INK,
            _ if y == sill => INK,
            _ if y >= 22 || (x % 8 - 4).abs() * 2 <= y - 15 - (x / 8) % 3 => 0x255458,
            _ => 0x90d4d0,
        };
    }
    match seam {
        -1 => CORD,
        0 => INK,
        1..=3 => SHADE,
        _ if edge < 4 || y >= 28 || dx > 29 => SHADE,
        _ if dx + y < 16 || seam == -4 => SUN,
        _ => CANVAS,
    }
}

fn pixel(x: i32, y: i32) -> u32 {
    if y < 32 {
        return wall(x, y);
    }
    if (3..=15).contains(&x) && (33..=60).contains(&y) {
        return match (x, y) {
            (3 | 15, _) | (_, 33 | 60) => INK,
            (6..=12, 35..=38) => CORD,
            (_, 34..=39) => EDGE,
            (4..=5, _) | (_, 40 | 45 | 50 | 55 | 59) => 0x276674,
            (13, _) => SUN,
            _ => 0x51b1ae,
        };
    }
    if (50..=59).contains(&x) && (34..=47).contains(&y) {
        return match (x, y) {
            (50 | 59, _) | (_, 34 | 37 | 44 | 47) => INK,
            (51 | 58, _) => SHADE,
            (52, _) => SUN,
            _ => CANVAS,
        };
    }
    // Chevron across both sides of the open flap.
    if (16..48).contains(&x) && y >= 48 {
        let dx = (x - 32).abs();
        return match (dx, y) {
            (15.., _) | (_, 48 | 63) => INK,
            (12.., _) | (_, 49 | 62) => SUN,
            (0..=7, _) if (57..=59).contains(&(y + dx)) => CORD,
            _ => CANVAS,
        };
    }
    match (x.min(63 - x), y) {
        (0, _) | (_, 62..) => INK,
        (1, _) | (_, 60..) => SHADE,
        (2, _) | (_, 58..=59) => CANVAS,
        _ if x % 16 == 0 || y == 48 => 0x394253,
        _ if (x + 2 * y) % 7 == 0 => 0x586172,
        _ => 0x505669,
    }
}

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    left: i32,
    top: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) -> bool {
    if !BOUNDARY_TENTS.iter().any(|site| site.name == source.map.map_name)
        || (source.width, source.height) != (8, 8)
        || source.tileset.tileset_id != "traditional_house"
    {
        return false;
    }
    for row in 0..8 {
        for col in 0..8 {
            let (x, y) = ((left + col) as usize, (top + row) as usize);
            if x >= COLUMNS || y >= ROWS {
                continue;
            }
            let slot = y * COLUMNS + x;
            let colors = std::array::from_fn(|i| {
                let ink = pixel(col * 8 + (i % 8) as i32, row * 8 + (i / 8) as i32);
                let [_, r, g, b] = ink.to_be_bytes();
                let color = pigment([r, g, b], &source.art_key.time_of_day);
                let start = ((y * 8 + i / 8) * COLUMNS * 8 + x * 8 + i % 8) * 4;
                data[start..start + 3].copy_from_slice(&color);
                color
            });
            cave_pixels::reduce(&colors, &mut tiles[slot]);
        }
    }
    true
}
