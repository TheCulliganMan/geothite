//! Two outdoor approaches to one staffed passage under the Glacier Line.
//! Preserve the game's indoor warps. Only the scenery and camera continue
//! through the boundary.

use crate::RuntimeMapCatalogSnapshot;

use super::{RENDER_METATILE_WIDTH, RENDER_TILES_PER_RUNTIME_TILE, VIEWPORT_TILES_Y};

pub(super) const TRAIL: &str = "MnR19C00R01";
pub(super) const TOWN: &str = "MnDetroitLakes";

pub(super) fn matches_end(map: &RuntimeMapCatalogSnapshot) -> bool {
    let (sheet, row, blocks, doors): (_, _, _, &[(u16, u16)]) = match map.map_name.as_str() {
        TRAIL if map.attributes.height == 6 => (
            "johto", 4, [[0x0c, 0x0d], [0x08, 0x09]], &[(25, 9), (26, 9)],
        ),
        TOWN => (
            "mn_detroit_lakes_glacier_rail", 0, [[0x93, 0x94], [0x95, 0x96]], &[(25, 3)],
        ),
        _ => return false,
    };
    let width = usize::from(map.attributes.width);
    map.attributes.tileset_name == sheet
        && width >= 14
        && blocks.iter().enumerate().all(|(dy, expected)| {
            let start = (row + dy) * width + 12;
            map.blocks.get(start..start + 2) == Some(expected.as_slice())
        })
        && doors.iter().all(|&xy| {
            map.events.warps.iter().any(|warp| {
                (warp.x, warp.y) == xy && warp.target_map_constant == "MN_R19_DETROIT_GATE"
            })
        })
}

pub(super) fn link<'a>(
    trail: &'a RuntimeMapCatalogSnapshot,
    town: &'a RuntimeMapCatalogSnapshot,
) -> Option<(&'a RuntimeMapCatalogSnapshot, &'a RuntimeMapCatalogSnapshot, i32, i32)> {
    let height = i32::from(trail.attributes.height) * i32::from(RENDER_METATILE_WIDTH);
    (matches_end(trail) && matches_end(town)).then_some((trail, town, 0, height))
}

/// Ease the classic camera ahead by half a step per square on the approach.
/// The ordinary framing returns gradually along the trail and the city street.
pub(super) fn camera_y(
    map: &RuntimeMapCatalogSnapshot,
    player_x: i16,
    player_y: i16,
    normal: i32,
) -> i32 {
    let (y, direction) = match map.map_name.as_str() {
        TRAIL => (8, 1),
        TOWN => (4, -1),
        _ => return normal,
    };
    let x = i32::from(player_x / RENDER_TILES_PER_RUNTIME_TILE);
    let row = i32::from(player_y / RENDER_TILES_PER_RUNTIME_TILE);
    let distance = (x - x.clamp(25, 26)).abs().max((row - y).abs());
    if distance >= 5 || !matches_end(map) {
        return normal;
    }
    let centered = i32::from(player_y) - i32::from(VIEWPORT_TILES_Y) / 2;
    let lead = 5 - distance;
    normal + direction * lead.min(((centered - normal) * direction + 4).max(0))
}
