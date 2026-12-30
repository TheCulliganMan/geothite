//! Red River prairie streets and grain yard on the actual Moorhead floor
//! source. The old fluorescent Modern brick never survives on this district.
//! Native doors, buoy wall, sign blocks, actors and source floor roles remain.
use super::{
    BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment,
    source_block_at, tileset_collision_tokens,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ground {
    Brick,
    Yard,
    Green,
    Promenade,
}
fn area(b: u16, bx: i32, by: i32) -> Option<Ground> {
    match (b, bx, by) {
        (0x44, 5, _) => Some(Ground::Promenade),
        (6, 6..=13, 16..=17) => Some(Ground::Yard),
        (6, 13, 11..=15) => Some(Ground::Yard),
        (6, 6..=15, 1..=10) | (6, 5, 6) => Some(Ground::Brick),
        (0, 7..=13, 7..=10) | (0, 10..=14, 1..=5) | (0, 6..=12, 12) | (0, 6 | 12, 13..=15) => Some(Ground::Green),
        _ => None,
    }
}
fn inks(g: Ground, snow: bool) -> [[u8; 3]; 4] {
    match (g, snow) {
        (Ground::Promenade, false) => [
            [33, 49, 56],
            [74, 112, 109],
            [221, 146, 74],
            [255, 219, 138],
        ],
        (Ground::Promenade, true) => [
            [39, 54, 71],
            [83, 128, 131],
            [226, 169, 96],
            [234, 248, 255],
        ],
        (Ground::Brick, false) => [
            [114, 76, 59],
            [162, 112, 83],
            [199, 150, 111],
            [229, 192, 149],
        ],
        (Ground::Yard, false) => [
            [108, 101, 84],
            [154, 145, 122],
            [190, 181, 151],
            [225, 210, 164],
        ],
        (Ground::Green, false) => [
            [135, 151, 79],
            [165, 184, 99],
            [189, 204, 119],
            [218, 220, 148],
        ],
        (Ground::Brick, true) => [
            [125, 139, 155],
            [168, 179, 180],
            [208, 214, 212],
            [240, 244, 243],
        ],
        (Ground::Yard, true) => [
            [130, 143, 152],
            [166, 178, 180],
            [203, 215, 217],
            [239, 245, 247],
        ],
        (Ground::Green, true) => [
            [150, 168, 182],
            [190, 205, 216],
            [221, 231, 235],
            [246, 250, 250],
        ],
    }
}
fn tex(g: Ground, x: i32, y: i32, snow: bool) -> usize {
    let fleck = (x * 17 + y * 29 + x * y).rem_euclid(97);
    let u = x.rem_euclid(32);
    let v = y.rem_euclid(32);
    let joint = (x + (y.div_euclid(8).rem_euclid(2)) * 8).rem_euclid(16);
    match g {
        Ground::Promenade => {
            // A wrought-iron upright and brass diamond follow the bank.
            // The adjacent paving occupies the full public walking lane.
            let (dx, dy) = ((u - 4).abs(), (v - 16).abs());
            if dy <= 4 && dx + dy < 4 {
                return match dx + dy {
                    3 => 0,
                    2 => 2,
                    _ => 3,
                };
            }
            match (u, v % 16) {
                (1..=7, 0 | 6) | (1 | 7, 1..=5) => 0,
                (2..=6, 1) | (2, 2..=4) | (4, 3) => 3,
                (2..=6, 2..=4) => 2,
                (2..=6, 5) | (2 | 6, _) => 0,
                (3, _) => 3,
                (4, _) => 2,
                _ => 1,
            }
        }
        Ground::Brick => {
            if y.rem_euclid(8) == 0 || joint == 0 {
                1
            } else if y.rem_euclid(8) == 1 || fleck == 2 {
                3
            } else if fleck == 1 {
                1
            } else {
                2
            }
        }
        Ground::Green => {
            if snow {
                if fleck < 2 { 1 } else { 2 }
            } else if fleck < 3 {
                1
            } else if fleck == 5 || fleck == 7 {
                3
            } else {
                2
            }
        }
        Ground::Yard => {
            // Two embedded weighing/handling bands below the grain door.
            // Flat painted metal markings remain walkable, not new props.
            let bx = x.div_euclid(32);
            let by = y.div_euclid(32);
            if !snow && by == 17 && matches!(bx, 7 | 8 | 11 | 12) && (v == 10 || v == 21) {
                1
            } else if !snow
                && by == 16
                && (bx == 8 || bx == 10)
                && (2..=3).contains(&u)
                && (v / 6) % 2 == 0
            {
                3
            } else if u == 0 || v == 0 {
                1
            } else if u == 1 || v == 1 || fleck == 3 {
                3
            } else if fleck == 1 {
                1
            } else {
                2
            }
        }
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
    if source.map.map_name != "MnMoorhead" || source.tileset.tileset_id != "johto_modern" {
        return;
    }
    for sy in row.max(0)..(row + source.height).min(ROWS as i32) {
        for sx in col.max(0)..(col + source.width).min(COLUMNS as i32) {
            let (x, z) = (sx - col, sy - row);
            let b = source_block_at(source, x, z);
            let Some(g) = area(b, x.div_euclid(4), z.div_euclid(4)) else {
                continue;
            };
            let expected = if g == Ground::Promenade {
                ["WALL", "FLOOR", "WALL", "FLOOR"]
            } else {
                ["FLOOR"; 4]
            };
            if !tileset_collision_tokens(source.tileset, b)
                .is_some_and(|roles| roles.iter().map(String::as_str).eq(expected))
            {
                continue;
            }
            let g = if g == Ground::Promenade && x % 4 != 0 { Ground::Brick } else { g };
            let slot = sy as usize * COLUMNS + sx as usize;
            let tile = &mut tiles[slot];
            if tile.priority_from_row.is_some() || tile.palette == [[0; 3]; 4] {
                continue;
            }
            let pal = inks(g, snow).map(|p| pigment(p, &source.art_key.time_of_day));
            let mut colors = [[0; 3]; 64];
            for (i, c) in colors.iter_mut().enumerate() {
                *c = pal[tex(g, x * 8 + (i % 8) as i32, z * 8 + (i / 8) as i32, snow)];
                let pixel = ((sy as usize * 8 + i / 8) * COLUMNS * 8 + sx as usize * 8 + i % 8) * 4;
                data[pixel..pixel + 3].copy_from_slice(c);
            }
            cave_pixels::reduce(&colors, tile);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_moorhead_roles() {
        assert_eq!(area(6, 8, 16), Some(Ground::Yard));
        assert_eq!(area(6, 6, 6), Some(Ground::Brick));
        assert_eq!(area(0, 6, 14), Some(Ground::Green));
        assert_eq!(area(0x35, 2, 12), None);
        assert_eq!(area(0x8a, 9, 15), None);
        assert_eq!(area(0x45, 6, 7), None);
        assert!(
            inks(Ground::Brick, false)
                .iter()
                .all(|p| p[0] > p[1] && p[1] > p[2])
        );
    }
}
