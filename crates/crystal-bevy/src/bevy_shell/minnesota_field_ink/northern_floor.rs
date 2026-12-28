//! Clear northern ground craft. The same source snowfield is reused in eight
//! different route banks; in clear weather its repeating 32px diagonal grain
//! is conspicuous. Draw continuous little moss islands and pine-needle beds
//! only in the exact all-FLOOR recipe, not encounter grass or shoreline.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, Palette, ResolvedRenderSource, landscape::Light,
    world_art_south::chart_origin,
};

const MEADOW: [u8; 16] = [
    0xe0, 0xe1, 0xe0, 0xe0, 0xe1, 0xe0, 0xe1, 0xe1, 0xe0, 0xe1, 0xe1, 0xe1, 0xe2, 0xe1, 0xe1, 0xe0,
];
const NATIVE: Palette = [
    [181, 239, 132],
    [165, 222, 115],
    [115, 198, 99],
    [24, 75, 66],
];
const PORTAGE: Palette = [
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
        _ if map == "MnElyShorePass" && bank == "mn_winter_north_shore" => &[0x83],
        _ => &[],
    }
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
    chart: [i32; 2],
    light: Light,
    style: Style,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &[u8],
        ground: Ground,
    ) -> Option<Self> {
        if ground != Ground::Green
            || !matches!(
                source.map.attributes.environment.as_deref(),
                Some("ROUTE" | "FOREST")
            )
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let approved = ids(&source.map.map_name, &source.tileset.tileset_id)
            .iter()
            .copied()
            .filter(|&id| {
                layout
                    .get(usize::from(id) * 16..(usize::from(id) + 1) * 16)
                    .zip(tileset_collision_tokens(source.tileset, id))
                    .is_some_and(|(layout, roles)| recipe(roles, layout))
            })
            .collect::<Vec<_>>();
        if approved.is_empty() {
            return None;
        }
        Some(Self {
            blocks: &source.map.blocks,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            approved,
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
        if !self.approved.contains(&block)
            || self.block(x.div_euclid(4), y.div_euclid(4)) != Some(block)
            || MEADOW[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize] != glyph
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
        let (mx, my) = (x.div_euclid(4), y.div_euclid(4));
        let sides = [
            !self.meadow(mx, my - 1),
            !self.meadow(mx + 1, my),
            !self.meadow(mx, my + 1),
            !self.meadow(mx - 1, my),
        ];
        for (i, value) in tile.indices.iter_mut().enumerate() {
            let (u, v) = ((i % 8) as i32, (i / 8) as i32);
            let gx = x.rem_euclid(4) * 8 + u;
            let gy = y.rem_euclid(4) * 8 + v;
            let wx = (x + self.chart[0]) * 8 + u;
            let wy = (y + self.chart[1]) * 8 + v;
            let distance = [gy, 31 - gx, 31 - gy, gx]
                .into_iter()
                .zip(sides)
                .filter_map(|(d, edge)| edge.then_some(d))
                .min()
                .unwrap_or(32);
            // The old exact donor pigment/indices meet every mixed block at
            // the verge. Across the interior of joined meadow blocks there is
            // no per-metatile phase or repeated square boundary.
            if distance < 2 || distance < 6 && hash(wx, wy) % 5 >= distance as u32 - 1 {
                continue;
            }
            *value = [base, light, moss, deep][ink(self.style, wx, wy) as usize];
        }
        true
    }
}

fn hash(x: i32, y: i32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x85eb_ca6b) ^ (y as u32).wrapping_mul(0xc2b2_ae35) ^ 0x7149_c1bf;
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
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
    let (sx, sy) = (wx.div_euclid(36), wy.div_euclid(32));
    let t = hash(sx + seed, sy - seed);
    let x = wx.rem_euclid(36) - 12 - (t % 13) as i32;
    let y = wy.rem_euclid(32) - 11 - ((t >> 8) % 11) as i32;
    let rx = wide + ((t >> 16) % 4) as i32;
    let ry = tall + ((t >> 21) % 3) as i32;
    let bend = y + x / 4 - ((t >> 28) % 3) as i32;
    let shape = x * x * ry * ry + bend * bend * rx * rx;
    let edge = rx * rx * ry * ry;
    let grain = hash(wx.div_euclid(2), wy.div_euclid(2));
    // One low moss cushion lies partly in the shade of nearby needles;
    // another sunlit cushion is only hinted at through flecks.
    if t % 5 != 0 && shape < edge + (grain % 49) as i32 * ry {
        if shape < edge / 2 && grain % 5 <= 2 {
            return 2;
        }
        if grain % 7 == 0 {
            return 1;
        }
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
            count[0] > 36_000 && count[2] > 1200 && count[3] < 600 && count[3] > 20,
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
