//! Local Glacier Line waiting-hall art. The common train and its animated
//! door/rail backing remain source-owned; only the verified body palette and
//! FLOOR drawing receive paint. The train controller is never called here.
use super::{
    BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment,
    source_block_at, tileset_collision_tokens,
};
use crystal_render_api::station_hall::{self, Floor, Station};
const BODY: [u32; 4] = [0x7fffe, 0xfffff, 0xf3fcf, 0xa2045];
fn body(s: Station, source: &ResolvedRenderSource<'_>, x: i32, z: i32) -> bool {
    let local = x - s.train_x();
    if !(0..20).contains(&local) || !(8..12).contains(&z) {
        return false;
    }
    if (0..5).any(|i| {
        source_block_at(source, s.train_x() + i * 4, 8)
            != [0x10, 0x11, 0x15, 0x12, 0x13][i as usize]
    }) {
        return false;
    }
    BODY[(z - 8) as usize] & (1 << local) != 0
}
fn train_color(c: [u8; 3]) -> [u8; 3] {
    match c {
        [57, 57, 57] => [40, 49, 59],
        [107, 107, 107] => [77, 101, 110],
        [156, 156, 156] => [166, 181, 183],
        [247, 231, 214] => [247, 234, 218],
        [255, 132, 8] => [210, 125, 53],
        _ => c,
    }
}
fn sign(s: Station, x: i32, y: i32) -> Option<[u8; 3]> {
    // Enamel nameboard shown as the back-platform canopy fascia; it stays
    // below the native clock and crest, outside all passenger-door sprites.
    let name = s.name().as_bytes();
    let wide = name.len() as i32 * 4 - 1;
    let start = s.size()[0] * 4 - wide / 2;
    let left = start - 4;
    let right = start + wide + 4;
    if !(36..=45).contains(&y) || !(left..right).contains(&x) {
        return None;
    }
    if x == left || x == right - 1 || y == 36 || y == 45 {
        return Some([40, 42, 41]);
    }
    if y == 37 || y == 44 {
        return Some([201, 174, 113]);
    }
    let i = x - start;
    let row = y - 39;
    if i >= 0
        && i < wide
        && (0..5).contains(&row)
        && i % 4 < 3
        && station_hall::letter(name[(i / 4) as usize])[row as usize] & (1 << (2 - i % 4)) != 0
    {
        return Some([249, 238, 201]);
    }
    Some(s.accent())
}
pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    let Some(s) = Station::named(&source.map.map_name) else {
        return;
    };
    if source.tileset.tileset_id != "train_station" || [source.width, source.height] != s.size() {
        return;
    }
    let time = &source.art_key.time_of_day;
    for sy in row.max(0)..(row + source.height).min(ROWS as i32) {
        for sx in col.max(0)..(col + source.width).min(COLUMNS as i32) {
            let (x, z) = (sx - col, sy - row);
            let b = source_block_at(source, x, z);
            let slot = sy as usize * COLUMNS + sx as usize;
            let tile = &mut tiles[slot];
            let floor =
                station_hall::floor(s, b, (x % 4) as u8, (z % 4) as u8, None).filter(|_| {
                    tileset_collision_tokens(source.tileset, b).is_some_and(|r| {
                        r.get((z % 4 / 2 * 2 + x % 4 / 2) as usize)
                            .is_some_and(|v| v == "FLOOR")
                    })
                });
            let floor = floor.filter(|_| station_hall::floor_allowed_at(s, [x, z]));
            let is_body = body(s, source, x, z);
            if (floor.is_none() && !is_body) || tile.palette == [[0; 3]; 4] {
                continue;
            }
            if floor.is_some() && tile.priority_from_row.is_some() {
                continue;
            }
            let mut colors = [[0; 3]; 64];
            for (i, c) in colors.iter_mut().enumerate() {
                let px = x * 8 + (i % 8) as i32;
                let py = z * 8 + (i / 8) as i32;
                let p = ((sy as usize * 8 + i / 8) * COLUMNS * 8 + sx as usize * 8 + i % 8) * 4;
                *c = if let Some(f) = floor {
                    pigment(
                        if f == Floor::Platform {
                            sign(s, px, py).unwrap_or(s.palette(f)[station_hall::ink(s, f, px, py)])
                        } else {
                            s.palette(f)[station_hall::ink(s, f, px, py)]
                        },
                        time,
                    )
                } else {
                    train_color([data[p], data[p + 1], data[p + 2]])
                };
                data[p..p + 3].copy_from_slice(c);
            }
            cave_pixels::reduce(&colors, tile);
        }
    }
}
