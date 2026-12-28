//! Native dry mineral shelf texture on the exact old 3c gravel source only.
//! The surrounding cliff geometry, ledge outlines and pigments stay untouched;
//! coherent exposed stone grain replaces the regularly tiled pepper pattern.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, ResolvedRenderSource,
    landscape::Light,
    northern_floor::{contour, hash},
    regional_meadows::{Region, salt},
    world_art_south::chart_origin,
};
const SOURCE: [u8; 64] = [
    1, 1, 1, 0, 1, 0, 1, 1, 1, 2, 0, 1, 0, 1, 1, 2, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1,
    2, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1,
];
// Private prairie branch donor 60 is almost flat packed earth, not
// automatically interchangeable with rock. The same numeric glyph in another
// bank is not eligible.
const PLOWED_SOURCE: &[u8; 64] =
    b"1111111111112111111111111211111111111111111111211111111111111111";
#[derive(Clone, Copy, PartialEq, Eq)]
enum Prairie {
    FormerShore,
    FieldMargin,
}
fn prairie(map: &str, bank: &str) -> Option<Prairie> {
    if bank != "mn_prairie_headwaters" {
        return None;
    }
    match map {
        "MnFormerShores" => Some(Prairie::FormerShore),
        "MnFieldMargin" => Some(Prairie::FieldMargin),
        _ => None,
    }
}
fn prairie_glyph(kind: Prairie, b: u16, g: u8, role: &str) -> bool {
    match kind {
        Prairie::FormerShore => {
            matches!(b, 0x8f..=0xd4) && g == 0x3c && matches!(role, "FLOOR" | "UP_WALL")
        }
        Prairie::FieldMargin => {
            matches!(b, 0xfa..=0xfc) && matches!(g, 0x3c | 0x60) && role == "FLOOR"
        }
    }
}
fn plowed(t: &BattleTransitionTile) -> bool {
    t.priority_from_row.is_none()
        && t.indices
            .iter()
            .zip(PLOWED_SOURCE)
            .all(|(&a, &b)| a == b - b'0')
}
fn prairie_art(kind: Prairie, gx: i32, gy: i32) -> [u8; 64] {
    std::array::from_fn(|i| {
        let x = gx * 8 + i as i32 % 8;
        let y = gy * 8 + i as i32 / 8;
        let n = hash(x, y);
        match kind {
            Prairie::FormerShore => {
                // Ancient beach ridges retain broad flat stone crests.
                // Shallow oblique silt bands and attached mineral grains
                // follow the geological bedding, not the metatile lattice.
                let drift = contour(x, y, 43, 19, 171);
                let fold = (y + x.div_euclid(10) + (drift as i32 - 128) / 31).rem_euclid(23);
                if fold < 2 && n % 7 > 1 || drift < 58 && n % 5 < 2 {
                    2
                } else if fold == 3 && n % 5 > 1 || drift > 198 && n % 7 < 3 {
                    0
                } else if n % 43 == 0 {
                    if n % 2 == 0 { 0 } else { 2 }
                } else {
                    1
                }
            }
            Prairie::FieldMargin => {
                // Long shallow turned furrows, slightly bent at their ends
                // with occasional clods. No dark walls or fresh obstacles.
                let shift = (contour(x, y, 49, 21, 571) as i32 - 128) / 35;
                let furrow = (y + shift).rem_euclid(15);
                if furrow < 2 && n % 9 > 1 {
                    2
                } else if furrow == 3 && n % 6 > 1 {
                    0
                } else if n % 31 == 0 {
                    if n % 3 == 0 { 0 } else { 2 }
                } else {
                    1
                }
            }
        }
    })
}
fn bank_supported(bank: &str) -> bool {
    matches!(
        bank,
        "johto"
            | "mn_duluth_expanded"
            | "mn_north_shore"
            | "mn_outdoor_headwaters_stairs"
            | "mn_boundary_safari"
            | "mn_outdoor_johto_stairs"
            | "mn_winter_iron_range"
            | "mn_winter_north_shore"
            | "mn_outdoor_winter_stairs"
            | "mn_iron_descent_thaw"
            | "mn_headwaters"
            | "mn_headwaters_thaw"
            | "mn_winter_headwaters_stairs"
            | "mn_state_fair_native"
    )
}
fn style(map: &str, env: &str) -> Region {
    if map == "MnDuluth" || map.starts_with("MnR11") {
        Region::Shore
    } else {
        Region::for_map(map, env)
    }
}
fn ink(region: Region, salt: i32, wx: i32, wy: i32) -> u8 {
    let (seed, wide, tall, grain, vein) = match region {
        Region::Shore => (117, 46, 12, 19, 42),
        Region::Civic => (273, 24, 19, 24, 32),
        Region::Northwood => (409, 29, 20, 21, 30),
        Region::Headwaters => (561, 28, 29, 23, 34),
        Region::Prairie => (713, 37, 18, 27, 28),
        Region::Valley => (877, 38, 25, 25, 34),
        Region::Border => (991, 28, 32, 20, 37),
    };
    let seed = seed + salt;
    // On the shore, long oblique bedding follows the exposed rock;
    // glacial inland surfaces instead show smaller rounded erosion pockets.
    let x = wx
        + if matches!(region, Region::Shore) {
            wy.div_euclid(3)
        } else {
            0
        };
    let band = contour(x, wy, wide, tall, seed);
    let grain_field = contour(wx, wy, 7, 5, seed + 109);
    let h = hash(wx + seed, wy - seed);
    if (band < vein && grain_field < 138) || (grain_field < grain && h % 3 != 0) {
        2
    } else if (band > 194 && grain_field > 140 && h % 4 != 0) || (grain_field > 217 && h % 5 < 2) {
        0
    } else if h % 23 == 0 {
        if h % 2 == 0 { 0 } else { 2 }
    } else {
        1
    }
}
fn art(region: Region, salt: i32, gx: i32, gy: i32) -> [u8; 64] {
    std::array::from_fn(|i| ink(region, salt, gx * 8 + i as i32 % 8, gy * 8 + i as i32 / 8))
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    layout: &'a [u8],
    floors: Vec<[bool; 4]>,
    width: i32,
    height: i32,
    chart: [i32; 2],
    region: Region,
    salt: i32,
    prairie: Option<Prairie>,
    light: Option<Light>,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        native: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        let map = source.map.map_name.as_str();
        let env = source.map.attributes.environment.as_deref()?;
        let prairie = prairie(map, &source.tileset.tileset_id);
        if ground != Ground::Green
            || !map.starts_with("Mn")
            || !matches!(env, "ROUTE" | "TOWN" | "FOREST")
            || (!bank_supported(&source.tileset.tileset_id) && prairie.is_none())
            || (prairie == Some(Prairie::FieldMargin) && !native.get(0x60).is_some_and(plowed))
            || native.get(0x3c)?.indices != SOURCE
            || native.get(0x3c)?.priority_from_row.is_some()
        {
            return None;
        }
        let floors: Vec<[bool; 4]> = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(id, g)| {
                let roles = tileset_collision_tokens(source.tileset, id as u16);
                std::array::from_fn(|q| {
                    let a = q / 2 * 8 + q % 2 * 2;
                    let role = roles
                        .and_then(|r| r.get(q))
                        .map(String::as_str)
                        .unwrap_or("");
                    [a, a + 1, a + 4, a + 5].into_iter().any(|i| {
                        if let Some(kind) = prairie {
                            prairie_glyph(kind, id as u16, g[i], role)
                        } else {
                            role == "FLOOR" && g[i] == 0x3c
                        }
                    })
                })
            })
            .collect();
        if floors.iter().all(|q| !q.contains(&true)) {
            return None;
        }
        Some(Self {
            blocks: &source.map.blocks,
            layout,
            floors,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            chart: chart_origin(map),
            region: style(map, env),
            salt: salt(map),
            prairie,
            light: Light::for_time(&source.art_key.time_of_day),
        })
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        b: u16,
        g: u8,
        t: &mut BattleTransitionTile,
    ) -> bool {
        let (bx, by) = (x.div_euclid(4), y.div_euclid(4));
        let sub = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        let q = (y.rem_euclid(4) / 2 * 2 + x.rem_euclid(4) / 2) as usize;
        // Exact source shape rejects previously authored cliff, municipal, cave,
        // shoreline and special terrain; priority and seasonal layers never enter.
        if !matches!(g, 0x3c | 0x60)
            || bx < 0
            || by < 0
            || bx >= self.width
            || by >= self.height
            || self.blocks.get((by * self.width + bx) as usize) != Some(&b)
            || self.layout.get(usize::from(b) * 16 + sub) != Some(&g)
            || !self.floors.get(usize::from(b)).is_some_and(|qv| qv[q])
            || if g == 0x3c {
                t.indices != SOURCE || t.priority_from_row.is_some()
            } else {
                self.prairie != Some(Prairie::FieldMargin) || !plowed(t)
            }
        {
            return false;
        }
        if let Some(kind) = self.prairie {
            t.indices = prairie_art(kind, x + self.chart[0], y + self.chart[1]);
            if kind == Prairie::FieldMargin {
                // The exact same brown working bed has two donor palettes.
                // Keep the original clock pigments, with a shared warm plowed
                // earth ramp so 60 never reads as a separate square of soil.
                let day = [
                    [239, 198, 115],
                    [222, 165, 82],
                    [173, 107, 66],
                    t.palette[3],
                ];
                let night = [[123, 115, 198], [99, 74, 123], [66, 33, 41], t.palette[3]];
                t.palette = match self.light {
                    Some(Light::Night) => night,
                    Some(Light::Morning) => Light::Morning.illuminate(day),
                    _ => day,
                };
            }
        } else {
            t.indices = art(self.region, self.salt, x + self.chart[0], y + self.chart[1]);
        }
        true
    }
}
#[cfg(test)]
pub(super) fn proof(map: &str, env: &str, gx: i32, gy: i32) -> [u8; 64] {
    let c = chart_origin(map);
    if let Some(kind) = prairie(map, "mn_prairie_headwaters") {
        prairie_art(kind, gx + c[0], gy + c[1])
    } else {
        art(style(map, env), salt(map), gx + c[0], gy + c[1])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_gravel_grains_vary_without_new_cliff_ink() {
        assert!(prairie_glyph(Prairie::FormerShore, 0x91, 0x3c, "UP_WALL"));
        assert!(!prairie_glyph(Prairie::FormerShore, 0x91, 0x4c, "UP_WALL"));
        assert!(!prairie_glyph(Prairie::FormerShore, 0x91, 0x3c, "WALL"));
        assert!(!prairie_glyph(
            Prairie::FieldMargin,
            0x84,
            0x60,
            "TALL_GRASS"
        ));
        assert!(prairie_glyph(Prairie::FieldMargin, 0xfa, 0x60, "FLOOR"));
        let mut signatures = std::collections::BTreeSet::new();
        for kind in [Prairie::FormerShore, Prairie::FieldMargin] {
            for y in 0..16 {
                for x in 0..16 {
                    let ink = prairie_art(kind, x, y);
                    assert!(ink.iter().all(|&v| v < 3));
                    signatures.insert(ink);
                }
            }
        }
        assert!(signatures.len() > 100);
        for region in [
            Region::Shore,
            Region::Civic,
            Region::Northwood,
            Region::Headwaters,
            Region::Prairie,
            Region::Valley,
            Region::Border,
        ] {
            let mut unique = std::collections::BTreeSet::new();
            let mut count = [0usize; 3];
            for y in 0..32 {
                for x in 0..40 {
                    let a = art(region, 41, x, y);
                    for i in a {
                        count[usize::from(i)] += 1;
                    }
                    unique.insert(a);
                }
            }
            assert!(unique.len() > 100);
            let total = count.iter().sum::<usize>();
            assert!(
                count[1] > total * 3 / 4 && count[0] > total / 50 && count[2] > total / 50,
                "{count:?}"
            );
        }
    }
}
