//! Carry the walkway through the openings in a sign. Its own metatile
//! supplies the material, including seasonal paving and time-of-day light.

use super::{BattleTransitionTile, Field, Point, TilesetArt, W, Window, building_pixels};

fn quadrant(layout: &[u8], [x, y]: Point) -> [u8; 4] {
    let start = ((y & 1) * 8 + (x & 1) * 2) as usize;
    [0, 1, 4, 5].map(|i| layout[start + i])
}

fn walkway(bank: &str, glyphs: [u8; 4]) -> bool {
    match bank {
        "mn_river_park" => matches!(glyphs, [0, 0x16, 6, 0] | [2, 2, 2, 2]),
        "mn_prairie_kanto" | "mn_shiner_narrows" | "kanto_glacier_rail" => glyphs == [0x39; 4],
        "mn_ely_snow" => glyphs == [0x39; 4],
        "mn_headwaters_thaw" | "mn_iron_descent_thaw" | "mn_tamarack_thaw" => glyphs == [0xec; 4],
        "mn_itasca_thaw" => glyphs == [0xf0; 4],
        "mn_winter_border_pines_south" => glyphs == [0x41; 4],
        _ => glyphs == [6; 4],
    }
}

pub(super) fn paint(
    field: &Field<'_>,
    window: Window,
    atlas: &TilesetArt,
    viewport: &[BattleTransitionTile],
    buildings: &building_pixels::Cache,
    data: &mut [u8],
) {
    // Sample before drawing any plants or actors. A pavement tile must be
    // ordinary, unobstructed floor in the very same four-square drawing.
    let slot = |x, y| {
        let pixel = window.offset(x, y)? / 4;
        let i = pixel / W as usize / 8 * (W as usize / 8) + pixel % W as usize / 8;
        let tile = viewport.get(i)?;
        (!buildings.covers(i) && tile.priority_from_row.is_none()).then_some(tile)
    };
    for event in &field.map.events.bg_events {
        let (x, y) = (i32::from(event.x), i32::from(event.y));
        if !window.sees([x * 16, y * 16], 16, 16) || field.cell(x, y) != Some("WALL") {
            continue;
        }
        let Some(block) = field.block(x, y) else { continue };
        let start = usize::from(block) * 16;
        let Some(layout) = atlas.metatile_layout.get(start..start + 16) else { continue };
        if !matches!(
            quadrant(layout, [x, y]),
            [0x4e, 0x4f, 0x5e, 0x5f] | [0x46, 0x47, 0x56, 0x57]
                | [0xf6, 0xf7, 0xf8, 0xf9] | [0x45, 0x46, 0x55, 0x56]
        ) {
            continue;
        }

        // Prefer the same row so horizontal courses of brick line up.
        let Some([sx, sy]) = [[x ^ 1, y], [x, y ^ 1], [x ^ 1, y ^ 1]].into_iter().find(|&[u, v]| {
            field.cell(u, v) == Some("FLOOR")
                && walkway(&field.tileset.tileset_id, quadrant(layout, [u, v]))
                && [0, 8].into_iter().all(|dy| {
                    [0, 8].into_iter().all(|dx| slot(u * 16 + dx, v * 16 + dy).is_some())
                })
        }) else { continue };

        for dy in 0..16 {
            for dx in 0..16 {
                let (u, v) = (x * 16 + dx, y * 16 + dy);
                let Some(tile) = slot(u, v) else { continue };
                let index = ((dy % 8) * 8 + dx % 8) as usize;
                if tile.indices[index] != 0 {
                    continue;
                }
                let Some(dst) = window.offset(u, v) else { continue };
                // A dedicated street or shoreline artist may already have
                // composited a more detailed surface behind this board.
                if data[dst..dst + 3] != tile.palette[0] {
                    continue;
                }
                let Some(src) = window.offset(sx * 16 + dx, sy * 16 + dy) else { continue };
                data.copy_within(src..src + 3, dst);
                if dy >= 13 && (dx - 8).abs() + (dy - 14).abs() * 2 <= 7 {
                    window.paint(data, u, v, 0x382c40, if dy == 14 { 59 } else { 32 });
                }
            }
        }
    }
}
