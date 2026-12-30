//! Cliff panels where stairs, timber or paths interrupt the native stone.
//! Continue the rock layers only onto the matching parts of each drawing.
use super::super::{place_pixels, route_geology::iron, tileset_collision_tokens};
use super::{BattleTransitionTile, ResolvedRenderSource};
#[derive(Clone, Copy)]
pub(super) enum Part {
    Top,
    Cheek,
    Steps,
}
#[derive(Clone, Copy)]
struct Site {
    x: i32,
    y: i32,
    b: u16,
    steps: Option<usize>,
    layout: [u8; 16],
    roles: [&'static str; 4],
}
const SHORE: [u8; 16] = [
    60, 60, 61, 61, 60, 60, 61, 61, 159, 192, 193, 158, 159, 192, 194, 193,
];
const GRANITE: [u8; 16] = [
    60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 53, 91, 76, 76, 53, 91,
];
const IRON: [u8; 16] = [
    241, 241, 241, 241, 241, 241, 241, 241, 244, 244, 97, 98, 244, 244, 97, 98,
];
const fn site(
    x: i32,
    y: i32,
    b: u16,
    steps: Option<usize>,
    layout: [u8; 16],
    roles: [&'static str; 4],
) -> Site {
    Site {
        x,
        y,
        b,
        steps,
        layout,
        roles,
    }
}
const SHORE_ROLES: [&str; 4] = ["FLOOR", "WALL", "FLOOR", "WALL"];
const FRONT_ROLES: [&str; 4] = ["FLOOR", "FLOOR", "WALL", "FLOOR"];
const FOOT_ROLES: [&str; 4] = ["WALL", "WALL", "FLOOR", "FLOOR"];
const R09: [Site; 7] = [
    site(18, 17, 0x86, Some(2), iron::LEFT, ["FLOOR", "FLOOR", "FLOOR", "WALL"]),
    site(18, 18, 0x89, Some(0), iron::LANDING, SHORE_ROLES),
    site(19, 20, 0x8e, None, iron::SUPPORT, ["FLOOR", "FLOOR", "WALL", "WALL"]),
    site(20, 20, 0x8f, None, iron::MOUTH, ["FLOOR", "FLOOR", "CAVE", "WALL"]),
    site(24, 20, 0x85, Some(3), iron::RIGHT, FRONT_ROLES),
    site(22, 21, 0x8c, None, iron::WEST_FOOT, FOOT_ROLES),
    site(23, 21, 0x8d, None, iron::EAST_FOOT, FOOT_ROLES),
];
const R11A: [Site; 2] = [
    site(12, 2, 0x83, Some(2), SHORE, SHORE_ROLES),
    site(18, 21, 0x83, Some(2), SHORE, SHORE_ROLES),
];
const R11B: [Site; 1] = [site(19, 14, 0x83, Some(2), SHORE, SHORE_ROLES)];
const R13: [Site; 1] = [site(23, 12, 0x8c, Some(3), GRANITE, FRONT_ROLES)];
const R10: [Site; 2] = [
    site(16, 6, 0xa6, Some(3), IRON, FRONT_ROLES),
    site(5, 10, 0xa6, Some(3), IRON, FRONT_ROLES),
];
fn sites(map: &str, bank: &str) -> &'static [Site] {
    match (map, bank) {
        ("MnR09C00R00", "mn_winter_iron_range") => &R09,
        ("MnR11C00R01", "mn_north_shore") => &R11A,
        ("MnR11C00R03", "mn_north_shore") => &R11B,
        ("MnR13C00R00", "mn_outdoor_winter_stairs") => &R13,
        ("MnR10C00R00", "mn_iron_descent_thaw") => &R10,
        _ => &[],
    }
}
pub(super) struct Art {
    sites: Vec<Site>,
    map: String,
    time: String,
    snow: bool,
}
impl Art {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let (w, h) = (
            i32::from(source.map.attributes.width),
            i32::from(source.map.attributes.height),
        );
        let map = &source.map.map_name;
        let sites = sites(map, &source.tileset.tileset_id)
            .iter()
            .copied()
            .filter(|s| {
                s.x < w
                    && s.y < h
                    && source.map.blocks.get((s.y * w + s.x) as usize) == Some(&s.b)
                    && layout.get(usize::from(s.b) * 16..usize::from(s.b) * 16 + 16)
                        == Some(s.layout.as_slice())
                    && tileset_collision_tokens(source.tileset, s.b)
                        .is_some_and(|r| r.iter().map(String::as_str).eq(s.roles))
            })
            .collect::<Vec<_>>();
        if sites.is_empty() {
            return None;
        }
        Some(Self {
            sites,
            map: map.clone(),
            time: source.art_key.time_of_day.clone(),
            snow,
        })
    }
    pub(super) fn part(&self, [x, y]: [i32; 2], b: u16) -> Option<Part> {
        let s = self
            .sites
            .iter()
            .find(|s| s.x == x.div_euclid(4) && s.y == y.div_euclid(4) && s.b == b)?;
        let q = (y.rem_euclid(4) / 2 * 2 + x.rem_euclid(4) / 2) as usize;
        let g = s.layout[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize];
        // The mine's support beams and entrance share walking squares
        // with stone. Its apron also steps inward into the sandy track.
        if s.steps.is_none() {
            return match g {
                0x3c => Some(Part::Top),
                0x3b | 0x3d | 0x4b..=0x4d => Some(Part::Cheek),
                _ => None,
            };
        }
        Some(if s.steps == Some(q) {
            Part::Steps
        } else if s.roles[q] == "FLOOR" {
            Part::Top
        } else {
            Part::Cheek
        })
    }
    pub(super) fn palette(&self) -> Option<[[u8; 3]; 4]> {
        place_pixels::regional_stair_palette(&self.map, self.snow, &self.time)
    }
    pub(super) fn draw(
        &self,
        part: Part,
        [x, y]: [i32; 2],
        tile: &mut BattleTransitionTile,
    ) -> bool {
        if tile.priority_from_row.is_some() || matches!(part, Part::Steps) {
            return false;
        }
        let top = matches!(part, Part::Top);
        let old = tile.clone();
        let mut colors = [[0; 3]; 64];
        for (i, c) in colors.iter_mut().enumerate() {
            let Some(v) = place_pixels::regional_stair_landing_pixel(
                &self.map,
                self.snow,
                &self.time,
                top,
                old.palette[usize::from(old.indices[i])],
                x * 8 + i as i32 % 8,
                y * 8 + i as i32 / 8,
            ) else {
                return false;
            };
            *c = v;
        }
        // The same native four-ink reduction used by ordinary place artwork.
        super::super::cave_pixels::reduce(&colors, tile);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_geological_stair_sites_keep_native_cut_geometry() {
        let rows = sites("MnR11C00R01", "mn_north_shore");
        assert_eq!(rows.len(), 2);
        for s in rows {
            assert_eq!(s.steps.map(|q| s.roles[q]), Some("FLOOR"));
            assert_eq!(s.layout, SHORE);
            assert_eq!(s.roles.iter().filter(|&&r| r == "WALL").count(), 2);
        }
        assert!(sites("MnR11C00R01", "johto").is_empty());
        assert!(sites("MnR11C00R02", "mn_north_shore").is_empty());
    }
}
