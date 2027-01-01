//! The original Johto-derived lawn address (05) is shared by many distinct
//! Minnesota landscapes. Replace only its authenticated dry background with
//! connected native-index detail that follows each geographic site's design.
//! Existing special art, native sprites, grass rustle and priority stay intact.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, Palette, ResolvedRenderSource,
    landscape::Light,
    northern_floor::{contour, hash},
    world_art_south::chart_origin,
};
const DAY: Palette = [
    [181, 239, 132],
    [165, 222, 115],
    [115, 198, 99],
    [33, 74, 57],
];
const NIGHT: Palette = [
    [115, 156, 189],
    [99, 140, 181],
    [74, 115, 156],
    [24, 33, 74],
];
const MORN: Palette = [
    [189, 231, 123],
    [173, 214, 107],
    [123, 189, 90],
    [41, 66, 49],
];
const WINTER_CLEAR: Palette = [
    [181, 239, 132],
    [165, 222, 115],
    [115, 198, 99],
    [24, 75, 66],
];
const THAW: Palette = [
    [165, 222, 173],
    [148, 206, 165],
    [107, 181, 140],
    [33, 82, 82],
];
const COLD_THAW: Palette = [
    [177, 230, 139],
    [219, 242, 153],
    [153, 211, 129],
    [121, 187, 118],
];
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Region {
    Civic,
    Prairie,
    Valley,
    Headwaters,
    Shore,
    Northwood,
    Border,
}
impl Region {
    pub(super) fn for_map(map: &str, env: &str) -> Self {
        if matches!(
            map,
            "MnBoundaryWaters" | "MnLeechLake" | "MnMilleLacs" | "MnLakeItasca"
        ) || map.starts_with("MnBoundary")
            || map == "MnPreservePineEntry"
        {
            return Self::Headwaters;
        }
        if matches!(map, "MnDuluth" | "MnGrandMarais" | "MnDevilsKettle")
            || map.starts_with("MnMarais")
            || map.starts_with("MnR11")
            || map.starts_with("MnR13")
        {
            return Self::Shore;
        }
        if matches!(
            map,
            "MnMoorhead"
                | "MnDetroitLakes"
                | "MnDetroitLakesApproach"
                | "MnFieldMargin"
                | "MnFormerShores"
        ) || map.starts_with("MnR16")
            || map.starts_with("MnR19")
        {
            return Self::Prairie;
        }
        if env == "TOWN" {
            return Self::Civic;
        }
        if map.starts_with("MnMississippi")
            || map == "MnWillowInlet"
            || map.starts_with("MnR03")
            || map.starts_with("MnR05")
        {
            return Self::Valley;
        }
        if map.starts_with("MnR07")
            || map.starts_with("MnR08")
            || map.starts_with("MnR12")
            || map.starts_with("MnR14")
        {
            return Self::Headwaters;
        }
        if map.starts_with("MnR20") {
            return Self::Border;
        }
        Self::Northwood
    }
}
fn supported(bank: &str) -> bool {
    matches!(
        bank,
        "johto"
            | "johto_modern"
            | "johto_glacier_rail"
            | "mn_duluth_expanded"
            | "mn_outdoor_headwaters_stairs"
            | "mn_state_fair_native"
            | "mn_headwaters"
            | "mn_north_shore"
            | "mn_boundary_safari"
            | "mn_prairie_headwaters"
            | "mn_outdoor_johto_stairs"
            | "mn_r18_shore"
            | "mn_itasca_thaw"
            | "mn_outdoor_modern_stairs_glacier_rail"
            | "mn_tamarack_thaw"
            | "mn_detroit_lakes_glacier_rail"
            | "mn_headwaters_thaw"
            | "mn_marais_shore"
            | "mn_iron_descent_thaw"
            | "mn_minneapolis_city"
            | "mn_winter_north_shore"
            | "mn_winter_iron_range"
            | "mn_winter_headwaters"
            | "mn_winter_headwaters_stairs"
            | "mn_winter_itasca_trail"
            | "mn_winter_tamarack"
            | "mn_winter_iron_descent"
            | "mn_winter_border_pines"
            | "mn_winter_border_pines_south"
            | "mn_winter_gunflint"
            | "mn_outdoor_winter_stairs"
            | "mn_ely_snow"
    )
}
// Exact d4 Ely private Kanto lawn, not its snowy tree bank or any
// foreground. The original source has 30 background,30 grass,4 dark marks.
const ELY_LAWN: &[u8; 64] = b"1010101001020201121010120101010110101010010101011010101001010101";
pub(super) fn ely_lawn(t: &BattleTransitionTile) -> bool {
    t.priority_from_row.is_none()
        && t.indices
            .iter()
            .zip(ELY_LAWN.iter())
            .all(|(&a, &b)| a == b - b'0')
}
fn authored_meadow(t: &BattleTransitionTile) -> bool {
    let mut counts = [0u8; 4];
    for &v in &t.indices {
        counts[usize::from(v)] += 1;
    }
    t.priority_from_row.is_none() && matches!(counts, [37, 24, 3, 0] | [30, 30, 4, 0])
}
pub(super) fn generic_palette(p: Palette, light: Light) -> Option<[u8; 4]> {
    if [
        DAY,
        NIGHT,
        MORN,
        THAW,
        light.illuminate(DAY),
        light.illuminate(WINTER_CLEAR),
        light.illuminate(THAW),
    ]
    .contains(&p)
    {
        Some([0, 1, 2, 3])
    } else if p == light.illuminate(COLD_THAW) {
        Some([0, 1, 2, 3])
    } else {
        None
    }
}
pub(super) fn salt(map: &str) -> i32 {
    let suffix = map.get(map.len().saturating_sub(6)..).unwrap_or("");
    let family = if suffix.len() == 6
        && suffix.as_bytes()[0] == b'C'
        && suffix.as_bytes()[3] == b'R'
        && [1, 2, 4, 5]
            .into_iter()
            .all(|i| suffix.as_bytes()[i].is_ascii_digit())
    {
        &map[..map.len() - 6]
    } else {
        map
    };
    (family.bytes().fold(2166136261u32, |a, b| {
        (a ^ u32::from(b)).wrapping_mul(16777619)
    }) % 4093) as i32
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Meadow,
    Path,
    Tree,
    Other,
}
fn forest(bank: &str, g: &[u8], winter: &[super::landscape::Surface]) -> bool {
    g == [
        0x1e, 0x1f, 0x1e, 0x1f, 0x2e, 0x2f, 0x2e, 0x2f, 0x2e, 0x2f, 0x2e, 0x2f, 0x3e, 0x3f, 0x3e,
        0x3f,
    ] || g
        == [
            0x1e, 0x1f, 0x1e, 0x1f, 0x13, 0x15, 0x13, 0x15, 0x13, 0x15, 0x13, 0x15, 0x3e, 0x3f,
            0x3e, 0x3f,
        ]
        || matches!(
            bank,
            "johto"
                | "mn_headwaters"
                | "mn_outdoor_headwaters_stairs"
                | "mn_north_shore"
                | "mn_boundary_safari"
                | "mn_r18_shore"
        ) && g.iter().all(|v| matches!(v, 0xf8..=0xfe))
        || g.iter()
            .all(|&v| winter.get(usize::from(v)).is_some_and(|s| s.tree()))
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    cells: Vec<[Cell; 16]>,
    width: i32,
    height: i32,
    chart: [i32; 2],
    salt: i32,
    region: Region,
    light: Light,
    meadow_glyph: u8,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &[u8],
        native: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        let map = &source.map.map_name;
        let bank = &source.tileset.tileset_id;
        let env = source.map.attributes.environment.as_deref()?;
        let ely = matches!(map.as_str(), "MnEly" | "MnSoudan") && bank == "mn_ely_snow";
        let (meadow_glyph, path_glyph) = if ely { (0x2c, 0x39) } else { (5, 6) };
        if ground != Ground::Green
            || !map.starts_with("Mn")
            || !matches!(env, "TOWN" | "ROUTE" | "FOREST")
            || !supported(bank)
            || if ely {
                !native.get(0x2c).is_some_and(ely_lawn)
            } else {
                !native.get(5).is_some_and(authored_meadow)
            }
            || (bank == "mn_ely_snow" && !ely)
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let winter = super::winter::surfaces(bank, &source.art_key.time_of_day, native);
        let cells = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(id, g)| {
                let roles = tileset_collision_tokens(source.tileset, id as u16);
                let wooded = roles.is_some_and(|r| r.iter().map(String::as_str).eq(["WALL"; 4]))
                    && forest(bank, g, &winter);
                std::array::from_fn(|i| {
                    if wooded {
                        return Cell::Tree;
                    }
                    let (x, y) = (i % 4, i / 4);
                    let q = y / 2 * 2 + x / 2;
                    let a = y / 2 * 8 + x / 2 * 2;
                    if roles.and_then(|r| r.get(q)).map(String::as_str) != Some("FLOOR")
                        || ![a, a + 1, a + 4, a + 5]
                            .into_iter()
                            .all(|i| g[i] == meadow_glyph || g[i] == path_glyph)
                    {
                        return Cell::Other;
                    }
                    match g[i] {
                        g if g == meadow_glyph => Cell::Meadow,
                        g if g == path_glyph => Cell::Path,
                        _ => Cell::Other,
                    }
                })
            })
            .collect::<Vec<_>>();
        if cells.iter().all(|v| !v.contains(&Cell::Meadow)) {
            return None;
        }
        Some(Self {
            blocks: &source.map.blocks,
            cells,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            chart: chart_origin(map),
            salt: salt(map),
            region: Region::for_map(map, env),
            light,
            meadow_glyph,
        })
    }
    fn cell(&self, x: i32, y: i32) -> Cell {
        let (a, b) = (x.div_euclid(4), y.div_euclid(4));
        if a < 0 || b < 0 || a >= self.width || b >= self.height {
            return Cell::Other;
        }
        self.blocks
            .get((b * self.width + a) as usize)
            .and_then(|&id| self.cells.get(usize::from(id)))
            .map_or(Cell::Other, |v| {
                v[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize]
            })
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        t: &mut BattleTransitionTile,
    ) -> bool {
        if glyph != self.meadow_glyph
            || t.priority_from_row.is_some()
            || self.cell(x, y) != Cell::Meadow
        {
            return false;
        }
        let (a, b) = (x.div_euclid(4), y.div_euclid(4));
        if self.blocks.get((b * self.width + a) as usize) != Some(&block) {
            return false;
        }
        let Some(palette) = generic_palette(t.palette, self.light) else {
            return false;
        };
        let neighbours =
            [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)].map(|(u, v)| self.cell(u, v));
        let (wx, wy) = ((x + self.chart[0]) * 8, (y + self.chart[1]) * 8);
        for (i, v) in t.indices.iter_mut().enumerate() {
            let (u, z) = ((i % 8) as i32, (i / 8) as i32);
            let sides = [z, 7 - u, 7 - z, u];
            let edge = sides
                .into_iter()
                .zip(neighbours)
                .filter_map(|(d, k)| (k != Cell::Meadow).then_some(d))
                .min()
                .unwrap_or(8);
            // Preserve genuine source at a grass/prop/roof boundary. Quiet the old
            // 8px texture only inside true open lawn; paths receive the independently
            // authored matching meadow verge from regional_trails.
            if edge == 0 || edge == 1 && hash(wx + u, wy + z) % 3 == 0 {
                continue;
            }
            let mut c = mark(self.region, self.salt, wx + u, wy + z);
            if sides
                .into_iter()
                .zip(neighbours)
                .any(|(d, n)| n == Cell::Tree && d < 5)
                && c == 0
                && hash((wx + u).div_euclid(2), (wy + z).div_euclid(2)) % 9 <= 2
            {
                c = 1;
            }
            *v = palette[c as usize];
        }
        true
    }
}
/// The same palette carries different terrain, not different random seeds of
/// a single stamp: clipped civic turf, windswept prairie, damp Mississippi
/// lowland, fern/moss headwaters, shallow shore lichen, woodland needles and
/// elongated border sedge. A stable map-family salt makes distinct parks and
/// routes unique while preserving the entire connected section coordinate.
pub(super) fn mark(region: Region, salt: i32, x: i32, y: i32) -> u8 {
    let (seed, sx, sy, threshold, leaf) = match region {
        Region::Civic => (19, 62, 29, 151, 9),
        Region::Prairie => (177, 59, 19, 155, 12),
        Region::Valley => (311, 42, 55, 151, 5),
        Region::Headwaters => (491, 47, 38, 148, 7),
        Region::Shore => (647, 32, 26, 154, 13),
        Region::Northwood => (733, 41, 33, 151, 4),
        Region::Border => (977, 55, 21, 152, 8),
    };
    let s = seed + salt;
    let broad = contour(x, y, sx, sy, s);
    let small = contour(x + 21, y - 13, sx / 2 + 5, sy / 2 + 3, s + 811);
    let level = (broad * 3 + small) / 4;
    let n = hash(x.div_euclid(2), y.div_euclid(2));
    if level > threshold + 42 && !matches!(region, Region::Civic) && n % 11 <= 2 {
        return 2;
    }
    if level > threshold && n % 9 <= 6 {
        return 1;
    }
    if level > threshold - 25 && n % 13 <= 3 {
        return 1;
    }
    let (a, b) = (x.div_euclid(11), y.div_euclid(13));
    let p = hash(a + s, b - s);
    let u = x.rem_euclid(11) - 3 - (p % 5) as i32;
    let v = y.rem_euclid(13) - 3 - ((p >> 7) % 7) as i32;
    if p % leaf == 0 && u == 0 && v == 0 {
        return 2;
    }
    if matches!(
        region,
        Region::Valley | Region::Headwaters | Region::Northwood
    ) && p % 17 == 0
        && u == -1
        && v == 1
    {
        return 2;
    }
    if p % 3 == 0 && u == 0 && v == 1 {
        return 1;
    }
    if n % 39 == 0 && (x + y).rem_euclid(3) == 0 {
        return 1;
    }
    0
}
#[cfg(test)]
pub(super) fn proof(
    map: &str,
    env: &str,
    x: i32,
    y: i32,
    time: &str,
) -> Option<(u8, [[u8; 3]; 3])> {
    let chart = chart_origin(map);
    let c = mark(
        Region::for_map(map, env),
        salt(map),
        x + chart[0] * 8,
        y + chart[1] * 8,
    );
    let light = Light::for_time(time)?;
    let native = if matches!(time, "nite" | "night") {
        NIGHT
    } else {
        DAY
    };
    Some((
        c,
        [
            native[c as usize],
            light.illuminate(WINTER_CLEAR)[c as usize],
            light.illuminate(THAW)[c as usize],
        ],
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_lawn_biomes_are_distinct_and_do_not_repeat_the_legacy_glyph() {
        assert_eq!(salt("MnR11C00R02"), salt("MnR11C00R03"));
        assert_ne!(salt("MnDuluth"), salt("MnMankato"));
        let regions = [
            Region::Civic,
            Region::Prairie,
            Region::Valley,
            Region::Headwaters,
            Region::Shore,
            Region::Northwood,
            Region::Border,
        ];
        let mut variants = std::collections::BTreeSet::new();
        for region in regions {
            let pixels = (0..65536)
                .map(|i| mark(region, 127, i % 256, i / 256))
                .collect::<Vec<_>>();
            let mut c = [0usize; 3];
            for &v in &pixels {
                c[usize::from(v)] += 1;
            }
            assert!(
                c[0] > 30_000 && c[1] > 1000 && c[2] < 10_000 && c[2] > 20,
                "quiet authentic lawn markings {c:?}"
            );
            variants.insert(pixels);
        }
        assert_eq!(variants.len(), 7);
    }
}
