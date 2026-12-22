//! Rose Walk's lower pond. The sculpture and its reflection share the
//! background layer, leaving the bridge, shore and animated water intact.
use super::{BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment};

type Ink = [u8; 3];
const OUTLINE: Ink = [33, 44, 73];
const SILVER: Ink = [180, 213, 227];
const GLINT: Ink = [250, 254, 244];
const BLUE: Ink = [75, 112, 158];
const DARK: Ink = [102, 23, 58];
const RED: Ink = [220, 35, 62];
const SCARLET: Ink = [255, 83, 75];

fn sculpture(x: i32, y: i32) -> Option<Ink> {
    let dx = x - 23;
    let dy = y - 18;
    // Curved stem with a glint on its left edge.
    if (1..=11).contains(&y) {
        let stem = 23 + (11 - y) * (11 - y) / 10;
        if (stem - 1..=stem + 2).contains(&x) {
            return Some(if x == stem && y > 2 { BLUE } else { OUTLINE });
        }
    }
    let r = dx * dx + dy * dy;
    if r <= 111 && !(dy <= -9 && dx.abs() < 3) {
        return Some(if r > 87 {
            DARK
        } else if (dx + 4).pow(2) + (dy + 4).pow(2) <= 4 || (dx, dy) == (-7, 0) {
            GLINT
        } else if (dx + 2).pow(2) + (dy + 3).pow(2) > 118 {
            DARK
        } else if (dx + 2).pow(2) + (dy + 2).pow(2) < 48 && dx + dy < -1 {
            SCARLET
        } else {
            RED
        });
    }
    // Polished bowl, with a thin lip and the cherry reflected inside.
    let bowl = dx * dx + 9 * (y - 31).pow(2);
    if bowl <= 360 {
        return Some(if bowl > 294 {
            OUTLINE
        } else if y <= 28 {
            BLUE
        } else if y < 31 && dx.abs() < 7 {
            DARK
        } else if y == 31 || (y == 32 && dx < 0) {
            GLINT
        } else if y >= 34 || dx > 11 {
            BLUE
        } else {
            SILVER
        });
    }
    // The spoon rises from both ends to form a miniature arch.
    if (37..=91).contains(&x) {
        let top = 21 + (x - 60).pow(2) / 76;
        let depth = if x > 81 { 7 } else { 5 };
        let z = y - top;
        if (0..=depth).contains(&z) {
            return Some(if z == 0 || z == depth || x == 91 {
                OUTLINE
            } else if z == 1 || (x > 81 && z == 2) {
                GLINT
            } else if z >= depth - 1 {
                BLUE
            } else {
                SILVER
            });
        }
    }
    // Broken horizontal reflections leave the moving surface visible.
    match (x, y) {
        (9..=36, 38) | (14..=30, 40) | (81..=94, 42) | (84..=91, 44) => Some([30, 101, 164]),
        (6..=16, 39) | (30..=39, 39) | (78..=84, 43) | (88..=93, 45) => Some([138, 232, 240]),
        (19..=27, 39) | (21..=24, 41) => Some([162, 92, 146]),
        _ => None,
    }
}

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    if source.map.map_name != "MnR04C00R00"
        || source.map.attributes.width != 28
        || source.map.blocks.get(11 * 28 + 13..11 * 28 + 16) != Some(&[7, 7, 7])
        || source.map.blocks.get(10 * 28 + 7) != Some(&0x19)
    {
        return;
    }
    let left = col + 13 * 4;
    let top = row + 10 * 4 + 2;
    for ty in 0..6 {
        let sy = top + ty;
        if !(0..ROWS as i32).contains(&sy) {
            continue;
        }
        for tx in 0..12 {
            let sx = left + tx;
            if !(0..COLUMNS as i32).contains(&sx) {
                continue;
            }
            let tile = &mut tiles[sy as usize * COLUMNS + sx as usize];
            let mut touched = false;
            let colors = std::array::from_fn(|i| {
                let (u, v) = (i % 8, i / 8);
                let start = ((sy as usize * 8 + v) * COLUMNS * 8 + sx as usize * 8 + u) * 4;
                let pixel = &mut data[start..start + 3];
                if let Some(ink) = sculpture(tx * 8 + u as i32, ty * 8 + v as i32) {
                    pixel.copy_from_slice(&pigment(ink, &source.art_key.time_of_day));
                    touched = true;
                }
                [pixel[0], pixel[1], pixel[2]]
            });
            if touched {
                cave_pixels::reduce(&colors, tile);
            }
        }
    }
}
