//! Weathered log seats and the iron grate over each preserve fire scar.

use super::{BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment};
use crate::bevy_shell::{source_block_at, tileset_collision_tokens};

const LOG: [&[u8; 16]; 16] = [
    b"................",
    b"................",
    b"..........##....",
    b".........#u#....",
    b"..#######+######",
    b".#uu++++++---uo#",
    b"#u++---uu--+#oo#",
    b"#---=-----=#o=o#",
    b"#===---====#oo#.",
    b".##====#######..",
    b"..#@@#....#@@#..",
    b"..####....####..",
    b"...,,,,,,,,,,...",
    b"................",
    b"................",
    b"................",
];

const GRATE: [&[u8; 16]; 16] = [
    b"................",
    b"......,,@@@,....",
    b"...@@@,,###@@...",
    b"..,###==##==#@..",
    b".@############,.",
    b".#,#=#=#=#=#,#@.",
    b".@,#=#o#=#o#,#,.",
    b"..,#o#=#o#=#,#@.",
    b"..,#=#o#o#o#,##.",
    b".@############,.",
    b".#,#,,==,,=##@,.",
    b"..@#@@,,,@@#@...",
    b"...###,@###,,...",
    b"....,,,,,,,.....",
    b"................",
    b"................",
];

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    left: i32,
    top: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
    snow: bool,
) {
    let map = source.map.map_name.as_str();
    if !(map.starts_with("MnBoundarySafariC") || map == "MnBoundaryWaters")
        || source.tileset.tileset_id != "mn_boundary_safari"
    {
        return;
    }
    let hearth = match map {
        "MnBoundarySafariC00R00" => Some((29, 27)),
        "MnBoundarySafariC01R00" => Some((51, 40)),
        "MnBoundarySafariC00R02" => Some((27, 6)),
        "MnBoundarySafariC01R02" => Some((37, 0)),
        _ => None,
    };
    for (slot, tile) in tiles.iter_mut().enumerate() {
        let (x, y) = (slot % COLUMNS, slot / COLUMNS);
        let u = x as i32 - left;
        let v = y as i32 - top;
        if !(0..source.width).contains(&u) || !(0..source.height).contains(&v)
            || tile.priority_from_row.is_some() || y >= ROWS
        {
            continue;
        }
        let block = source_block_at(source, u, v);
        let log = block == 0x83 && u % 4 >= 2 && v % 4 >= 2;
        if !log && (block != 2 || hearth != Some((u / 2, v / 2))) {
            continue;
        }
        let q = (u % 4 / 2 + 2 * (v % 4 / 2)) as usize;
        let role = tileset_collision_tokens(source.tileset, block)
            .and_then(|cells| cells.get(q)).map(String::as_str);
        if role != Some(if log { "WALL" } else { "FLOOR" }) {
            continue;
        }
        let pattern = if log { LOG } else { GRATE };
        let colors = std::array::from_fn(|i| {
            let px = x * 8 + i % 8;
            let py = y * 8 + i / 8;
            let start = (py * COLUMNS * 8 + px) * 4;
            let letter = pattern[v as usize % 2 * 8 + i / 8][u as usize % 2 * 8 + i % 8];
            let color = match letter {
                b'#' => [46, 43, 47],
                b'@' => [137, 139, 127],
                b'u' | b'+' if snow => [230, 240, 252],
                b'u' => [222, 192, 135],
                b'+' => [177, 141, 99],
                b'-' => [121, 91, 67],
                b'o' if log => [208, 173, 117],
                b'o' => [230, 104, 46],
                b'=' => [78, 63, 55],
                b',' => [103, 99, 80],
                _ if snow && log => [193, 213, 225],
                _ if log => [180, 207, 119],
                _ => return [data[start], data[start + 1], data[start + 2]],
            };
            let ink = pigment(color, &source.art_key.time_of_day);
            data[start..start + 3].copy_from_slice(&ink);
            ink
        });
        cave_pixels::reduce(&colors, tile);
    }
}
