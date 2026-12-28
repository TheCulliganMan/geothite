//! Additional native full-forest coverage. This never creates a new tree tile,
//! changes passability, or replaces an interactive tree, mixed prop, water,
//! grass, overhang, or an already-successful specialized regional painter.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, ResolvedRenderSource,
    grove::regional::{self, Stand},
    landscape::Light,
    regional_meadows::salt,
    world_art_south::chart_origin,
};
const LEGACY: [u8; 16] = [
    0x1e, 0x1f, 0x1e, 0x1f, 0x2e, 0x2f, 0x2e, 0x2f, 0x2e, 0x2f, 0x2e, 0x2f, 0x3e, 0x3f, 0x3e, 0x3f,
];
const MODERN: [u8; 16] = [
    0x1e, 0x1f, 0x1e, 0x1f, 0x13, 0x15, 0x13, 0x15, 0x13, 0x15, 0x13, 0x15, 0x3e, 0x3f, 0x3e, 0x3f,
];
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
            | "mn_river_park"
            | "mn_winter_bemidji_northwoods"
    )
}
fn recipe(bank: &str, roles: &[String], g: &[u8]) -> bool {
    if !roles.iter().map(String::as_str).eq(["WALL"; 4]) || g.len() != 16 || !supported(bank) {
        return false;
    }
    g == LEGACY
        || g == MODERN
        || matches!(
            bank,
            "johto"
                | "mn_headwaters"
                | "mn_outdoor_headwaters_stairs"
                | "mn_north_shore"
                | "mn_boundary_safari"
                | "mn_r18_shore"
                | "mn_river_park"
        ) && g.iter().all(|v| matches!(v, 0xf0..=0xfe))
}
// A mixed composition may have one genuinely complete tree quadrant next
// to a preserved log, flower, sign or wall. Its four source glyphs and its
// own collision must all prove a crown; do not ever paint the other quadrant.
fn crown_quadrant(bank: &str, role: &str, g: [u8; 4]) -> bool {
    if role != "WALL" || !supported(bank) {
        return false;
    }
    matches!(
        g,
        [0x1e, 0x1f, 0x2e, 0x2f]
            | [0x2e, 0x2f, 0x3e, 0x3f]
            | [0x1e, 0x1f, 0x13, 0x15]
            | [0x13, 0x15, 0x3e, 0x3f]
    ) || matches!(
        bank,
        "johto"
            | "mn_headwaters"
            | "mn_outdoor_headwaters_stairs"
            | "mn_north_shore"
            | "mn_boundary_safari"
            | "mn_r18_shore"
            | "mn_river_park"
    ) && g.iter().all(|v| matches!(v, 0xf0..=0xfe))
}
fn family(name: &str) -> &str {
    let tail = name.get(name.len().saturating_sub(6)..).unwrap_or("");
    if tail.len() == 6
        && tail.as_bytes()[0] == b'C'
        && tail.as_bytes()[3] == b'R'
        && [1, 2, 4, 5]
            .into_iter()
            .all(|i| tail.as_bytes()[i].is_ascii_digit())
    {
        &name[..name.len() - 6]
    } else {
        name
    }
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    layout: &'a [u8],
    forest: Vec<[bool; 4]>,
    width: i32,
    height: i32,
    chart: [i32; 2],
    salt: i32,
    joins: [bool; 4],
    ground: [u8; 3],
    stand: Stand,
    light: Light,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        colored: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        let name = &source.map.map_name;
        let bank = &source.tileset.tileset_id;
        let env = source.map.attributes.environment.as_deref()?;
        if ground != Ground::Green
            || !name.starts_with("Mn")
            || !matches!(env, "TOWN" | "ROUTE" | "FOREST")
            || !supported(bank)
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let forest = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(id, g)| {
                let roles = tileset_collision_tokens(source.tileset, id as u16);
                if roles.is_some_and(|r| recipe(bank, r, g)) {
                    return [true; 4];
                }
                // Mixed wall/floor eave shapes own a priority layer in the
                // native compositor. Preserve those complete metatiles even
                // if a reused lower glyph resembles a crown.
                if roles.is_some_and(|r| {
                    r.len() == 4
                        && r[0] == "FLOOR"
                        && r[1] == "FLOOR"
                        && r[2..]
                            .iter()
                            .all(|v| v == "WALL" || super::super::priority_collision_token(v))
                }) {
                    return [false; 4];
                }
                std::array::from_fn(|q| {
                    let a = q / 2 * 8 + q % 2 * 2;
                    roles.and_then(|r| r.get(q)).is_some_and(|role| {
                        crown_quadrant(bank, role, [g[a], g[a + 1], g[a + 4], g[a + 5]])
                    })
                })
            })
            .collect::<Vec<_>>();
        if forest.iter().all(|v| !v.contains(&true)) {
            return None;
        }
        // Exposed crown corners use the actual clock-lit native open-lawn backing.
        // On an unusual sheet without that source, the regular forest ground ink is
        // safer than borrowing an unrelated foreground's palette index.
        let ground = colored
            .get(5)
            .filter(|t| {
                t.indices.iter().filter(|&&i| i == 0).count() >= 30
                    && super::regional_meadows::generic_palette(t.palette, light).is_some()
            })
            .map(|t| t.palette[0])
            .unwrap_or(light.illuminate([[181, 239, 132]; 4])[0]);
        let f = family(name);
        let joins = ["north", "east", "south", "west"].map(|dir| {
            source.map.attributes.connections.iter().any(|c| {
                c.direction.eq_ignore_ascii_case(dir) && c.offset == 0 && family(&c.target_map) == f
            })
        });
        Some(Self {
            blocks: &source.map.blocks,
            layout,
            forest,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            chart: chart_origin(name),
            salt: salt(name),
            joins,
            ground,
            stand: Stand::for_map(name, env),
            light,
        })
    }
    fn is_forest(&self, x: i32, y: i32) -> bool {
        let (w, h) = (self.width * 2, self.height * 2);
        if y < 0 && !self.joins[0]
            || x >= w && !self.joins[1]
            || y >= h && !self.joins[2]
            || x < 0 && !self.joins[3]
        {
            return false;
        }
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        self.blocks
            .get((y / 2 * self.width + x / 2) as usize)
            .and_then(|&b| self.forest.get(usize::from(b)))
            .is_some_and(|r| r[(y % 2 * 2 + x % 2) as usize])
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        t: &mut BattleTransitionTile,
    ) -> bool {
        let (a, b) = (x.div_euclid(4), y.div_euclid(4));
        if a < 0
            || b < 0
            || a >= self.width
            || b >= self.height
            || t.priority_from_row.is_some()
            || !self.is_forest(x.div_euclid(2), y.div_euclid(2))
            || self.blocks.get((b * self.width + a) as usize) != Some(&block)
            || self
                .layout
                .get(usize::from(block) * 16 + (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize)
                != Some(&glyph)
        {
            return false;
        }
        let chart = self.chart;
        regional::draw(
            t,
            x + chart[0],
            y + chart[1],
            self.stand,
            self.salt,
            |u, v| self.is_forest(u - chart[0] / 2, v - chart[1] / 2),
        );
        t.palette = self.light.illuminate(t.palette);
        t.palette[0] = self.ground;
        true
    }
}
#[cfg(test)]
pub(super) fn proof_palette(map: &str, env: &str, time: &str) -> Option<[[u8; 3]; 4]> {
    Some(Light::for_time(time)?.illuminate(Stand::for_map(map, env).inks()))
}
#[cfg(test)]
pub(super) fn proof_source(bank: &str, roles: &[String], layout: &[u8]) -> bool {
    recipe(bank, roles, layout)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_real_whole_forest_canopy_qualifies() {
        let wall = vec!["WALL".to_owned(); 4];
        assert!(recipe("johto", &wall, &LEGACY));
        assert!(recipe("mn_north_shore", &wall, &[0xf8; 16]));
        assert!(!recipe("johto", &wall, &[0xe0; 16]));
        assert!(crown_quadrant("johto", "WALL", [0xf8, 0xf9, 0xfc, 0xfd]));
        assert!(!crown_quadrant("johto", "FLOOR", [0xf8, 0xf9, 0xfc, 0xfd]));
        assert!(!crown_quadrant("johto", "WALL", [0xf8, 3, 0xfc, 0xfd]));
        let mut grass = wall;
        grass[0] = "HEADBUTT_TREE".into();
        assert!(!recipe("johto", &grass, &LEGACY));
        assert!(!recipe("cave", &vec!["WALL".into(); 4], &LEGACY));
    }
}
