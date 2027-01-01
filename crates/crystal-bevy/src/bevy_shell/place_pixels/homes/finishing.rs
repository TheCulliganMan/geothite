//! Retain the fitted kitchens, instruments, workbenches and displays already
//! owned by the room. Finish exposed boards, textiles and ordinary casework.
use crystal_render_api::household;

use super::super::super::timber_rooms::Cache;
use super::super::{CLASSIC_SCROLL_HALO_TILES, COLUMNS, ROWS};
use super::{
    BattleTransitionTile, COPPER, CREAM, HONEY, INK, OAK, ResolvedRenderSource, Room, WALNUT,
    WHEAT, WHITE, blit_room, tileset_collision_tokens,
};

pub(in super::super::super) fn finish_home(
    source: &ResolvedRenderSource<'_>,
    furniture: &Cache,
    [west, north]: [i16; 2],
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    let size = [(source.width / 2) as usize, (source.height / 2) as usize];
    let Some(home) = household::find(&source.map.map_name, size) else {
        return;
    };
    if source.art_key.time_of_day.as_str() == "dark" {
        return;
    }
    let col = source.origin_x - i32::from(west) + i32::from(CLASSIC_SCROLL_HALO_TILES);
    let row = source.origin_y - i32::from(north) + i32::from(CLASSIC_SCROLL_HALO_TILES);
    let [w, h] = size;
    let collision = |x: usize, y: usize| -> Option<&str> {
        let block = *source.map.blocks.get(y / 2 * (w / 2) + x / 2)?;
        tileset_collision_tokens(source.tileset, block)?
            .get(y % 2 * 2 + x % 2)
            .map(String::as_str)
    };
    // The complete rug must still be level floor. A different edition with
    // a moved interaction, table, warp or stair keeps its own artwork.
    let [left, top, across, down] = home.area;
    if !(top..top + down).all(|y| (left..left + across).all(|x| collision(x, y) == Some("FLOOR"))) {
        return;
    }
    let [ink, base, light, cream, accent] = home.palette();
    let width = w * 16;
    let mut room = Room {
        width: width as i32,
        pixels: vec![[0; 3]; width * h * 16],
        cloth: [ink, base, light, cream],
    };
    // Sample the live composited floor. This also keeps any moving tiles,
    // connection edges and independent priority layers in place.
    for sy in row.max(0)..(row + source.height).min(ROWS as i32) {
        for sx in col.max(0)..(col + source.width).min(COLUMNS as i32) {
            for i in 0..8 {
                let start = ((sy as usize * 8 + i) * COLUMNS + sx as usize) * 32;
                let saved = (((sy - row) as usize * 8 + i) * width) + (sx - col) as usize * 8;
                for (dst, px) in room.pixels[saved..saved + 8]
                    .iter_mut()
                    .zip(data[start..start + 32].chunks_exact(4))
                {
                    dst.copy_from_slice(&px[..3]);
                }
            }
        }
    }

    let windows: Vec<_> = (0..w)
        .filter(|&x| collision(x, 0) == Some("WINDOW"))
        .collect();
    let mut cabinet_count = 0;
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (x as i32 * 16, y as i32 * 16);
            let tag = furniture
                .furnishing(source, x as i32 * 2, y as i32 * 2)
                .unwrap_or("");
            let tag = tag
                .strip_prefix("hv_")
                .and_then(|s| s.split_once('_'))
                .map_or(tag, |(name, _)| name);
            match collision(x, y) {
                Some("FLOOR") => {
                    if matches!(
                        tag,
                        "oakBoard"
                            | "oakJoin"
                            | "oakShade"
                            | "oakShadeJoin"
                            | "pine"
                            | "ash"
                            | "lakePlank"
                            | "lakePlankEnd"
                            | "oakEast"
                            | "oakWest"
                            | "winonaMapleA"
                            | "winonaMapleB"
                            | "winonaMapleC"
                            | "winonaMapleD"
                    ) {
                        room.boards(a, b, tag.starts_with("lake") || tag == "pine");
                    }
                    if x == 0 || collision(x - 1, y) != Some("FLOOR") {
                        room.tint(a, b, 2, 16, ink, 3);
                    }
                    if y == 0 || collision(x, y - 1) != Some("FLOOR") {
                        room.tint(a, b, 16, 3, INK, 3);
                        room.tint(a, b + 3, 16, 2, ink, 1);
                    }
                }
                Some("WINDOW") if y == 0 => {
                    for (edge, side) in [(a, 1), (a + 15, -1)] {
                        for j in 0..15 {
                            let len = if j < 4 {
                                4 - j / 2
                            } else if j < 10 {
                                2
                            } else {
                                3
                            };
                            for k in 0..len {
                                room.dot(
                                    edge + k * side,
                                    b + j,
                                    if j == 9 {
                                        accent
                                    } else if k == 1 {
                                        light
                                    } else {
                                        base
                                    },
                                );
                            }
                        }
                    }
                    room.fill(a, b, 16, 1, WALNUT);
                    room.fill(a + 1, b + 1, 14, 1, HONEY);
                    room.fill(a, b + 15, 16, 1, COPPER);
                }
                Some("WALL" | "BOOKSHELF" | "MART_SHELF") if y > 0 => match tag {
                    "sideboard" | "walnutDrawers" if y > 1 && cabinet_count < 2 => {
                        room.cabinet(a, b, 16, 16, false);
                        if cabinet_count == 0 {
                            room.plant(a + 8, b + 7, accent);
                        } else {
                            room.panel(a + 3, b - 1, 10, 6, WALNUT, CREAM);
                            room.fill(a + 5, b + 1, 6, 1, COPPER);
                            room.dot(a + 10, b + 2, base);
                        }
                        cabinet_count += 1;
                    }
                    "mixedBooks" | "books" => {
                        room.cabinet(a, b, 16, 16, true);
                    }
                    "travelChest" => {
                        for i in [3, 11] {
                            room.fill(a + i, b + 3, 2, 9, base);
                            room.fill(a + i, b + 4, 1, 7, light);
                        }
                        room.panel(a + 6, b + 7, 4, 4, ink, accent);
                    }
                    s if s.starts_with("bedSpread") => {
                        room.panel(a + 1, b, 14, 13, ink, base);
                        for i in 0..3 {
                            for j in 0..3 {
                                let c = if (i + j) % 2 == 0 { light } else { base };
                                room.fill(a + 2 + 4 * i, b + 1 + 3 * j, 4, 3, c);
                                room.dot(a + 3 + 4 * i, b + 2 + 3 * j, cream);
                            }
                        }
                        room.fill(a + 2, b + 10, 12, 1, accent);
                        room.fill(a + 2, b + 11, 12, 1, cream);
                    }
                    "lantern" | "displaylamp" if x > 0 && x + 1 < w && y > 1 => {
                        room.lamp(a + 8, b + 13);
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
    home.weave(|x, y, len, color| room.fill(x as i32, y as i32, len as i32, 1, color));

    // Thin bands of window light cross both boards and fabric, ending at
    // the edge of solid furniture. Anchor them to the window, never the camera.
    for window in windows {
        for depth in 0..(h * 16 - 16).min(78) {
            if (20..23).contains(&depth) {
                continue;
            }
            let y = depth + 16;
            let start = window * 16 + depth / 3;
            for dx in 0..16 {
                let x = start + dx;
                if matches!(dx, 7 | 8) || x >= width || collision(x / 16, y / 16) != Some("FLOOR") {
                    continue;
                }
                room.tint(x as i32, y as i32, 1, 1, WHITE, 3 - (depth / 26) as u16);
            }
        }
    }
    blit_room(source, col, row, &room.pixels, data, tiles);
}

impl Room {
    fn boards(&mut self, x: i32, y: i32, pine: bool) {
        let [dark, _, _, _] = self.cloth;
        let seam = if pine { OAK } else { WALNUT };
        for dy in [0, 8] {
            let row = (y + dy) / 8;
            self.tint(x, y + dy, 16, 8, dark, 1);
            self.tint(x, y + dy, 16, 1, seam, 6);
            self.tint(x, y + dy + 1, 16, 1, WHEAT, 4);
            let knot = (x / 16 * 5 + row * 7) % 9;
            self.tint(x + knot, y + dy + 5, 6, 1, seam, 4);
            self.tint(x + knot + 3, y + dy + 6, 4, 1, CREAM, 2);
            if (x / 16 + row) % 2 == 0 {
                self.tint(x + 4 + row % 7, y + dy, 1, 8, seam, 6);
            }
        }
    }
}
