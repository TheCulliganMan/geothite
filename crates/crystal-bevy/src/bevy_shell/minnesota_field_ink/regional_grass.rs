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
// Shiner Narrows is the one green route using the longer Kanto rush
// drawing. Its base is deliberately not the prairie wheat palette.
const RUSH_SOURCE: [u8; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 2, 0, 2, 0, 2, 0, 2, 0, 2, 1, 1, 2, 1, 1, 2, 0,
    0, 2, 1, 1, 2, 1, 2, 0, 1, 2, 1, 1, 2, 1, 2, 1, 1, 1, 2, 1, 2, 2, 1, 1, 0, 1, 1, 2, 2, 1, 1, 0,
];
fn rush(map: &str, bank: &str) -> bool {
    map.starts_with("MnR15C") && bank == "mn_shiner_narrows"
}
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
            | "mn_winter_iron_range"
            | "mn_winter_gunflint"
            | "mn_winter_border_pines"
            | "mn_winter_border_pines_south"
            | "mn_winter_tamarack"
            | "mn_outdoor_winter_stairs"
            | "mn_winter_headwaters_stairs"
            | "mn_winter_headwaters"
            | "mn_winter_itasca_trail"
            | "mn_winter_outdoor"
            | "mn_winter_bemidji_northwoods"
            | "mn_mothlight_exterior"
            | "mn_shiner_narrows"
    )
}
/// The exact 04 native blade bitplanes were copied/relocated in private
/// seasonal banks. Numbers alone never authorize the replacement: new()
/// checks the complete original 64 indices and the actual movement quadrant.
fn source_glyph(bank: &str, g: u8) -> bool {
    if !bank_supported(bank) {
        return false;
    }
    if g == 4 {
        return true;
    }
    matches!(
        (bank, g),
        (
            "mn_winter_iron_range"
                | "mn_winter_gunflint"
                | "mn_winter_border_pines"
                | "mn_winter_north_shore"
                | "mn_winter_tamarack"
                | "mn_outdoor_winter_stairs"
                | "mn_iron_descent_thaw"
                | "mn_winter_headwaters_stairs"
                | "mn_winter_headwaters"
                | "mn_winter_itasca_trail"
                | "mn_winter_outdoor"
                | "mn_tamarack_thaw"
                | "mn_headwaters_thaw"
                | "mn_itasca_thaw"
                | "mn_winter_bemidji_northwoods",
            0xe3
        ) | ("mn_winter_border_pines_south", 0xfb)
            | ("mn_headwaters_thaw", 0x62)
            | ("mn_iron_descent_thaw", 0x66)
            | ("mn_itasca_thaw", 0x76)
            | ("mn_tamarack_thaw", 0x69)
            | ("mn_mothlight_exterior", 2)
            | ("mn_shiner_narrows", 0x52)
    )
}
fn source_mask(indices: &[u8; 64], source: &[u8; 64]) -> bool {
    indices
        .iter()
        .zip(source.iter().copied())
        .all(|(&a, b)| (a == 0) == (b == 0))
}
#[cfg(test)]
fn mask(indices: &[u8; 64]) -> bool {
    source_mask(indices, &SOURCE)
}
/// Each regional patch retains crisp darker individual blade outlines and
/// deep stems rather than adopting the open-ground contour texture. Patch
/// hue drifts smoothly with local wet/dry shade; leaf highlights lean slightly
/// differently from one authentic tuft to the next, never transparent.
fn art_source(
    region: Region,
    salt: i32,
    gx: i32,
    gy: i32,
    light: Light,
    source: &[u8; 64],
) -> ([u8; 64], [[u8; 3]; 3]) {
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
        let old = source[i];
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
#[cfg(test)]
fn art(region: Region, salt: i32, gx: i32, gy: i32, light: Light) -> ([u8; 64], [[u8; 3]; 3]) {
    art_source(region, salt, gx, gy, light, &SOURCE)
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    layout: &'a [u8],
    eligible: Vec<[bool; 4]>,
    blades: [bool; 256],
    width: i32,
    height: i32,
    chart: [i32; 2],
    region: Region,
    salt: i32,
    light: Light,
    rush: bool,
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
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let rush = rush(map, bank);
        let blades: [bool; 256] = std::array::from_fn(|g| {
            source_glyph(bank, g as u8)
                && (bank != "mn_shiner_narrows" || rush)
                && native.get(g).is_some_and(|t| {
                    t.indices
                        == if rush && g == 0x52 {
                            RUSH_SOURCE
                        } else {
                            SOURCE
                        }
                })
        });
        if !blades.contains(&true) {
            return None;
        }
        let eligible = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(id, g)| {
                let roles = tileset_collision_tokens(source.tileset, id as u16);
                std::array::from_fn(|q| {
                    let a = q / 2 * 8 + q % 2 * 2;
                    roles.and_then(|r| r.get(q)).map(String::as_str) == Some("TALL_GRASS")
                        && [a, a + 1, a + 4, a + 5]
                            .into_iter()
                            .any(|i| blades[usize::from(g[i])])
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
            blades,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            chart: chart_origin(map),
            region: if rush {
                Region::Headwaters
            } else {
                Region::for_map(map, env)
            },
            salt: salt(map),
            light,
            rush,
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
        let source = if self.rush && g == 0x52 {
            &RUSH_SOURCE
        } else {
            &SOURCE
        };
        if !self.blades[usize::from(g)]
            || a < 0
            || z < 0
            || a >= self.width
            || z >= self.height
            || self.blocks.get((z * self.width + a) as usize) != Some(&b)
            || self.layout.get(usize::from(b) * 16 + sub) != Some(&g)
            || !self.eligible.get(usize::from(b)).is_some_and(|v| v[q])
            || !source_mask(&t.indices, source)
        {
            return false;
        }
        let (indices, colors) = art_source(
            self.region,
            self.salt,
            x + self.chart[0],
            y + self.chart[1],
            self.light,
            source,
        );
        // Do not touch palette zero. If the source used Fill::Meadow, its native
        // transparent backing is still sampled by the original paint operation.
        debug_assert!(source_mask(&indices, source));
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
    let is_rush = map.starts_with("MnR15C");
    Some(art_source(
        if is_rush {
            Region::Headwaters
        } else {
            Region::for_map(map, env)
        },
        salt(map),
        gx + chart[0],
        gy + chart[1],
        Light::for_time(time)?,
        if is_rush { &RUSH_SOURCE } else { &SOURCE },
    ))
}
#[cfg(test)]
pub(super) fn proof_private_glyph(bank: &str, g: u8) -> bool {
    g != 4 && source_glyph(bank, g)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_blade_addresses_are_bank_authenticated_and_wheat_excluded() {
        assert!(source_glyph("mn_winter_iron_range", 0xe3));
        assert!(source_glyph("mn_winter_border_pines_south", 0xfb));
        assert!(source_glyph("mn_headwaters_thaw", 0x62));
        assert!(source_glyph("mn_shiner_narrows", 0x52));
        assert!(!source_glyph("mn_prairie_kanto", 0x82));
        assert!(rush("MnR15C00R00", "mn_shiner_narrows"));
        assert!(!rush("MnR02C00R00", "mn_shiner_narrows"));
        let mut variants = std::collections::BTreeSet::new();
        for x in 0..128 {
            let (out, _) = art_source(Region::Headwaters, 71, x, 4, Light::Day, &RUSH_SOURCE);
            assert!(source_mask(&out, &RUSH_SOURCE));
            variants.insert(out);
        }
        assert!(variants.len() > 10);
        assert!(!source_glyph("mn_prairie_headwaters", 0x5b));
        assert!(!source_glyph("johto", 0xe3));
        assert!(!source_glyph("mn_winter_iron_range", 0xfb));
    }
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
