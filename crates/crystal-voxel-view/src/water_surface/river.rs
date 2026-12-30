//! Minnesota currents in source space. The guides only direct water that
//! the live source and shoreline already identify. They never create a bed.

use std::f32::consts::TAU;

use bevy::math::{IVec2, UVec2, Vec2};
use crystal_core::northstar::shiner;
use crystal_render_api::trestles::Span;
use crystal_render_api::winter_scenery::{self, NorthTimber};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::minnesota;

// Downstream brush strokes in metatile centers, following the channel bends
// in planning/minnesota/connections/current-river-grass-v01. The two long
// woods each have six chunks. In particular, treating their Y axis as the
// current sends water backwards through both hairpins.
const UPPER: &[[i16; 2]] = &[
    [0, 21],
    [3, 21],
    [7, 23],
    [16, 23],
    [22, 18],
    [37, 14],
    [43, 15],
    [51, 19],
    [47, 26],
    [41, 28],
    [43, 34],
    [54, 35],
    [57, 43],
    [49, 48],
    [52, 55],
    [48, 59],
    [39, 59],
    [32, 63],
    [13, 62],
    [11, 66],
    [0, 66],
];
const LOWER: &[[i16; 2]] = &[
    [0, 37],
    [6, 36],
    [11, 33],
    [14, 29],
    [24, 28],
    [28, 25],
    [26, 19],
    [32, 16],
    [39, 16],
    [45, 12],
    [50, 14],
    [51, 22],
    [56, 27],
    [54, 44],
    [46, 45],
    [44, 50],
    [46, 58],
    [38, 61],
    [30, 60],
    [28, 55],
    [23, 55],
    [19, 60],
    [19, 68],
];
const CONFLUENCE: &[[i16; 2]] = &[[0, 6], [17, 5], [34, 7], [43, 5], [54, 8], [70, 6], [71, 0]];

fn tangent(point: Vec2, stroke: &[[i16; 2]]) -> Vec2 {
    // A local weighted mean turns continuously at each elbow. A hard closest
    // segment switch would put a visible kink across the whole channel.
    let mut sum = Vec2::ZERO;
    for &[a, b] in stroke.array_windows::<2>() {
        let start = Vec2::from_array(a.map(f32::from));
        let span = Vec2::from_array(b.map(f32::from)) - start;
        let offset = point - start;
        let along = (offset.dot(span) / span.length_squared()).clamp(0., 1.);
        let weight = 1. - (offset - along * span).length_squared() / 16.;
        if weight > 0. {
            sum += span.normalize() * (weight * weight);
        }
    }
    sum.normalize_or_zero()
}

// The ledges and spring basins have their own animated surface. Continue
// their current into the level, narrower tailwater and below each crossing.
// These strokes are in 8px cells, so tangent's four-unit falloff fits a
// two-step channel and cannot span the divide between neighboring rivers.
fn shore_current(map: &str, local: Vec2) -> Vec2 {
    let stroke: &[[i16; 2]] = match map {
        "MnR11C00R00" => &[
            [38, 16],
            [38, 23],
            [42, 29],
            [42, 31],
            [38, 37],
            [38, 55],
            [42, 60],
            [42, 62],
            [50, 62],
            [50, 74],
            [74, 74],
            [74, 82],
            [90, 82],
        ],
        "MnR11C00R01" => &[[42, 28], [42, 54], [58, 54], [58, 58], [90, 58]],
        "MnR11C00R02" if local.y < 34. => {
            &[[36, 0], [38, 8], [38, 22], [42, 22], [42, 30], [90, 30]]
        }
        "MnR11C00R02" => &[[48, 36], [50, 44], [50, 54], [78, 54]],
        "MnR11C00R03" if local.y < 45. => &[
            [42, 0],
            [42, 16],
            [46, 20],
            [46, 30],
            [62, 30],
            [62, 38],
            [90, 38],
        ],
        "MnR11C00R03" => &[[56, 56], [58, 64], [58, 82], [74, 82], [74, 86], [102, 86]],
        _ => return Vec2::ZERO,
    };
    tangent(local, stroke)
}

fn direction(map: &str, local: Vec2) -> Vec2 {
    let p = local * 0.25 - Vec2::splat(0.5);
    match minnesota::chunk(map).unwrap_or(map) {
        "MnR11" => shore_current(map, local),
        "MnDevilsKettle" if (8.0..=20.0).contains(&local.y) => match local.x as i32 {
            16..=23 | 28..=35 => Vec2::Y,
            _ => Vec2::ZERO,
        },
        // The narrow brook exits the level lake under the survey bridge.
        // Keep the broad basin and its fishing holes out of the current.
        "MnLakeItasca" if (42.0..=72.0).contains(&local.y) => tangent(local, &[[46, 44], [46, 71]]),
        family @ ("MnMississippiUpstreamWoods" | "MnMississippiLowerWoods") => {
            // Both woods have 32 × 24 metatile charts, shortened at the foot.
            let origin = match &map.as_bytes()[family.len()..] {
                [b'C', b'0', col @ b'0'..=b'1', b'R', b'0', row @ b'0'..=b'2'] => {
                    Vec2::new(f32::from(*col - b'0') * 32., f32::from(*row - b'0') * 24.)
                }
                _ => return Vec2::ZERO,
            };
            let stroke = if family == "MnMississippiUpstreamWoods" {
                UPPER
            } else {
                LOWER
            };
            tangent(p + origin, stroke)
        }
        "MnMississippiConfluence" => {
            let origin = Vec2::from_array(minnesota::habitat::origin(map));
            tangent(p + origin * 0.25, CONFLUENCE)
        }
        "MnMississippiWinonaMouth" | "MnWinona" if local.x >= 48. => Vec2::Y,
        "MnMinneapolis" if (60.0..=76.0).contains(&local.x) => Vec2::Y,
        "MnStCloud" => tangent(p, &[[0, 9], [21, 9], [22, 12], [22, 18]]),
        "MnStPaul" if p.x >= 35. => tangent(p, &[[38, 34], [38, 27], [40, 26]]),
        "MnStPaul" => tangent(p, &[[0, 25], [15, 26], [36, 26]]),
        _ => match map {
            "MnR05C00R00" => tangent(p, &[[22, -1], [22, 2], [32, 2]]),
            // Pass the narrow eastern mouth, then head west under the
            // iron bridge and turn south into the St. Anthony pool.
            "MnR05C00R01" if local.x >= 104. && local.y >= 68. => {
                tangent(
                    local,
                    &[[106, 74], [120, 74], [125, 79], [125, 85], [118, 90], [118, 96]],
                )
            }
            "MnR05C00R02" => tangent(
                local,
                &[[118, 0], [118, 20], [110, 25], [92, 25], [76, 26], [38, 26], [34, 29], [34, 32]],
            ),
            "MnR03C00R00" if p.y <= 3. => tangent(p, &[[7, -1], [8, 2], [24, 2]]),
            "MnR03C00R00" => tangent(p, &[[11, 23], [11, 12], [16, 8], [16, 2]]),
            _ => Vec2::ZERO,
        },
    }
}

fn chart(frame: &VisualWorldFrame, cell: UVec2) -> (&str, IVec2) {
    match frame.source_region_at(cell.x, cell.y) {
        Some(region) => (&region.map_id, region.origin),
        None => (&frame.map_id, IVec2::ZERO),
    }
}

/// Unit downstream tangent at a point in the active map's 8px cell basis.
/// A zero vector means no authored bulk flow. Callers gate on wet contact.
pub(crate) fn current(frame: &VisualWorldFrame, point: Vec2) -> Vec2 {
    let tile = (point - frame.grid_origin.as_vec2()).floor();
    if !tile.cmpge(Vec2::ZERO).all() || !tile.cmplt(frame.grid_size.as_vec2()).all() {
        return Vec2::ZERO;
    }
    let (map, origin) = chart(frame, tile.as_uvec2());
    direction(map, point - origin.as_vec2())
}

/// The mask is sampled nearest for source identity. Interpolate corner angles
/// at preparation time so the river can turn within a single source cell.
pub(crate) struct CurrentPatch([f32; 4]);

impl CurrentPatch {
    pub(crate) fn for_tile(frame: &VisualWorldFrame, tile: &VisualTile) -> Option<Self> {
        if !frame.map_id.starts_with("Mn") {
            return None;
        }
        let cell = UVec2::new(tile.column, tile.row);
        let (map, origin) = chart(frame, cell);
        let point = (frame.grid_origin + cell.as_ivec2() - origin).as_vec2();
        let first = direction(map, point);
        if first == Vec2::ZERO {
            return None;
        }
        // Unwrap around the same corner at the +/- pi seam.
        let angle = first.to_angle();
        let corner = |delta| {
            let next = direction(map, point + delta);
            if next == Vec2::ZERO {
                angle
            } else {
                angle + first.angle_to(next)
            }
        };
        Some(Self([
            angle,
            corner(Vec2::X),
            corner(Vec2::Y),
            corner(Vec2::ONE),
        ]))
    }

    /// Pool R is 128..254 for 127 headings, 255 for still water. GBA retain
    /// cascade identity, source phase and aeration on every river and fall.
    pub(crate) fn encode(&self, x: u32, y: u32) -> u8 {
        let [nw, ne, sw, se] = self.0;
        let u = (x as f32 + 0.5) / 8.;
        let v = (y as f32 + 0.5) / 8.;
        let top = nw + (ne - nw) * u;
        let bottom = sw + (se - sw) * u;
        let angle = top + (bottom - top) * v;
        128 + ((angle * (127. / TAU)).round() as i32).rem_euclid(127) as u8
    }
}

/// Continue the submerged grid beneath the two-level bridge drawings. Use
/// the actual owning chart and exact bridge courses, never a generic floor
/// glyph. The deck remains dry to the actor and keeps its own atlas UV.
pub(super) fn under_bridge(frame: &VisualWorldFrame, tile: &VisualTile) -> bool {
    if !frame.map_id.starts_with("Mn") {
        return false;
    }
    let s = &tile.source;
    let cell = UVec2::new(tile.column, tile.row);
    let (map, origin) = chart(frame, cell);
    let [x, y] = (frame.grid_origin + cell.as_ivec2() - origin).to_array();
    if x.rem_euclid(4) != i32::from(s.subtile_column) || y.rem_euclid(4) != i32::from(s.subtile_row)
    {
        return false;
    }
    let bank = s.tileset_id.as_ref();
    let block = s.metatile_id;
    match (map, bank, x, y) {
        ("MnR02C00R00", "mn_prairie_kanto" | "kanto", 60..=67, 44..=55) => {
            crystal_render_api::trestles::farm_crossing(x, y, block, s.tile_index)
        }
        ("MnR05C00R01", "mn_outdoor_headwaters_stairs", 108..=123, 80..=83) => {
            matches!(
                winter_scenery::north_timber_source(map, bank, x, y, block, s.tile_index),
                Some(NorthTimber::Pier)
            )
        }
        // The Young Mississippi boardwalk and Voyageurs causeway
        // both extend past the banks. Continue only the wetted bays.
        ("MnR14C00R00", "mn_itasca_thaw", 89..=98, 72..=79)
        | ("MnR20C00R00", "mn_winter_tamarack", 81..=94, 80..=87) => {
            winter_scenery::causeway_native_source(map, bank, x, y, block, s.tile_index)
        }
        // The shorter Red River crossing is divided at the sheet seam.
        // Respect the strip of open river in each mixed bridge drawing.
        ("MnR16C00R00", "mn_prairie_headwaters", 21..=50, 46..=49)
        | ("MnR16C00R00", "mn_prairie_headwaters", 125..=127, 58..=61)
        | ("MnR16C01R00", "mn_prairie_headwaters", 0..=2, 58..=61) => {
            crate::mesh::timber_deck_position(map, IVec2::new(x, y), block, s.tile_index).is_some()
        }
        ("MnR03C00R00", "mn_outdoor_headwaters_stairs", 36..=47, 4..=15)
        | ("MnR05C00R02", "mn_headwaters", 40..=51, 24..=27) => {
            let left = if map == "MnR03C00R00" { 36 } else { 40 };
            block == 0x83 + ((x - left) / 4) as u16
                && s.tile_index == if matches!(x - left, 0 | 11) { 0x4a } else { 6 }
        }
        ("MnMinneapolis", _, 64..=71, 24..=35 | 68..=79 | 108..=119) => {
            let row = if y < 36 {
                y - 24
            } else if y < 80 {
                y - 68
            } else {
                y - 108
            };
            let course = row as usize / 4;
            (bank == "mn_minneapolis_city" && block == 0x9a + course as u16)
                || (matches!(bank, "johto_modern" | "johto" | "kanto")
                    && block == [0x41, 0x06, 0x49][course])
        }
        ("MnStPaul", _, 48..=59 | 108..=119, 104..=107) => {
            let course = (x % 12) as usize / 4;
            (bank == "kanto_glacier_rail" && block == 0x80 + course as u16)
                || (bank == "kanto" && block == [0x1b, 0x31, 0x5f][course])
        }
        ("MnLakeItasca", "mn_headwaters", 44..=47, 50..=53) => {
            block == 0x91 + ((y - 50) / 2) as u16
        }
        ("MnR15C00R00", "mn_shiner_narrows", 76..=91, 50..=61) => {
            let slot = usize::from(s.subtile_row) * 4 + usize::from(s.subtile_column);
            shiner::bridge(block).is_some_and(|drawing| u16::from(drawing[slot]) == s.tile_index)
        }
        _ => Span::on(map, bank).is_some_and(|span| span.matches(x, y, block, s.tile_index)),
    }
}
