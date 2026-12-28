//! Native dry mineral shelf texture on the exact old 3c gravel source only.
//! The surrounding cliff geometry, ledge outlines and pigments stay untouched;
//! coherent exposed stone grain replaces the regularly tiled pepper pattern.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, ResolvedRenderSource,
    northern_floor::{contour, hash},
    regional_meadows::{Region, salt},
    world_art_south::chart_origin,
};
const SOURCE: [u8; 64] = [
    1, 1, 1, 0, 1, 0, 1, 1, 1, 2, 0, 1, 0, 1, 1, 2, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1,
    2, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1,
];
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
        if ground != Ground::Green
            || !map.starts_with("Mn")
            || !matches!(env, "ROUTE" | "TOWN" | "FOREST")
            || !bank_supported(&source.tileset.tileset_id)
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
                    roles.and_then(|r| r.get(q)).map(String::as_str) == Some("FLOOR")
                        && [a, a + 1, a + 4, a + 5].into_iter().any(|i| g[i] == 0x3c)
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
        if g != 0x3c
            || bx < 0
            || by < 0
            || bx >= self.width
            || by >= self.height
            || self.blocks.get((by * self.width + bx) as usize) != Some(&b)
            || self.layout.get(usize::from(b) * 16 + sub) != Some(&g)
            || !self.floors.get(usize::from(b)).is_some_and(|qv| qv[q])
            || t.indices != SOURCE
            || t.priority_from_row.is_some()
        {
            return false;
        }
        t.indices = art(self.region, self.salt, x + self.chart[0], y + self.chart[1]);
        true
    }
}
#[cfg(test)]
pub(super) fn proof(map: &str, env: &str, gx: i32, gy: i32) -> [u8; 64] {
    let c = chart_origin(map);
    art(style(map, env), salt(map), gx + c[0], gy + c[1])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_gravel_grains_vary_without_new_cliff_ink() {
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
