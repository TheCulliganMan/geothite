//! Staggered granite sidewalk slabs. Edge courses stop at intersections.
use super::{
    BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, open_surface, pigment,
};

// The quarry workers set a two-tone wind rose into the south garden.
fn wind_rose(x: i32, y: i32) -> Option<usize> {
    let (dx, dy) = (2 * x - 31, 2 * y - 31);
    let (a, b) = (dx.abs().max(dy.abs()), dx.abs().min(dy.abs()));
    match a + 3 * b {
        0..=8 => Some(3),
        9..=28 => Some(if (dx * dy > 0) == (dx.abs() > dy.abs()) {
            0
        } else {
            3
        }),
        29..=32 => Some(1),
        _ if a == b && (9..=17).contains(&a) => Some(0),
        _ => None,
    }
}

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
    snow: bool,
) {
    let map = source.map;
    if !map
        .events
        .warps
        .iter()
        .any(|w| w.target_map == "MN_ST_CLOUD_CAMPUS_LIBRARY")
    {
        return;
    }
    let width = i32::from(map.attributes.width);
    // The route approaches, bridge apron and river road retain their sand.
    // Carry the walk around the three open quarters of the Gym sign.
    let paved = |x: i32, y: i32| {
        let street = matches!(
            (x, y),
            (3..=10 | 18..=19, 2..=5) | (13..=22, 6) | (1..=11, 14) | (6, 15) | (4..=8, 16)
        );
        street && matches!(map.blocks.get((y * width + x) as usize), Some(1 | 0x45))
    };
    let palette = if snow {
        [[115, 142, 170], [174, 193, 211], [211, 226, 237], [240, 249, 253]]
    } else {
        [[146, 111, 113], [198, 174, 169], [225, 207, 193], [248, 228, 205]]
    }
    .map(|ink| pigment(ink, &source.art_key.time_of_day));
    for sy in row.max(0)..(row + source.height).min(ROWS as i32) {
        for sx in col.max(0)..(col + source.width).min(COLUMNS as i32) {
            let (u, v) = (sx - col, sy - row);
            let (bx, by) = (u / 4, v / 4);
            if !paved(bx, by) || !open_surface(source, u, v) {
                continue;
            }
            let slot = sy as usize * COLUMNS + sx as usize;
            let tile = &mut tiles[slot];
            if tile.priority_from_row.is_some() {
                continue;
            }
            let west = !paved(bx - 1, by);
            let east = !paved(bx + 1, by);
            let north = !paved(bx, by - 1);
            let south = !paved(bx, by + 1);
            let mut colors = [[0; 3]; 64];
            for (i, color) in colors.iter_mut().enumerate() {
                let x = u * 8 + i as i32 % 8;
                let y = v * 8 + i as i32 / 8;
                let edge = [
                    if west { x % 32 } else { 32 },
                    if east { 31 - x % 32 } else { 32 },
                    if north { y % 32 } else { 32 },
                    if south { 31 - y % 32 } else { 32 },
                ]
                .into_iter()
                .min()
                .unwrap_or(32);
                let joint = (x + y / 8 % 2 * 8) % 16;
                let fleck = (x * 31 + y * 13 + x * y) % 73;
                let ink = match edge {
                    0 if (x + y) % 8 == 1 => 0,
                    0 | 3 => 1,
                    1 => 3,
                    2 => 1,
                    _ if joint == 0 || y % 8 == 0 || fleck == 1 => 1,
                    _ if y % 8 == 1 || fleck == 3 => 3,
                    _ => 2,
                };
                *color = if (bx, by) == (6, 16) {
                    palette[wind_rose(x % 32, y % 32).unwrap_or(ink)]
                } else if snow && edge < 1 + (x.div_euclid(7) + y.div_euclid(5)).rem_euclid(3) {
                    palette[3]
                } else {
                    palette[ink]
                };
                let pixel = ((sy as usize * 8 + i / 8) * COLUMNS * 8 + sx as usize * 8 + i % 8) * 4;
                data[pixel..pixel + 3].copy_from_slice(color);
            }
            cave_pixels::reduce(&colors, tile);
        }
    }
}
