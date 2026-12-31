//! Route-specific mineral, strata and harvest ink on the existing native map.
//! This deliberately never edits a tile ID, permission, event, or saved block.
//! World coordinates are section-stable, so the border does not flicker when
//! the camera enters a neighboring map or an atlas requests a partial render.
mod stone;
pub(super) mod ely;
pub(super) fn stair_palette(map: &str, snow: bool, time: &str) -> Option<[[u8; 3]; 4]> {
    Some(stone::stair_palette(stone::material(map)?, snow, time))
}
pub(super) fn landing_pixel(
    map: &str,
    snow: bool,
    time: &str,
    top: bool,
    old: [u8; 3],
    x: i32,
    y: i32,
) -> Option<[u8; 3]> {
    let (ox, oy) = section_offset(map);
    Some(stone::landing_pixel(
        stone::material(map)?,
        snow,
        time,
        top,
        old,
        ox + x,
        oy + y,
    ))
}
use super::{
    BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels,
    resolved_render_source_at, source_block_at, tileset_collision_tokens,
};

/// Low talus Aprons. These are exact observed dry ledge toes, not generated
/// objects or a blanket scatter. All were clear of native actor/warp/event
/// positions in 2603, and are checked again at render time.
const SCRAPS: &[(&str, u16, u16, usize)] = &[
    ("MnR09C00R00", 13, 19, 0),
    ("MnR09C00R00", 13, 23, 1),
    ("MnR09C00R00", 57, 23, 2),
    ("MnR09C00R01", 41, 7, 1),
    ("MnR09C01R01", 13, 9, 2),
    ("MnR10C00R00", 7, 17, 0),
    ("MnR10C00R00", 7, 21, 2),
    ("MnR10C00R00", 21, 25, 1),
    ("MnR10C00R00", 21, 29, 2),
    ("MnR10C00R00", 41, 25, 0),
    ("MnR10C00R00", 41, 31, 1),
    ("MnR10C00R00", 61, 17, 2),
    ("MnR10C00R00", 61, 23, 0),
    ("MnR11C00R02", 13, 5, 0),
    ("MnR11C00R02", 19, 21, 1),
    ("MnR12C00R00", 35, 15, 2),
    ("MnR13C00R00", 35, 9, 0),
    ("MnR13C00R00", 35, 13, 1),
    ("MnR13C00R01", 5, 5, 2),
    ("MnR13C00R01", 5, 23, 0),
    ("MnR13C00R01", 27, 25, 1),
    ("MnR13C00R01", 27, 31, 2),
    ("MnR13C00R01", 51, 31, 0),
    ("MnR13C00R01", 31, 37, 1),
    ("MnR19C00R00", 7, 31, 0),
    ("MnR19C00R00", 7, 35, 2),
    ("MnR20C00R00", 61, 23, 1),
];
fn scraps(source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> Option<usize> {
    let (x, y) = (u16::try_from(x / 2).ok()?, u16::try_from(y / 2).ok()?);
    let (_, _, _, variant) = SCRAPS
        .iter()
        .find(|(map, a, b, _)| *map == source.map.map_name && x == *a && y == *b)?;
    let near = |a: u16, b: u16| a == x && b == y;
    if source.map.objects.iter().any(|e| near(e.x, e.y))
        || source.map.events.warps.iter().any(|e| near(e.x, e.y))
        || source.map.events.bg_events.iter().any(|e| near(e.x, e.y))
        || source
            .map
            .events
            .coord_events
            .iter()
            .any(|e| near(e.x, e.y))
    {
        return None;
    }
    Some(*variant)
}

fn section_offset(name: &str) -> (i32, i32) {
    // All selected numbered route chunks start at the numbered 32x24 native
    // section grid. This is independent of which map owns the current view.
    let bytes = name.as_bytes();
    let dec = |i: usize| {
        if bytes.get(i).is_some_and(u8::is_ascii_digit)
            && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)
        {
            i32::from(bytes[i] - b'0') * 10 + i32::from(bytes[i + 1] - b'0')
        } else {
            0
        }
    };
    (dec(6) * 32 * 32, dec(9) * 24 * 32)
}

pub(super) fn paint(
    sources: &[ResolvedRenderSource<'_>],
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    west: i32,
    north: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
    snow: bool,
    frozen: bool,
) {
    let name = source.map.map_name.as_str();
    let bank = source.tileset.tileset_id.as_str();
    let material = stone::material(name);
    let field = name.starts_with("MnR16C") && bank == "mn_prairie_headwaters";
    if material.is_none() && !field {
        return;
    }
    if !matches!(
        source.map.attributes.environment.as_deref(),
        Some("ROUTE" | "FOREST" | "WATER")
    ) {
        return;
    }
    let time = source.art_key.time_of_day.as_str();
    if time == "dark" {
        return;
    }
    let (ox, oy) = section_offset(name);
    for y in (-row).max(0)..source.height.min(ROWS as i32 - row) {
        for x in (-col).max(0)..source.width.min(COLUMNS as i32 - col) {
            let (sx, sy) = (col + x, row + y);
            let (owner, _, _) = resolved_render_source_at(sources, west + sx, north + sy);
            if !std::ptr::eq(owner, source) {
                continue;
            }
            let block = source_block_at(source, x, y);
            let shape = material.and_then(|m| stone::shape(bank, block).map(|s| (m, s)));
            let q = ((y.rem_euclid(4) / 2) * 2 + x.rem_euclid(4) / 2) as usize;
            let role = tileset_collision_tokens(source.tileset, block)
                .and_then(|c| c.get(q))
                .map(String::as_str);
            // Preserve water, stairs, warps, grass, trees and the original
            // ledge geometry. A cliff top may be walkable; its real silhouette
            // remains native wherever the terrain carries a cliff/edge role.
            let rock = shape.filter(|_| {
                matches!(
                    role,
                    Some("FLOOR" | "WALL" | "UP_WALL" | "DOWN_WALL" | "LEFT_WALL" | "RIGHT_WALL")
                )
            });
            let spring = name == "MnR13C00R00"
                && bank == "mn_outdoor_winter_stairs"
                && block == 0x85
                && role == Some("ICE")
                && (92..96).contains(&x)
                && (16..32).contains(&y)
                && (4..8).all(|r| source_block_at(source, 92, r * 4) == 0x85)
                && source_block_at(source, 92, 12) == 0x70
                && source_block_at(source, 92, 32) == 0x83
                && !(frozen && x / 2 == 47 && y / 2 == 11); // native fishing aperture
            let stubble = field && block == 0x83 && role == Some("FLOOR");
            let apron = material.and_then(|m| {
                if role == Some("FLOOR") && rock.is_none() {
                    scraps(source, x, y).map(|v| (m, v))
                } else {
                    None
                }
            });
            if rock.is_none() && apron.is_none() && !stubble && !spring {
                continue;
            }
            let slot = sy as usize * COLUMNS + sx as usize;
            let Some(tile) = tiles.get_mut(slot) else {
                continue;
            };
            // A retained priority tile must retain its native art. Never
            // repaint a face that's independently composited above an actor.
            if tile.priority_from_row.is_some() || tile.palette == [[0; 3]; 4] {
                continue;
            }
            // The native south painter has authenticated the complete winter
            // stubble metatile and its floor role. Do not overwrite that exact
            // four-ink result with the old vertical grid; clear seasons and
            // unsupported/custom source recipes keep the original painter.
            if stubble
                && snow
                && super::super::minnesota_field_ink::red_river_winter_palette(time)
                    == Some(tile.palette)
            {
                continue;
            }
            let mut colors = [[0; 3]; 64];
            let mut changed = false;
            for dy in 0..8_usize {
                let start = ((sy as usize * 8 + dy) * COLUMNS * 8 + sx as usize * 8) * 4;
                let Some(pixels) = data.get_mut(start..start + 32) else {
                    continue;
                };
                for (dx, pixel) in pixels.chunks_exact_mut(4).enumerate() {
                    let old = [pixel[0], pixel[1], pixel[2]];
                    let (wx, wy) = (ox + x * 8 + dx as i32, oy + y * 8 + dy as i32);
                    let new = if pixel[3] == 0 {
                        old
                    } else if spring {
                        stone::spring_rim(
                            frozen,
                            old,
                            time,
                            x * 8 + dx as i32 - 736,
                            y * 8 + dy as i32 - 128,
                        )
                    } else if let Some((m, s)) = rock {
                        stone::pixel(m, s, snow, old, time, wx, wy)
                    } else if let Some((m, v)) = apron {
                        stone::chips(m, v, snow, old, time, wx, wy)
                    } else {
                        stone::stubble(old, snow, time, wx, wy)
                    };
                    changed |= new != old;
                    pixel[..3].copy_from_slice(&new);
                    colors[dy * 8 + dx] = new;
                }
            }
            if changed {
                cave_pixels::reduce(&colors, tile);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::stone::{self, Shape, Stone};
    #[test]
    fn regional_ink_respects_native_families_and_geology() {
        assert_eq!(
            stone::shape("mn_iron_descent_thaw", 0x9f),
            Some(Shape::Flat)
        );
        assert_eq!(stone::shape("mn_iron_descent_thaw", 0xa6), None); // stair
        assert_eq!(stone::shape("mn_winter_iron_range", 0x8f), None); // cave
        assert_eq!(stone::shape("mn_north_shore", 0x80), None); // waterfall
        assert_eq!(stone::shape("mn_winter_gunflint", 0x4d), None); // grass edge
        assert_eq!(stone::shape("mn_tamarack_thaw", 0xa9), None); // cave
        assert_eq!(stone::material("MnDuluth"), None);
        let px = [222, 165, 82];
        let sample = |m, s, time| stone::pixel(m, Shape::Flat, s, px, time, 31, 18);
        assert_ne!(
            sample(Stone::Iron, false, "day"),
            sample(Stone::Basalt, false, "day")
        );
        assert_ne!(
            sample(Stone::Iron, false, "day"),
            sample(Stone::Iron, true, "day")
        );
        assert!(sample(Stone::Iron, true, "nite")[0] < sample(Stone::Iron, true, "day")[0]);
        assert_eq!(
            stone::pixel(
                Stone::Iron,
                Shape::Flat,
                false,
                [24, 80, 154],
                "day",
                25,
                10
            ),
            [24, 80, 154]
        );
        assert_eq!(
            stone::pixel(Stone::Iron, Shape::Flat, false, [24, 80, 20], "day", 25, 10),
            [24, 80, 20]
        );
    }
    #[test]
    fn section_offsets_are_camera_independent() {
        assert_eq!(super::section_offset("MnR11C00R03"), (0, 2304));
        assert_eq!(super::section_offset("MnR10C01R00"), (1024, 0));
    }
}
