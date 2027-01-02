//! Clear northern ground craft. The same source snowfield is reused in eight
//! different route banks; in clear weather its repeating 32px diagonal grain
//! is conspicuous. Draw continuous little moss islands and pine-needle beds
//! only in the exact all-FLOOR recipe, not encounter grass or shoreline.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, Palette, ResolvedRenderSource, landscape::Light,
    world_art_south::chart_origin,
};

pub(super) const MEADOW: [u8; 16] = [
    0xe0, 0xe1, 0xe0, 0xe0, 0xe1, 0xe0, 0xe1, 0xe1, 0xe0, 0xe1, 0xe1, 0xe1, 0xe2, 0xe1, 0xe1, 0xe0,
];
const NATIVE: Palette = [
    [181, 239, 132],
    [165, 222, 115],
    [115, 198, 99],
    [24, 75, 66],
];
pub(super) const PORTAGE: Palette = [
    [177, 230, 139],
    [219, 242, 153],
    [153, 211, 129],
    [121, 187, 118],
];

// Exact bank + atlas region, based on the installed source's current plain
// floor records. A reused numerical glyph in a house, snow bank, rock, grass
// or mixed path does not acquire this treatment.
fn ids(map: &str, bank: &str) -> &'static [u16] {
    match (map.get(..5).unwrap_or(map), bank) {
        ("MnR09", "mn_winter_iron_range") => &[0x02],
        ("MnR10", "mn_iron_descent_thaw") => &[0x87],
        ("MnR12", "mn_winter_gunflint") => &[0x3c],
        ("MnR13", "mn_outdoor_winter_stairs" | "mn_winter_north_shore") => &[0x83],
        ("MnR14", "mn_winter_itasca_trail") => &[0x02],
        ("MnR17", "mn_winter_border_pines") => &[0x01, 0x3c],
        ("MnR17", "mn_winter_border_pines_south") => &[0x01],
        ("MnR20", "mn_tamarack_thaw") => &[0x87],
        ("MnR20", "mn_winter_tamarack") => &[0x02],
        _ if map == "MnBemidji" && bank == "mn_winter_bemidji" => &[0x02],
        _ if map == "MnBemidjiNorthwoods" && bank == "mn_winter_bemidji_northwoods" => &[0x02],
        _ if map == "MnRainyRiverIcefields" && bank == "mn_winter_outdoor" => &[0x3c],
        _ if map == "MnElyShorePass" && bank == "mn_winter_north_shore" => &[0x83],
        _ => &[],
    }
}
// Original private lawn donor indices. Each is fully opaque; the 0xe1
// checkered ground is not encounter grass, whose blades are separate 0xe3.
const FLOOR_INK: [&[u8; 64]; 3] = [
    b"1111111211111211111111121111111121111111111111111111211112111111",
    b"2121211112321212212131211112121121212121121212321111212111121211",
    b"1111111111111211112111111111111111111212112111211111111111111111",
];
fn authentic_lawn(source: &[BattleTransitionTile]) -> bool {
    FLOOR_INK.iter().enumerate().all(|(j, mask)| {
        source.get(0xe0 + j).is_some_and(|t| {
            t.priority_from_row.is_none()
                && t.indices
                    .iter()
                    .zip(mask.iter())
                    .all(|(&i, &v)| i == v - b'0')
        })
    })
}
fn mixed_quadrants(roles: &[String], g: &[u8]) -> [u8; 16] {
    std::array::from_fn(|i| {
        let (x, y) = (i % 4, i / 4);
        let q = y / 2 * 2 + x / 2;
        let a = q / 2 * 8 + q % 2 * 2;
        if roles.get(q).map(String::as_str) == Some("FLOOR")
            && [a, a + 1, a + 4, a + 5]
                .into_iter()
                .all(|j| matches!(g[j], 0xe0..=0xe2))
        {
            g[i]
        } else {
            u8::MAX
        }
    })
}
fn recipe(roles: &[String], layout: &[u8]) -> bool {
    roles.iter().map(String::as_str).eq(["FLOOR"; 4]) && layout == MEADOW
}

#[derive(Clone, Copy)]
enum Style {
    IronLichen,
    LowlandMoss,
    PineLitter,
    BorderSedge,
}
impl Style {
    fn for_map(name: &str) -> Self {
        match name.get(..5).unwrap_or(name) {
            "MnR09" | "MnR10" => Self::IronLichen,
            "MnR12" | "MnR13" => Self::LowlandMoss,
            "MnR20" => Self::BorderSedge,
            _ if name == "MnRainyRiverIcefields" => Self::BorderSedge,
            _ if name == "MnElyShorePass" => Self::LowlandMoss,
            _ => Self::PineLitter,
        }
    }
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    width: i32,
    height: i32,
    approved: Vec<u16>,
    mixed: Vec<[u8; 16]>,
    wooded: Vec<bool>,
    chart: [i32; 2],
    light: Light,
    style: Style,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &[u8],
        source_tiles: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        if ground != Ground::Green
            || !(matches!(
                source.map.attributes.environment.as_deref(),
                Some("ROUTE" | "FOREST")
            ) || (source.map.map_name == "MnBemidji"
                && source.map.attributes.environment.as_deref() == Some("TOWN")))
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let ids = ids(&source.map.map_name, &source.tileset.tileset_id);
        if ids.is_empty()
            || (matches!(
                source.map.map_name.as_str(),
                "MnBemidji" | "MnBemidjiNorthwoods"
            ) && !authentic_lawn(source_tiles))
        {
            return None;
        }
        let approved = ids
            .iter()
            .copied()
            .filter(|&id| {
                layout
                    .get(usize::from(id) * 16..(usize::from(id) + 1) * 16)
                    .zip(tileset_collision_tokens(source.tileset, id))
                    .is_some_and(|(layout, roles)| recipe(roles, layout))
            })
            .collect::<Vec<_>>();
        let mixed = if authentic_lawn(source_tiles) {
            layout
                .chunks_exact(16)
                .enumerate()
                .map(|(id, g)| {
                    if approved.contains(&(id as u16)) {
                        [u8::MAX; 16]
                    } else {
                        tileset_collision_tokens(source.tileset, id as u16)
                            .map_or([u8::MAX; 16], |r| mixed_quadrants(r, g))
                    }
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        if approved.is_empty() && mixed.iter().all(|g| g.iter().all(|&v| v == u8::MAX)) {
            return None;
        }
        let surfaces = super::winter::surfaces(
            &source.tileset.tileset_id,
            &source.art_key.time_of_day,
            source_tiles,
        );
        let wooded = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(id, glyphs)| {
                tileset_collision_tokens(source.tileset, id as u16)
                    .is_some_and(|r| r.iter().map(String::as_str).eq(["WALL"; 4]))
                    && glyphs
                        .iter()
                        .all(|&g| surfaces.get(usize::from(g)).is_some_and(|s| s.tree()))
            })
            .collect();
        Some(Self {
            blocks: &source.map.blocks,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            approved,
            mixed,
            wooded,
            chart: chart_origin(&source.map.map_name),
            light,
            style: Style::for_map(&source.map.map_name),
        })
    }
    fn block(&self, x: i32, y: i32) -> Option<u16> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        self.blocks.get((y * self.width + x) as usize).copied()
    }
    fn meadow(&self, x: i32, y: i32) -> bool {
        self.block(x, y).is_some_and(|v| self.approved.contains(&v))
    }
    fn wood(&self, x: i32, y: i32) -> bool {
        self.block(x, y)
            .is_some_and(|id| self.wooded.get(usize::from(id)).copied().unwrap_or(false))
    }
    fn meadow_glyph(&self, x: i32, y: i32) -> bool {
        let Some(b) = self.block(x.div_euclid(4), y.div_euclid(4)) else {
            return false;
        };
        self.approved.contains(&b)
            || self
                .mixed
                .get(usize::from(b))
                .is_some_and(|g| g[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize] != u8::MAX)
    }
    pub(super) fn draw(
        &self,
        position: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let [x, y] = position;
        // Runtime map owns the coordinates. Exclude borrowed borders, altered
        // dynamic blocks and overlays, even if their numeric ID matches.
        let full = self.approved.contains(&block);
        let i = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        let authentic = if full {
            MEADOW[i] == glyph
        } else {
            self.mixed
                .get(usize::from(block))
                .is_some_and(|g| g[i] == glyph && matches!(glyph, 0xe0..=0xe2))
        };
        if !authentic
            || self.block(x.div_euclid(4), y.div_euclid(4)) != Some(block)
            || tile.priority_from_row.is_some()
        {
            return false;
        }
        let (base, light, moss, deep) = if tile.palette == self.light.illuminate(NATIVE) {
            (1, 0, 2, 3)
        } else if tile.palette == self.light.illuminate(PORTAGE) {
            (0, 1, 2, 3)
        } else {
            return false;
        };
        if !full {
            // The complete adjacent native FLOOR glyphs share the same world
            // contour; only a narrow original verge touches other roles.
            let edges = [
                !self.meadow_glyph(x, y - 1),
                !self.meadow_glyph(x + 1, y),
                !self.meadow_glyph(x, y + 1),
                !self.meadow_glyph(x - 1, y),
            ];
            for (i, value) in tile.indices.iter_mut().enumerate() {
                let (u, v) = ((i % 8) as i32, (i / 8) as i32);
                let wx = (x + self.chart[0]) * 8 + u;
                let wy = (y + self.chart[1]) * 8 + v;
                let d = [v, 7 - u, 7 - v, u]
                    .into_iter()
                    .zip(edges)
                    .filter_map(|(d, e)| e.then_some(d))
                    .min()
                    .unwrap_or(8);
                if d == 0 || d == 1 && hash(wx, wy) % 3 != 0 {
                    continue;
                }
                *value = [base, light, moss, deep][ink(self.style, wx, wy) as usize];
            }
            return true;
        }
        let (mx, my) = (x.div_euclid(4), y.div_euclid(4));
        let sides = [
            !self.meadow(mx, my - 1),
            !self.meadow(mx + 1, my),
            !self.meadow(mx, my + 1),
            !self.meadow(mx - 1, my),
        ];
        let wooded = [
            self.wood(mx, my - 1),
            self.wood(mx + 1, my),
            self.wood(mx, my + 1),
            self.wood(mx - 1, my),
        ];
        for (i, value) in tile.indices.iter_mut().enumerate() {
            let (u, v) = ((i % 8) as i32, (i / 8) as i32);
            let gx = x.rem_euclid(4) * 8 + u;
            let gy = y.rem_euclid(4) * 8 + v;
            let wx = (x + self.chart[0]) * 8 + u;
            let wy = (y + self.chart[1]) * 8 + v;
            let dist = [gy, 31 - gx, 31 - gy, gx];
            let distance = dist
                .into_iter()
                .zip(sides)
                .filter_map(|(d, edge)| edge.then_some(d))
                .min()
                .unwrap_or(32);
            // A frame of original moss would outline every clearing with a
            // rectangle. At a forest edge carry the meadow right to the roots
            // and let the actual branches cast the shadow.
            let under_trees = matches!(self.style, Style::LowlandMoss)
                && dist.into_iter().zip(wooded).any(|(d, tree)| tree && d == distance);
            if !under_trees && (distance < 2 || distance < 6 && hash(wx, wy) % 5 >= distance as u32 - 1) {
                continue;
            }
            let forest = dist
                .into_iter()
                .zip(wooded)
                .enumerate()
                .filter_map(|(side, (d, t))| t.then_some((d, side)))
                .min_by_key(|a| a.0);
            let mut mark = ink(self.style, wx, wy);
            if let Some((d, side)) = forest {
                let along = if side % 2 == 0 { wx } else { wy };
                mark = verge(mark, wx, wy, d, along);
            }
            *value = [base, light, moss, deep][mark as usize];
        }
        true
    }
}

pub(super) fn hash(x: i32, y: i32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x85eb_ca6b) ^ (y as u32).wrapping_mul(0xc2b2_ae35) ^ 0x7149_c1bf;
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}
// Smooth bilinear interpolation of seeded control points. This leaves no
// periodic 8px/metatile boundary and produces flowing contours at north/south
// and east/west chart seams without looking like a generated noise map.
pub(super) fn contour(wx: i32, wy: i32, sx: i32, sy: i32, seed: i32) -> u32 {
    let (cx, cy) = (wx.div_euclid(sx), wy.div_euclid(sy));
    let smooth = |v: i32, t: i32| {
        let n = v * 256 / t;
        ((n * n * (768 - 2 * n)) / 65536) as u32
    };
    let (u, v) = (smooth(wx.rem_euclid(sx), sx), smooth(wy.rem_euclid(sy), sy));
    let at = |x, y| hash(x + seed, y - seed) >> 24;
    let mix = |a, b, n| (a * (256 - n) + b * n + 128) / 256;
    mix(
        mix(at(cx, cy), at(cx + 1, cy), u),
        mix(at(cx, cy + 1), at(cx + 1, cy + 1), u),
        v,
    )
}
/// Position-authored texture: irregular low moss cushions, isolated glints,
/// pine needles and tiny two-leaf litter. The big texture spans several
/// native tiles; no encounter-like tufts, 32px stripe, or grid of repeated
/// sprites. Four familiar source inks are kept exactly, including night.
fn ink(style: Style, wx: i32, wy: i32) -> u8 {
    let (seed, wide, tall, needles, leaves) = match style {
        // Low compact lichen on mineral soil, broad wet moss in the
        // Gunflint, little scattered needles under the border pines,
        // and elongated sedge ground beside the Rainy River.
        Style::IronLichen => (0, 6, 4, 9, 4),
        Style::LowlandMoss => (43, 10, 7, 13, 3),
        Style::PineLitter => (81, 8, 5, 5, 5),
        Style::BorderSedge => (113, 11, 3, 11, 6),
    };
    // Two differently phased continuous contour fields, not a repeating
    // ellipse, radial tuft, or random single-pixel carpet. The large field
    // gives contiguous moss beds and the finer field makes their margins
    // irregular. One section-wide world chart supplies both phases.
    let grain = hash(wx.div_euclid(2), wy.div_euclid(2));
    let broad = contour(wx, wy, wide * 5, tall * 5, seed);
    let detail = contour(wx + 17, wy - 11, wide * 2 + 3, tall * 2 + 5, seed + 401);
    let level = (broad * 3 + detail) / 4;
    let threshold = match style {
        Style::IronLichen => 177,
        Style::LowlandMoss => 150,
        Style::PineLitter => 163,
        Style::BorderSedge => 162,
    };
    if level > threshold + 20 && grain % 7 <= 5 {
        return 2;
    }
    if level > threshold && grain % 7 <= 2 {
        return 2;
    }
    if level > threshold - 18 && level <= threshold + 10 && grain % 5 <= 1 {
        return 1;
    }
    let (px, py) = (wx.div_euclid(13), wy.div_euclid(11));
    let p = hash(px + 701 + seed, py - 913 - seed);
    let dx = wx.rem_euclid(13) - 3 - (p % 7) as i32;
    let dy = wy.rem_euclid(11) - 2 - ((p >> 7) % 6) as i32;
    // Small irregular needle pairs and light leaf corners. Keep very dark
    // needles exceptionally sparse so a floor can't look like a grass patch.
    if p % needles == 0 && ((dx == 0 && dy == 0) || (dx == -1 && dy == 1)) {
        return 3;
    }
    if p % leaves <= 2
        && ((dx == 0 && dy == 0) || (dy == 1 && dx == 1) || (dy == 0 && dx == 1 && p % 3 == 0))
    {
        return 2;
    }
    if p % 3 == 0 && dx == -1 && dy == -1 {
        return 1;
    }
    if grain % 31 == 0 && (wx + 2 * wy).rem_euclid(3) == 0 {
        return 1;
    }
    0
}

// Only the true native woodland edge receives these understated fine litter
// clusters. Bare cliff, path, prop and grass boundaries retain the donor.
fn verge(ink: u8, wx: i32, wy: i32, d: i32, along: i32) -> u8 {
    let taper = 9 + (hash(along.div_euclid(13), 217) % 8) as i32;
    if d < 6 || d >= taper {
        return ink;
    }
    let n = hash(wx.div_euclid(2), wy.div_euclid(2));
    if ink == 0 && (n % 17) < (taper - d).min(6) as u32 {
        return 2;
    }
    if ink == 2 && d < 9 && hash(wx, wy) % 101 == 0 {
        return 3;
    }
    ink
}
#[cfg(test)]
pub(super) fn proof_colors(map: &str, x: i32, y: i32, time: &str) -> Option<[[u8; 3]; 2]> {
    let light = Light::for_time(time)?;
    let chart = chart_origin(map);
    let ink = ink(Style::for_map(map), x + chart[0] * 8, y + chart[1] * 8) as usize;
    Some([
        light.illuminate(NATIVE)[[1, 0, 2, 3][ink]],
        light.illuminate(PORTAGE)[ink],
    ])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn northern_floor_has_real_source_guards_and_nonperiodic_authored_ground() {
        let floor = vec!["FLOOR".to_owned(); 4];
        assert!(recipe(&floor, &MEADOW));
        let mut mixed = floor.clone();
        mixed[3] = "TALL_GRASS".into();
        assert!(!recipe(&mixed, &MEADOW));
        let q = mixed_quadrants(&mixed, &MEADOW);
        assert_eq!(q.iter().filter(|&&g| g == u8::MAX).count(), 4);
        assert_eq!(q[10], u8::MAX);
        assert_eq!(q[11], u8::MAX);
        assert_eq!(q[14], u8::MAX);
        assert_eq!(q[15], u8::MAX);
        assert_eq!(ids("MnRainyRiverIcefields", "mn_winter_outdoor"), &[0x3c]);
        assert_eq!(ids("MnR20C00R00", "mn_winter_tamarack"), &[0x02]);
        let mut fake = MEADOW;
        fake[4] = 6;
        assert!(!recipe(&floor, &fake));
        assert!(ids("MnR09C00R00", "mn_headwaters").is_empty());
        assert!(ids("MnStillrootGrove", "mn_winter_north_shore").is_empty());
        let mut count = [0usize; 4];
        let mut swatches = std::collections::BTreeSet::new();
        for y in 0..192 {
            for x in 0..256 {
                count[ink(Style::PineLitter, x, y) as usize] += 1;
            }
        }
        for y in (0..192).step_by(8) {
            for x in (0..256).step_by(8) {
                swatches.insert(std::array::from_fn::<u8, 64, _>(|i| {
                    ink(Style::PineLitter, x + (i % 8) as i32, y + (i / 8) as i32)
                }));
            }
        }
        assert!(
            count[0] > 30_000 && count[2] > 1200 && count[3] < 600 && count[3] > 20,
            "quiet moss, dark needles sparse {count:?}"
        );
        assert!(
            swatches.len() > 120,
            "actual indices must vary, not a global tint"
        );
        let mut styles = std::collections::BTreeSet::new();
        for style in [
            Style::IronLichen,
            Style::LowlandMoss,
            Style::PineLitter,
            Style::BorderSedge,
        ] {
            styles.insert(
                (0..4096)
                    .map(|i| ink(style, i % 64, i / 64))
                    .collect::<Vec<_>>(),
            );
        }
        assert_eq!(
            styles.len(),
            4,
            "regional grounds must not be a universal repeated texture"
        );
    }
}
