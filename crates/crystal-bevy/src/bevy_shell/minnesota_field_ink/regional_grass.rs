//! The classic encounter grass must remain visibly different from open lawn.
//! Authenticated 04 source blade ink varies inside its *existing* 8px alpha
//! mask. No collision, wild data, animation, native sprite depth, or snow
//! change. The original transparent backing and clipping keep their indices.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, ResolvedRenderSource,
    landscape::Light,
    northern_floor::{contour, hash},
    regional_meadows::{Region, salt},
    world_art_south::chart_origin,
};
const SOURCE: [u8; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 2, 0, 2, 0, 2, 0, 2, 0, 2, 1, 1, 2, 1, 1, 2, 0,
    0, 2, 1, 2, 1, 2, 0, 0, 0, 2, 2, 1, 2, 2, 0, 0, 1, 1, 2, 2, 2, 1, 1, 0, 0, 1, 1, 2, 1, 1, 0, 0,
];
fn bank_supported(b: &str) -> bool {
    matches!(
        b,
        "johto"
            | "mn_outdoor_headwaters_stairs"
            | "mn_boundary_safari"
            | "mn_north_shore"
            | "mn_headwaters"
            | "mn_state_fair_native"
            | "mn_outdoor_johto_stairs"
            | "mn_tamarack_thaw"
            | "mn_itasca_thaw"
            | "mn_r18_shore"
            | "mn_river_park"
            | "mn_prairie_headwaters"
            | "mn_iron_descent_thaw"
            | "mn_headwaters_thaw"
            | "mn_marais_shore"
            | "mn_winter_north_shore"
            | "johto_modern"
            | "park"
    )
}
fn mask(indices: &[u8; 64]) -> bool {
    indices
        .iter()
        .zip(SOURCE)
        .all(|(&a, b)| (a == 0) == (b == 0))
}
/// Each regional patch retains crisp darker individual blade outlines and
/// deep stems rather than adopting the open-ground contour texture. Patch
/// hue drifts smoothly with local wet/dry shade; leaf highlights lean slightly
/// differently from one authentic tuft to the next, never transparent.
fn art(region: Region, salt: i32, gx: i32, gy: i32, light: Light) -> ([u8; 64], [[u8; 3]; 3]) {
    let (seed, wide, tall, bright, mid, root) = match region {
        Region::Civic => (31, 50, 38, [124, 208, 86], [50, 145, 73], [27, 91, 59]),
        Region::Prairie => (173, 63, 25, [142, 211, 76], [76, 151, 63], [40, 102, 51]),
        Region::Valley => (337, 42, 57, [111, 203, 103], [46, 143, 84], [27, 95, 66]),
        Region::Headwaters => (509, 42, 43, [129, 207, 104], [48, 146, 94], [28, 91, 70]),
        Region::Shore => (641, 37, 27, [116, 193, 109], [48, 134, 91], [27, 82, 69]),
        Region::Northwood => (787, 39, 37, [115, 193, 86], [46, 135, 72], [24, 83, 62]),
        Region::Border => (947, 56, 22, [113, 198, 114], [45, 139, 98], [27, 87, 76]),
    };
    let s = seed + salt;
    let patch = contour(gx * 8 + 4, gy * 8 + 4, wide, tall, s);
    let variation = (patch as i16 - 128) / 19;
    let adjust = |c: [u8; 3], d: i16| {
        std::array::from_fn(|i| {
            let scale = if i == 1 {
                d
            } else if matches!(region, Region::Prairie) && i == 0 {
                d * 2
            } else {
                d / 2
            };
            (i16::from(c[i]) + scale).clamp(0, 255) as u8
        })
    };
    let raw = [
        adjust(bright, variation),
        adjust(mid, variation / 2),
        adjust(root, variation / 3),
    ];
    let colors: [[u8; 3]; 3] = light.illuminate([[0; 3], raw[0], raw[1], raw[2]])[1..]
        .try_into()
        .expect("three blade inks");
    let phase = hash(gx + s, gy - s);
    let turn = phase % 2 == 0;
    let wet = matches!(region, Region::Valley | Region::Headwaters | Region::Border);
    let indices = std::array::from_fn(|i| {
        let old = SOURCE[i];
        if old == 0 {
            return 0;
        }
        let x = i % 8;
        let y = i / 8;
        let side = if turn { x } else { 7 - x };
        // Pale tip or bright central leaf line still lies inside the original
        // transparent outline. Lower stems hold the dense, dark encounter cue.
        if y >= 6 && (phase % 7 <= 2 && side % 3 == 1 || side == 3 && y == 7 && wet) {
            return 3;
        }
        if y <= 3 && old == 2 && ((side + ((phase >> 4) % 5) as usize) % 5 == 0) && patch > 86 {
            return 1;
        }
        if y >= 3
            && y <= 5
            && old == 1
            && ((side + ((phase >> 8) % 3) as usize) % 4 == 0)
            && patch < 168
        {
            return 2;
        }
        if wet && y >= 4 && old == 2 && side == ((phase >> 13) % 5) as usize + 1 {
            return 1;
        }
        old
    });
    (indices, colors)
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    layout: &'a [u8],
    eligible: Vec<[bool; 4]>,
    width: i32,
    height: i32,
    chart: [i32; 2],
    region: Region,
    salt: i32,
    light: Light,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        native: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        let map = &source.map.map_name;
        let bank = &source.tileset.tileset_id;
        let env = source.map.attributes.environment.as_deref()?;
        if ground != Ground::Green
            || !map.starts_with("Mn")
            || !matches!(env, "ROUTE" | "FOREST" | "TOWN")
            || !bank_supported(bank)
            || native.get(4)?.indices != SOURCE
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let eligible = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(id, g)| {
                let roles = tileset_collision_tokens(source.tileset, id as u16);
                std::array::from_fn(|q| {
                    let a = q / 2 * 8 + q % 2 * 2;
                    roles.and_then(|r| r.get(q)).map(String::as_str) == Some("TALL_GRASS")
                        && [a, a + 1, a + 4, a + 5].into_iter().any(|i| g[i] == 4)
                })
            })
            .collect::<Vec<_>>();
        if eligible.iter().all(|q| !q.contains(&true)) {
            return None;
        }
        Some(Self {
            blocks: &source.map.blocks,
            layout,
            eligible,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            chart: chart_origin(map),
            region: Region::for_map(map, env),
            salt: salt(map),
            light,
        })
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        b: u16,
        g: u8,
        t: &mut BattleTransitionTile,
    ) -> bool {
        let (a, z) = (x.div_euclid(4), y.div_euclid(4));
        let sub = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        let q = (y.rem_euclid(4) / 2 * 2 + x.rem_euclid(4) / 2) as usize;
        if g != 4
            || a < 0
            || z < 0
            || a >= self.width
            || z >= self.height
            || self.blocks.get((z * self.width + a) as usize) != Some(&b)
            || self.layout.get(usize::from(b) * 16 + sub) != Some(&g)
            || !self.eligible.get(usize::from(b)).is_some_and(|v| v[q])
            || !mask(&t.indices)
        {
            return false;
        }
        let (indices, colors) = art(
            self.region,
            self.salt,
            x + self.chart[0],
            y + self.chart[1],
            self.light,
        );
        // Do not touch palette zero. If the source used Fill::Meadow, its native
        // transparent backing is still sampled by the original paint operation.
        debug_assert!(mask(&indices));
        t.indices = indices;
        t.palette[1..].copy_from_slice(&colors);
        true
    }
}
#[cfg(test)]
pub(super) fn proof(
    map: &str,
    env: &str,
    gx: i32,
    gy: i32,
    time: &str,
) -> Option<([u8; 64], [[u8; 3]; 3])> {
    let chart = chart_origin(map);
    Some(art(
        Region::for_map(map, env),
        salt(map),
        gx + chart[0],
        gy + chart[1],
        Light::for_time(time)?,
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_encounter_grass_preserves_every_zero_and_has_distinct_blade_shading() {
        let regions = [
            Region::Civic,
            Region::Prairie,
            Region::Valley,
            Region::Headwaters,
            Region::Shore,
            Region::Northwood,
            Region::Border,
        ];
        let mut regional = std::collections::BTreeSet::new();
        for region in regions {
            let mut frames = std::collections::BTreeSet::new();
            let mut palette = std::collections::BTreeSet::new();
            for y in 0..32 {
                for x in 0..40 {
                    let (a, p) = art(region, 17, x, y, Light::Day);
                    assert!(mask(&a));
                    frames.insert(a);
                    palette.insert(p);
                }
            }
            assert!(
                frames.len() > 10 && palette.len() > 8,
                "true internal blade variation, not an unchanged/tinted stock image"
            );
            regional.insert(art(region, 17, 4, 7, Light::Day).1);
        }
        assert_eq!(regional.len(), 7);
    }
}
