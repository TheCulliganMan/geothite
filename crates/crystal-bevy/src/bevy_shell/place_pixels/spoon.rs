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

// Side elevation across the pond. The bowl rises from the low joint
// at the waterline. Its silver rim disappears behind the fruit.
fn sculpture(x: i32, y: i32) -> Option<Ink> {
    let dx = x - 89;
    let dy = y - 18;
    let stem = 89 - ((y - 9).pow(2) / 19);
    if (y <= 11 && (x - stem).abs() <= 1) || (x - 85).pow(2) + (y - 1).pow(2) <= 4 {
        return Some(
            if (x, y) == (84, 0) || (x == stem && (5..=8).contains(&y)) {
                BLUE
            } else {
                [24, 23, 46]
            },
        );
    }
    let r = dx * dx + dy * dy;
    if r <= 99 {
        return Some(if r > 82 || dy >= 8 {
            DARK
        } else if (dx + 3).abs() + (dy + 4).abs() <= 1 || (dx, dy) == (-3, 0) {
            GLINT
        } else if (dx + 3).pow(2) + (dy + 3).pow(2) > 119 {
            [135, 11, 43]
        } else if (dx + 3).pow(2) + (dy + 4).pow(2) < 22 {
            SCARLET
        } else if dx + dy > 3 {
            [188, 12, 38]
        } else {
            RED
        });
    }
    // Rotated ellipse with the cherry's cool shadow inside the lip.
    let long = 4 * (x - 84) - 3 * (y - 29);
    let cross = 3 * (x - 84) + 4 * (y - 29);
    let bowl = long * long + 11 * cross * cross;
    if bowl <= 12300 {
        return Some(if bowl > 10800 {
            OUTLINE
        } else if cross >= 20 {
            GLINT
        } else if dx * dx + dy * dy <= 175 && cross < 10 {
            BLUE
        } else if cross < -19 {
            SILVER
        } else if cross < 6 {
            GLINT
        } else {
            [209, 228, 239]
        });
    }
    // Wide, pale arch, tapering where the handle meets the bowl.
    if (4..=69).contains(&x) {
        let top = 24 + (x - 33).pow(2) / 87;
        let depth = if x < 15 { 6 } else { 4 };
        let z = y - top;
        if (0..=depth).contains(&z) {
            return Some(if z == 0 || z == depth || x == 4 {
                OUTLINE
            } else if z == 1 || x < 14 && z == 2 {
                GLINT
            } else if z == depth - 1 {
                BLUE
            } else {
                SILVER
            });
        }
    }
    match (x, y) {
        (3..=16, 40) | (55..=78, 44) | (65..=72, 46) => Some([30, 101, 164]),
        (2..=10, 41) | (48..=61, 43) | (72..=81, 45) => Some([138, 232, 240]),
        (85..=94, 39) | (88..=92, 41) | (90..=96, 43) => Some([176, 86, 140]),
        _ => None,
    }
}

// The bridge already has a rail. Return it around both blocked banks
// and the far shore without painting across the walkable ends of the deck.
fn fence(x: i32, y: i32, snow: bool) -> Option<Ink> {
    let edge = x.min(159 - x);
    let (along, across) = if y >= 80 && edge >= 8 {
        (x - 8, y - 88)
    } else if edge <= 15 && y <= 88 {
        (y, edge - 8)
    } else {
        return None;
    };
    let post = (along + 8) % 16 - 8;
    let wood = match (post.abs(), across) {
        (0..=2, -7..=-6) | (3, -5..=4) | (0..=2, 5) => 0,
        (0..=2, -5..=-4) => 3,
        (0..=2, -3..=4) => {
            if post <= 0 {
                2
            } else {
                1
            }
        }
        (_, -3 | 0 | 4) => 0,
        (_, -2 | 2) => 3,
        (_, -1 | 3) => 1,
        _ => return None,
    };
    Some(if snow {[ [61,55,58],[139,111,91],[180,164,146],[236,246,250] ][wood]} else {[[76,46,48],[155,86,52],[222,151,82],[255,222,150]][wood]})
}
pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
    snow: bool,
) {
    if source.map.map_name != "MnR04C00R00"
        || source.map.attributes.width != 28
        || source.map.blocks.get(11 * 28 + 13..11 * 28 + 16) != Some(&[7, 7, 7])
        || source.map.blocks.get(10 * 28 + 7) != Some(&0x19)
    {
        return;
    }
    let left = col + 12 * 4;
    let top = row + 10 * 4 + 2;
    for ty in 0..12 {
        let sy = top + ty;
        if !(0..ROWS as i32).contains(&sy) {
            continue;
        }
        for tx in 0..20 {
            let rail = tx < 2 || tx >= 18 || ty >= 10;
            if !rail && (ty >= 6 || !(3..17).contains(&tx)) {
                continue;
            }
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
                let x = tx * 8 + u as i32;
                let y = ty * 8 + v as i32;
                let ink = if rail {
                    fence(x, y, snow)
                } else {
                    if snow && y >= 39 { None } else { sculpture(x - 24, y) }
                };
                if let Some(ink) = ink {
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
