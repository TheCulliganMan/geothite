//! Waterline on seasonal slip ponds. Keep the small boulders on the
//! outside of each movement square and leave fishing holes to their own art.
use super::lake::{Ripples, WaterMask};
use super::landscape::Light;
use super::northern_floor::{contour, hash};
use super::scenery::Field;
use super::{BattleTransitionTile, Fill, Palette, ResolvedRenderSource, dynamic_ice, world_art_south};

/// The north pond's grey granite and the two boulders on the portage.
/// Use the complete sixteen-glyph cliff record shared with the 3D mesh.
pub(super) fn boulder(
    source: &ResolvedRenderSource<'_>,
    [x, y]: [i32; 2],
    glyph: u8,
    layout: &[u8],
    frame: &mut BattleTransitionTile,
    snow: bool,
) -> bool {
    let map = source.map.map_name.as_str();
    let bank = source.tileset.tileset_id.as_str();
    let field = Field { map: source.map, tileset: source.tileset };
    let (u, v) = (x.rem_euclid(4), y.rem_euclid(4));
    let Some(art) = layout.get(0x280..0x290) else { return false };
    if field.block(x.div_euclid(2), y.div_euclid(2)) != Some(0x28)
        || art[(4 * v + u) as usize] != glyph
        || !art.iter().enumerate().all(|(i, &g)| {
            let p = [x - u + (i % 4) as i32, y - v + (i / 4) as i32];
            crystal_core::northstar::leech_erratic::trail(map, bank, p, 0x28, g.into()).is_some()
        })
    {
        return false;
    }
    let Some(light) = Light::for_time(&source.art_key.time_of_day) else { return false };
    let (shade, face, sun, mirror, tilt) = match (map, y - v) {
        ("MnR17C00R00", _) => ([66, 67, 85], [128, 133, 148], [205, 196, 172], false, 1),
        (_, 20) => ([58, 76, 79], [100, 143, 131], [193, 201, 164], true, 2),
        _ => ([69, 58, 78], [152, 115, 114], [222, 174, 132], false, -2),
    };
    frame.palette = light.illuminate(if snow {
        [[216, 235, 245], shade, [124, 151, 171], [249, 252, 250]]
    } else {
        [[177, 230, 139], shade, face, sun]
    });
    for (i, ink) in frame.indices.iter_mut().enumerate() {
        let a = u * 8 + (i % 8) as i32;
        let a = if mirror { 31 - a } else { a };
        let b = v * 8 + (i / 8) as i32;
        let vein = hash(x - u + a / 2, y - v + b / 2) % 31;
        let ridge = 9 + (a - 13) * tilt / 5 + (a - 16).abs() / 4;
        let foot = 26 - (a - 14).abs() / 3;
        let split = a - 18 + (b - 13) / 3;
        let wall = (a - 15).abs() + (b - 14).abs() / 2;
        *ink = if (a - 24).abs() * 2 + (b - 25).abs() * 3 < 11 {
            if b < 25 && a < 27 { 3 } else if b < 27 { 2 } else { 1 }
        } else if (a - 14).abs() + (b - 25).abs() * 2 < 14 {
            if b > foot || a > 14 { 1 } else { 2 }
        } else if b < 3 + (a - 13).abs() / 3 || b > foot || wall >= 17 {
            if matches!((a, b), (3..=4, 25) | (7, 28) | (19..=20, 30)) { 2 } else { 0 }
        } else if wall >= 16 || b == 3 + (a - 13).abs() / 3 || b == foot {
            1
        } else if b < ridge {
            if (a > 17 && !snow && vein > 4) || vein == 0 { 2 } else { 3 }
        } else if (split == 0 && b < 20) || a > 23 || b > foot - 3 {
            1
        } else if (a == 5 && b < 17) || (split == -1 && b < 16) || vein == 1 {
            3
        } else {
            2
        };
    }
    true
}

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
