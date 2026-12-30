//! Waterline on seasonal slip ponds. Keep the small boulders on the
//! outside of each movement square and leave fishing holes to their own art.
use super::lake::{Ripples, WaterMask};
use super::landscape::Light;
use super::northern_floor::{contour, hash};
use super::scenery::Field;
use super::{BattleTransitionTile, Fill, Palette, ResolvedRenderSource, dynamic_ice, world_art_south};

pub(super) fn edge(
    source: &ResolvedRenderSource<'_>,
    [x, y]: [i32; 2],
    frame: &mut BattleTransitionTile,
    frozen: bool,
    snow: bool,
    water: Palette,
    ice: Palette,
) -> Option<Fill<'static>> {
    let field = Field { map: source.map, tileset: source.tileset };
    let (cx, cy) = (x.div_euclid(2), y.div_euclid(2));
    if field.cell(cx, cy) != Some("ICE") {
        return None;
    }
    let land = |dx, dy| !matches!(
        field.cell(cx + dx, cy + dy),
        None | Some("ICE" | "ICE_23" | "ICE_2B" | "WATER" | "WATER_21" | "BUOY")
    );
    let dx = if x.rem_euclid(2) == 0 { -1 } else { 1 };
    let dy = if y.rem_euclid(2) == 0 { -1 } else { 1 };
    let (side, end, diagonal) = (land(dx, 0), land(0, dy), land(dx, dy));
    if !(side || end || diagonal) {
        return None;
    }
    let light = Light::for_time(&source.art_key.time_of_day)?;
    let [left, top] = world_art_south::chart_origin(&source.map.map_name);
    let origin = [x + left, y + top];
    let mut wet = 0_u64;
    frame.palette = if frozen {
        ice
    } else if snow {
        light.illuminate([[220, 237, 242], [138, 171, 190], [85, 114, 145], [59, 112, 149]])
    } else {
        light.illuminate([[141, 188, 87], [194, 181, 135], [113, 119, 105], [69, 110, 115]])
    };
    for (i, ink) in frame.indices.iter_mut().enumerate() {
        let (u, v) = ((i % 8) as i32, (i / 8) as i32);
        let (a, b) = (if dx < 0 { u } else { 7 - u }, if dy < 0 { v } else { 7 - v });
        let (px, py) = (origin[0] * 8 + u, origin[1] * 8 + v);
        let broad = contour(px, py, 18, 15, 31);
        let veins = contour(px + py / 3, py, 6, 5, 4);
        let speck = hash(px, py) % 23;
        // Count in half pixels. Ease a projecting corner into the water
        // and build a longer fan of sand in the two-sided inlets.
        let d = match (side, end) {
            (true, true) => (a.min(b) * 2).min(a + b - 3),
            (true, false) => a * 2,
            (false, true) => b * 2,
            (false, false) => (a + b) * 2 + 2,
        };
        let depth = d - ((broad + veins * 2) / 111) as i32;
        *ink = if frozen {
            match depth {
                ..=-2 => 1,
                -1..=0 => 2,
                1 if speck < 11 => 3,
                _ => dynamic_ice::ink(px, py),
            }
        } else if depth >= 2 {
            wet |= 1_u64 << i;
            if depth <= 3 && speck < 17 { 1 } else { 2 }
        } else if depth >= 0 {
            if speck < 3 { 1 } else { 3 }
        } else if veins > 128 || speck == 0 {
            if depth < -2 && speck >= 6 { 1 } else { 2 }
        } else if depth < -2 {
            0
        } else {
            1
        };
    }
    Some(if frozen {
        Fill::Tile
    } else {
        Fill::Lake(Ripples::at(origin), WaterMask::shoreline(wet, water))
    })
}
