//! Worn compact sand and fine native gravel on the actual uncovered regional
//! trail glyph. Keep every movement quadrant, encounter, stair, shoreline,
//! bridge, animated slot and priority mask. The verge bends a pixel or two
//! only into the exact native neighbouring meadow pigment.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, Palette, ResolvedRenderSource,
    landscape::Light,
    northern_floor::{contour, hash},
    world_art_south::chart_origin,
};
const DAY: Palette = [
    [255, 247, 206],
    [231, 214, 173],
    [148, 123, 107],
    [74, 57, 66],
];
const CEDAR_DAY: Palette = [
    [255, 247, 206],
    [214, 189, 148],
    [148, 123, 107],
    [74, 57, 66],
];
const NIGHT: Palette = [
    [165, 156, 214],
    [123, 115, 173],
    [82, 74, 132],
    [33, 33, 66],
];
const MORN: Palette = [
    [255, 239, 198],
    [239, 206, 165],
    [156, 115, 99],
    [82, 49, 57],
];
#[derive(Clone, Copy)]
pub(super) enum Region {
    Iron,
    Shore,
    Harbor,
    Hillside,
    RailTown,
    LakeTown,
    Fair,
    Woodland,
    Portage,
    Border,
}
impl Region {
    pub(super) fn for_map(map: &str) -> Self {
        match map {
            "MnGrandMarais" => return Self::Harbor,
            "MnDuluth" => return Self::Hillside,
            "MnBrainerd" => return Self::RailTown,
            "MnDetroitLakes" => return Self::LakeTown,
            "MnStateFairgrounds" => return Self::Fair,
            _ => {}
        }
        match map.get(..5).unwrap_or(map) {
            "MnR09" | "MnR10" => Self::Iron,
            "MnR11" => Self::Shore,
            "MnR20" => Self::Border,
            "MnR12" | "MnR13" => Self::Portage,
            _ if map.starts_with("MnBoundary")
                || map == "MnPreservePineEntry"
                || map == "MnLeechLake" =>
            {
                Self::Portage
            }
            _ => Self::Woodland,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Sand(u8),
    Meadow(u8),
    Other,
}
fn authored_sand(tile: &BattleTransitionTile) -> bool {
    tile.priority_from_row.is_none()
        && tile.indices.iter().filter(|&&i| i == 0).count() == 58
        && tile.indices.iter().filter(|&&i| i == 1).count() == 6
}
// Thaw banks copied the compact trail donor to private addresses. Require
// exact raw six-fleck positions, bank AND route before recognizing these.
const ALIAS_SOURCE: &[u8; 64] = b"0000000001000001000010000000000010000000000000010000000001000000";
fn exact_alias(tile: &BattleTransitionTile) -> bool {
    tile.priority_from_row.is_none()
        && tile
            .indices
            .iter()
            .zip(ALIAS_SOURCE)
            .all(|(&v, &n)| v == n - b'0')
}
fn trail_alias(map: &str, bank: &str) -> Option<u8> {
    if matches!(map, "MnEly" | "MnSoudan") && bank == "mn_ely_snow" {
        return Some(0x39);
    }
    if map == "MnMaraisCedarApproach" && bank == "mn_mothlight_exterior" {
        return Some(1);
    }
    match (map.get(..5)?, bank) {
        ("MnR08", "mn_headwaters_thaw")
        | ("MnR10", "mn_iron_descent_thaw")
        | ("MnR20", "mn_tamarack_thaw") => Some(0xec),
        ("MnR14", "mn_itasca_thaw") => Some(0xf0),
        ("MnR17", "mn_winter_border_pines_south") => Some(0x41),
        _ => None,
    }
}
fn supported(map: &str, bank: &str) -> bool {
    if matches!(map, "MnDuluth" | "MnBrainerd" | "MnDetroitLakes") {
        return matches!(
            (map, bank),
            ("MnDuluth", "mn_duluth_expanded")
                | ("MnBrainerd", "mn_outdoor_johto_stairs")
                | ("MnDetroitLakes", "mn_detroit_lakes_glacier_rail")
        );
    }
    if bank == "mn_state_fair_native" || map == "MnStateFairgrounds" {
        return (map, bank) == ("MnStateFairgrounds", "mn_state_fair_native");
    }
    if bank == "mn_marais_shore" {
        return map == "MnGrandMarais";
    }
    // These are the living regional outdoors with Johto compact-sand address.
    // The previous region-specific Art owns southern maps and other specialized
    // fields; its successful draw has priority over this additional source.
    (map.starts_with("MnR")
        || map.starts_with("MnBoundary")
        || map.starts_with("MnMississippi")
        || matches!(
            map,
            "MnPreservePineEntry"
                | "MnTallTaleTrail"
                | "MnBlueClayHollow"
                | "MnCedarHollow"
                | "MnLayeredFen"
                | "MnWillowInlet"
                | "MnLeechLake"
                | "MnDetroitLakesApproach"
                | "MnMilleLacs"
                | "MnMaraisCedarApproach"
                | "MnElyShorePass"
                | "MnEly"
                | "MnSoudan"
        ))
        && matches!(
            bank,
            "johto"
                | "mn_outdoor_johto_stairs"
                | "mn_outdoor_headwaters_stairs"
                | "mn_headwaters"
                | "mn_north_shore"
                | "mn_boundary_safari"
                | "mn_r18_shore"
                | "mn_winter_iron_range"
                | "mn_iron_descent_thaw"
                | "mn_winter_iron_descent"
                | "mn_itasca_thaw"
                | "mn_winter_itasca_trail"
                | "mn_winter_tamarack"
                | "mn_tamarack_thaw"
                | "mn_winter_border_pines"
                | "mn_winter_border_pines_south"
                | "mn_winter_headwaters"
                | "mn_winter_headwaters_stairs"
                | "mn_headwaters_thaw"
                | "mn_winter_gunflint"
                | "mn_winter_north_shore"
                | "mn_outdoor_winter_stairs"
                | "mn_mothlight_exterior"
                | "mn_ely_snow"
        )
}
fn trail_palette(p: Palette, light: Light) -> bool {
    p == DAY || p == NIGHT || p == MORN || p == light.illuminate(DAY)
}

/// True for a full, unmarked walking square of native sand. Mixed edges
/// retain their own grass, stone, steps or bridge approach.
pub(super) fn crossing(
    map: &str,
    bank: &str,
    glyphs: [u8; 4],
    native: &[BattleTransitionTile],
) -> bool {
    let glyph = glyphs[0];
    if glyphs != [glyph; 4] || !supported(map, bank) {
        return false;
    }
    native.get(usize::from(glyph)).is_some_and(|tile| {
        (glyph == 6 && authored_sand(tile))
            || (trail_alias(map, bank) == Some(glyph) && exact_alias(tile))
    })
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    width: i32,
    height: i32,
    cells: Vec<[Cell; 16]>,
    meadows: Vec<Option<[u8; 3]>>,
    chart: [i32; 2],
    light: Light,
    region: Region,
    cedar: bool,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &[u8],
        native: &[BattleTransitionTile],
        colored: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        let map = source.map.map_name.as_str();
        let bank = source.tileset.tileset_id.as_str();
        if ground != Ground::Green
            || !supported(map, bank)
            || (map == "MnStateFairgrounds"
                && (source.map.attributes.width, source.map.attributes.height) != (48, 36))
            || !(matches!(
                source.map.attributes.environment.as_deref(),
                Some("ROUTE" | "FOREST")
            ) || source.map.attributes.environment.as_deref() == Some("TOWN")
                && matches!(
                    map,
                    "MnBoundaryWaters"
                        | "MnLeechLake"
                        | "MnEly"
                        | "MnSoudan"
                        | "MnGrandMarais"
                        | "MnDuluth"
                        | "MnBrainerd"
                        | "MnDetroitLakes"
                        | "MnStateFairgrounds"
                ))
        {
            return None;
        }
        let base = native.get(6).is_some_and(|t| {
            if matches!(
                map,
                "MnGrandMarais"
                    | "MnDuluth"
                    | "MnBrainerd"
                    | "MnDetroitLakes"
                    | "MnStateFairgrounds"
            ) {
                exact_alias(t)
            } else {
                authored_sand(t)
            }
        });
        let alias =
            trail_alias(map, bank).filter(|&g| native.get(usize::from(g)).is_some_and(exact_alias));
        let is_sand = |g| (g == 6 && base) || alias == Some(g);
        if !base && alias.is_none() {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let mut meadows = vec![None; colored.len()];
        let winter_meadow = layout
            .chunks_exact(16)
            .any(|c| c == super::northern_floor::MEADOW);
        for id in [5usize, 0xe0, 0xe1, 0xe2, 0x2c] {
            // Existing weather-adjusted palette. Sample actual exposed lawn ink, not
            // an invented green or indiscriminate terrain-slot color.
            let Some(original) = native.get(id) else {
                continue;
            };
            let mut original_inks = [0u8; 4];
            for &i in &original.indices {
                original_inks[usize::from(i)] += 1;
            }
            if id == 5 && !matches!(original_inks, [37, 24, 3, 0] | [30, 30, 4, 0])
                || id == 0x2c
                    && !(matches!(map, "MnEly" | "MnSoudan")
                        && bank == "mn_ely_snow"
                        && super::regional_meadows::ely_lawn(original))
                || !matches!(id, 5 | 0x2c) && !winter_meadow
            {
                continue;
            }
            if let Some(t) = colored.get(id) {
                let mut count = [0u8; 4];
                for &ink in &t.indices {
                    count[usize::from(ink)] += 1;
                }
                if t.priority_from_row.is_none() {
                    let c = t.palette[count
                        .iter()
                        .enumerate()
                        .max_by_key(|&(i, n)| (*n, std::cmp::Reverse(i)))
                        .map(|(i, _)| i)?];
                    meadows[id] = Some(c);
                }
            }
        }
        let cells = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(block, glyphs)| {
                let roles = tileset_collision_tokens(source.tileset, block as u16);
                std::array::from_fn(|i| {
                    let (x, y) = (i % 4, i / 4);
                    let q = y / 2 * 2 + x / 2;
                    let a = (y / 2 * 2) * 4 + x / 2 * 2;
                    if roles.and_then(|r| r.get(q)).map(String::as_str) != Some("FLOOR")
                        || ![a, a + 1, a + 4, a + 5].into_iter().all(|n| {
                            is_sand(glyphs[n])
                                || meadows
                                    .get(usize::from(glyphs[n]))
                                    .is_some_and(Option::is_some)
                        })
                    {
                        return Cell::Other;
                    }
                    match glyphs[i] {
                        g if is_sand(g) => Cell::Sand(g),
                        g @ (5 | 0xe0..=0xe2 | 0x2c)
                            if meadows.get(usize::from(g)).is_some_and(Option::is_some) =>
                        {
                            Cell::Meadow(g)
                        }
                        _ => Cell::Other,
                    }
                })
            })
            .collect::<Vec<_>>();
        if cells
            .iter()
            .all(|c| !c.iter().any(|v| matches!(v, Cell::Sand(_))))
        {
            return None;
        }
        Some(Self {
            blocks: &source.map.blocks,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            cells,
            meadows,
            chart: chart_origin(map),
            light,
            region: if map == "MnMaraisCedarApproach" {
                Region::Shore
            } else {
                Region::for_map(map)
            },
            cedar: map == "MnMaraisCedarApproach",
        })
    }
    fn cell(&self, x: i32, y: i32) -> Option<Cell> {
        let (a, b) = (x.div_euclid(4), y.div_euclid(4));
        if a < 0 || b < 0 || a >= self.width || b >= self.height {
            return None;
        }
        let id = *self.blocks.get((b * self.width + a) as usize)?;
        self.cells
            .get(usize::from(id))
            .map(|cells| cells[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize])
    }
    pub(super) fn draw(
        &self,
        position: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let [x, y] = position;
        let fair_reserved = matches!(self.region, Region::Fair) && {
            let (a, b) = (x.div_euclid(2), y.div_euclid(2));
            crystal_render_api::fair_surface::paving(a, b, block).is_some()
                || crystal_render_api::fair_surface::preserve_special(a, b)
                || crystal_render_api::fair_surface::queue(a, b).is_some()
        };
        if fair_reserved
            || (matches!(self.region, Region::Hillside)
                && super::super::place_pixels::duluth_path_reserved(x, y))
            || tile.priority_from_row.is_some()
            || self.cell(x, y) != Some(Cell::Sand(glyph))
            || !(trail_palette(tile.palette, self.light)
                || self.cedar
                    && (tile.palette[..2] == CEDAR_DAY[..2]
                        || tile.palette[..2] == NIGHT[..2]
                        || tile.palette[..2] == self.light.illuminate(CEDAR_DAY)[..2]))
        {
            return false;
        }
        let (a, b) = (x.div_euclid(4), y.div_euclid(4));
        if self.blocks.get((b * self.width + a) as usize) != Some(&block) {
            return false;
        }
        if self.cedar {
            // Keep the actual weathered pale local sand, rather than importing
            // the brighter route-wide day trail palette into the manor clearing.
            tile.palette = match self.light {
                Light::Day => CEDAR_DAY,
                Light::Night => NIGHT,
                _ => self.light.illuminate(CEDAR_DAY),
            };
        }
        let neighbours =
            [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)].map(|(u, v)| match self.cell(u, v) {
                Some(Cell::Meadow(i)) => self.meadows.get(usize::from(i)).copied().flatten(),
                _ => None,
            });
        let grass = neighbours.iter().flatten().next().copied();
        if let Some(grass) = grass {
            tile.palette[3] = grass;
        }
        let (sx, sy) = ((x + self.chart[0]) * 8, (y + self.chart[1]) * 8);
        for (i, ink) in tile.indices.iter_mut().enumerate() {
            let (u, v) = ((i % 8) as i32, (i / 8) as i32);
            let (wx, wy) = (sx + u, sy + v);
            let nearest = [v, 7 - u, 7 - v, u]
                .into_iter()
                .zip(neighbours)
                .enumerate()
                .filter_map(|(side, (d, c))| (c.is_some() && c == grass).then_some((d, side)))
                .min_by_key(|v| v.0);
            if let Some((d, side)) = nearest {
                let along = if side % 2 == 0 { wx } else { wy };
                let profile = contour(along, side as i32 * 17, 19, 23, 47);
                let verge = if profile > 188 {
                    2
                } else if profile > 113 {
                    1
                } else {
                    0
                };
                if d < verge {
                    *ink = 3;
                    continue;
                }
                if d < verge + 3
                    && hash(wx.div_euclid(2), wy.div_euclid(2)) % 7 < (verge + 3 - d).min(4) as u32
                {
                    *ink = 1;
                    continue;
                }
            }
            *ink = gravel(self.region, wx, wy);
        }
        true
    }
}
/// Region-specific tiny grain forms on the same actual compact sand. Narrow
/// irregular silt beds follow a larger continuous field; occasional paired
/// slate/mineral chips and needles are modeled as one or two native pixels,
/// never a tiled gravel mat or fake obstacle.
pub(super) fn gravel(region: Region, wx: i32, wy: i32) -> u8 {
    let (seed, wide, tall, grain_threshold, chip) = match region {
        Region::Iron => (117, 36, 21, 161, 9),
        Region::Shore => (271, 55, 29, 168, 11),
        Region::Harbor => (953, 67, 23, 143, 8),
        Region::Hillside => (163, 39, 67, 148, 7),
        Region::RailTown => (411, 60, 23, 159, 10),
        Region::LakeTown => (1081, 76, 37, 175, 14),
        Region::Fair => (701, 86, 27, 157, 15),
        Region::Woodland => (321, 45, 33, 177, 17),
        Region::Portage => (539, 38, 47, 161, 19),
        Region::Border => (691, 48, 19, 165, 15),
    };
    let band = contour(wx, wy, wide, tall, seed);
    let n = hash(wx.div_euclid(2), wy.div_euclid(2));
    if band > grain_threshold && n % 13 < 3 {
        return 1;
    }
    let (px, py) = (wx.div_euclid(11), wy.div_euclid(9));
    let p = hash(px + seed, py - seed);
    let u = wx.rem_euclid(11) - 3 - (p % 5) as i32;
    let v = wy.rem_euclid(9) - 2 - ((p >> 8) % 5) as i32;
    // Small rounded Superior beach pebbles collect in the same wind-
    // pressed sediment as the steps leading down to the boardwalk. Keep
    // each stone only 1-2 pixels and never stamp a periodic cobblestone grid.
    if matches!(region, Region::Harbor) && band > 151 && p % 7 <= 1 {
        if u == 0 && v == 0 {
            return 2;
        }
        if (u == 1 && v == 0) || (u == 0 && v == -1) {
            return 1;
        }
    }
    // Open inland streets take their material cues from their geography:
    // angular gray ore chips, packed railway gravel, and washed lake sand.
    if matches!(region, Region::Hillside) && band > 155 && p % 6 <= 1 {
        if u == 0 && v == 0 {
            return 2;
        }
        if (u == 1 && v == 0) || (u == 0 && v == -1) || (u == -1 && v == 0) {
            return 1;
        }
    } else if matches!(region, Region::RailTown) && band > 162 && p % 9 <= 1 {
        if u == 0 && v == 0 {
            return 2;
        }
        if u == 1 && v == 1 {
            return 1;
        }
    } else if matches!(region, Region::LakeTown) && band > 192 && n % 11 == 1 {
        return 1;
    }
    // The unpaved pedestrian paths at the fair are compacted by traffic:
    // narrow broken dusty streaks and sparse tan grit, not another paver.
    if matches!(region, Region::Fair) && band > 177 {
        let row = (wy + (contour(wx, wy, 79, 33, seed + 11) as i32 - 128) / 16).rem_euclid(19);
        if row < 3 && n % 11 < 4 {
            return 1;
        }
        if p % 11 == 0 && u == 0 && v == 0 {
            return 2;
        }
    }
    if p % chip == 0 && u == 0 && v == 0 {
        return 2;
    }
    if p % chip <= 1
        && u == 1
        && v == 0
        && matches!(
            region,
            Region::Iron | Region::Shore | Region::Harbor | Region::Hillside | Region::RailTown
        )
    {
        return 1;
    }
    if p % 3 == 0 && u == 0 && v == 0 {
        return 1;
    }
    if p % 4 == 0 && u == -1 && v == 1 {
        return 1;
    }
    if n % 47 == 0 && (wx + wy).rem_euclid(3) == 0 {
        return 1;
    }
    0
}
#[cfg(test)]
pub(super) fn proof_ink(map: &str, x: i32, y: i32, time: &str) -> Option<(u8, [[u8; 3]; 2])> {
    let c = chart_origin(map);
    let i = gravel(
        if map == "MnMaraisCedarApproach" {
            Region::Shore
        } else {
            Region::for_map(map)
        },
        x + c[0] * 8,
        y + c[1] * 8,
    );
    let light = Light::for_time(time)?;
    let native = if matches!(time, "nite" | "night") {
        NIGHT
    } else if map == "MnMaraisCedarApproach" {
        CEDAR_DAY
    } else {
        DAY
    };
    Some((
        i,
        [
            native[usize::from(i)],
            light.illuminate(DAY)[usize::from(i)],
        ],
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authentic_regional_trail_drawings_have_distinct_fine_grain() {
        assert!(!supported("MnStillrootGrove", "johto"));
        assert!(!supported("MnR11C00R00", "park"));
        assert_eq!(
            trail_alias("MnR10C00R00", "mn_iron_descent_thaw"),
            Some(0xec)
        );
        assert_eq!(trail_alias("MnR14C00R00", "mn_itasca_thaw"), Some(0xf0));
        assert_eq!(
            trail_alias("MnR17C00R02", "mn_winter_border_pines_south"),
            Some(0x41)
        );
        assert_eq!(trail_alias("MnR20C00R00", "mn_winter_tamarack"), None);
        assert_eq!(trail_alias("MnR09C00R00", "mn_iron_descent_thaw"), None);
        let styles = [
            Region::Iron,
            Region::Shore,
            Region::Harbor,
            Region::Hillside,
            Region::RailTown,
            Region::LakeTown,
            Region::Fair,
            Region::Woodland,
            Region::Portage,
            Region::Border,
        ];
        let mut variants = std::collections::BTreeSet::new();
        for region in styles {
            let marks = (0..65536)
                .map(|i| gravel(region, i % 256, i / 256))
                .collect::<Vec<_>>();
            let mut counts = [0usize; 3];
            for &v in &marks {
                counts[usize::from(v)] += 1;
            }
            assert!(
                counts[0] > 49_000 && counts[1] > 1000 && counts[2] > 10 && counts[2] < 1000,
                "quiet varied genuine trail grain {counts:?}"
            );
            variants.insert(marks);
        }
        assert_eq!(variants.len(), 10);
        assert!(supported("MnStateFairgrounds", "mn_state_fair_native"));
        assert!(!supported("MnR04C00R00", "mn_state_fair_native"));
        assert!(supported("MnDuluth", "mn_duluth_expanded"));
        assert!(supported("MnBrainerd", "mn_outdoor_johto_stairs"));
        assert!(!supported("MnDuluth", "mn_outdoor_johto_stairs"));
        assert!(supported("MnDetroitLakes", "mn_detroit_lakes_glacier_rail"));
        assert!(supported("MnGrandMarais", "mn_marais_shore"));
        assert!(!supported("MnR11C00R00", "mn_marais_shore"));
    }
}
