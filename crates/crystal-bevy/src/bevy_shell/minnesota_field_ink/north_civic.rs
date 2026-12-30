//! Native seasonal municipal streets and woodland edges. Every new painted
//! face remains the original map's exact FLOOR/solid forest geometry.
//! Grand Rapids uses timber-mill stone, a real slate river pier and a saw
//! medallion; International Falls has a granite weather-station plaza.
use super::landscape::Light;
use super::scenery::Field;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource, lakeside};
use crate::bevy_shell::tileset_collision_tokens;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Town {
    Rapids,
    Falls,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Surface {
    Mill,
    Granite,
    Timber,
    Pier,
}
const RAPIDS_LAWN: [u8; 16] = [
    224, 225, 224, 224, 225, 224, 225, 225, 224, 225, 225, 225, 226, 225, 225, 224,
];
const FALLS_LAWN: [u8; 16] = [
    96, 97, 96, 96, 97, 96, 97, 97, 96, 97, 97, 97, 98, 97, 97, 96,
];
const RAPIDS_FOREST: [u8; 16] = [
    227, 228, 227, 228, 229, 230, 229, 230, 229, 230, 229, 230, 231, 232, 231, 232,
];
const FALLS_FOREST: [u8; 16] = [
    99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114,
];

pub(super) struct Art<'a> {
    field: Field<'a>,
    town: Town,
    light: Light,
    snow: bool,
    donor: Vec<BattleTransitionTile>,
    forest: Option<u16>,
}
fn whole(source: &ResolvedRenderSource<'_>, block: u16, role: &str) -> bool {
    tileset_collision_tokens(source.tileset, block)
        .is_some_and(|c| c.len() == 4 && c.iter().all(|x| x == role))
}
fn field_style(town: Town, x: i32, y: i32, b: u16) -> Option<Surface> {
    use Surface::*;
    match town {
        Town::Rapids => {
            if (0x80..=0x82).contains(&b) && (24..=27).contains(&x) && (34..=39).contains(&y) {
                return Some(Pier);
            }
            if b == 6 && (34..=35).contains(&y) && (20..=39).contains(&x) {
                return Some(Timber);
            }
            if !matches!(b, 1 | 6) {
                return None;
            }
            if ((8..=41).contains(&x) && (12..=13).contains(&y))
                || ((12..=39).contains(&x) && (18..=19).contains(&y))
                || ((18..=19).contains(&x) || (28..=29).contains(&x)) && (12..=23).contains(&y)
            {
                Some(Mill)
            } else {
                None
            }
        }
        Town::Falls => {
            if !matches!(b, 1 | 6) {
                return None;
            }
            if (32..=45).contains(&x) && (10..=23).contains(&y) {
                Some(Granite)
            } else {
                None
            }
        }
    }
}
fn colors(surface: Surface, snow: bool) -> Palette {
    use Surface::*;
    match (surface, snow) {
        (Mill, false) => [
            [243, 217, 169],
            [189, 157, 121],
            [150, 119, 93],
            [100, 82, 74],
        ],
        (Granite, false) => [
            [241, 234, 202],
            [183, 195, 189],
            [145, 163, 166],
            [91, 117, 133],
        ],
        (Timber, false) => [
            [238, 194, 140],
            [193, 145, 99],
            [151, 104, 78],
            [99, 77, 68],
        ],
        (Pier, false) => [
            [208, 218, 207],
            [163, 174, 172],
            [123, 142, 151],
            [67, 95, 114],
        ],
        (Mill, true) => [
            [241, 249, 253],
            [207, 224, 235],
            [171, 190, 203],
            [112, 143, 166],
        ],
        (Granite, true) => [
            [245, 251, 255],
            [215, 232, 242],
            [174, 198, 213],
            [108, 144, 169],
        ],
        (Timber, true) => [
            [235, 247, 251],
            [201, 219, 228],
            [170, 179, 185],
            [113, 125, 142],
        ],
        (Pier, true) => [
            [238, 249, 255],
            [201, 222, 234],
            [149, 181, 202],
            [86, 125, 153],
        ],
    }
}
fn noise(x: i32, y: i32) -> i32 {
    (x.wrapping_mul(167) ^ y.wrapping_mul(79)).rem_euclid(37)
}
fn texture(surface: Surface, x: i32, y: i32) -> u8 {
    use Surface::*;
    match surface {
        Mill => {
            let row = y.div_euclid(8);
            let u = (x + row.rem_euclid(2) * 8).rem_euclid(16);
            let v = y.rem_euclid(8);
            if u == 15 || v == 7 {
                3
            } else if u == 0 || v == 0 {
                0
            } else if noise(x, y) == 4 || (row + x.div_euclid(16)).rem_euclid(5) == 1 {
                2
            } else {
                1
            }
        }
        Granite | Pier => {
            let (w, h) = if surface == Pier { (16, 12) } else { (24, 12) };
            let row = y.div_euclid(h);
            let u = (x + row.rem_euclid(2) * w / 2).rem_euclid(w);
            let v = y.rem_euclid(h);
            if u == w - 1 || v == h - 1 {
                3
            } else if u == 0 || v == 0 {
                0
            } else if noise(x, y) <= 1 || (row + x.div_euclid(w)).rem_euclid(5) == 2 {
                2
            } else {
                1
            }
        }
        Timber => {
            let row = y.div_euclid(5);
            let u = (x + row.rem_euclid(2) * 16).rem_euclid(32);
            let v = y.rem_euclid(5);
            if v == 4 || u == 31 {
                3
            } else if v == 0 {
                0
            } else if u == 1 || noise(x, y) < 2 {
                2
            } else {
                1
            }
        }
    }
}
fn emblem(town: Town, x: i32, y: i32, center: [i32; 2]) -> Option<u8> {
    let dx = x - center[0] * 16;
    let dy = y - center[1] * 16;
    let r = dx * dx + dy * dy;
    if r > 13 * 13 {
        return None;
    }
    if r >= 12 * 12 {
        return Some(3);
    }
    if r >= 10 * 10 {
        return Some(if (dx + dy).rem_euclid(4) == 0 { 3 } else { 0 });
    }
    match town {
        // An eight-tooth saw seal, inset brass and burnt-wood hub.
        Town::Rapids => {
            let a = dx.abs();
            let b = dy.abs();
            if r <= 7 {
                Some(3)
            } else if r < 35 {
                Some(0)
            } else if a <= 2 || b <= 2 || (a - b).abs() <= 1 {
                Some(0)
            } else {
                Some(2)
            }
        }
        // Weather station compass: cardinal points longer than diagonals.
        Town::Falls => {
            let a = dx.abs();
            let b = dy.abs();
            if (b < 10 && a <= (10 - b) / 3) || (a < 10 && b <= (10 - a) / 3) {
                Some(if dx < 0 || dy < 0 { 3 } else { 0 })
            } else if (a - b).abs() <= 1 && a + b < 10 {
                Some(2)
            } else {
                Some(1)
            }
        }
    }
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &[u8],
        tiles: &[BattleTransitionTile],
        snow: bool,
    ) -> Option<Self> {
        let (town, lawn, forest, base, tree) = match (
            source.map.map_name.as_str(),
            source.tileset.tileset_id.as_str(),
        ) {
            ("MnGrandRapids", "mn_winter_grand_rapids") => {
                (Town::Rapids, 2, 5, RAPIDS_LAWN, RAPIDS_FOREST)
            }
            ("MnInternationalFalls", "mn_international_falls") => {
                (Town::Falls, 0x80, 0x81, FALLS_LAWN, FALLS_FOREST)
            }
            _ => return None,
        };
        if source.map.attributes.environment.as_deref() != Some("TOWN")
            || !whole(source, lawn, "FLOOR")
        {
            return None;
        }
        let drawing = layout.get(lawn as usize * 16..lawn as usize * 16 + 16)?;
        if drawing != base {
            return None;
        }
        let donor = drawing
            .iter()
            .map(|&g| tiles.get(g as usize).cloned())
            .collect::<Option<Vec<_>>>()?;
        let forest = (whole(source, forest, "WALL")
            && layout
                .get(forest as usize * 16..forest as usize * 16 + 16)
                .is_some_and(|d| d == tree))
        .then_some(forest);
        Some(Self {
            field: Field {
                map: source.map,
                tileset: source.tileset,
            },
            town,
            light: Light::for_time(&source.art_key.time_of_day)?,
            snow,
            donor,
            forest,
        })
    }
    fn surface(&self, x: i32, y: i32) -> Option<Surface> {
        if self.field.cell(x, y) != Some("FLOOR") {
            return None;
        }
        field_style(self.town, x, y, self.field.block(x, y)?)
    }
    pub(super) fn trees(
        &self,
        at: [i32; 2],
        block: u16,
        tile: &mut BattleTransitionTile,
    ) -> Option<lakeside::Tile> {
        if Some(block) != self.forest || self.field.cell(at[0] / 2, at[1] / 2) != Some("WALL") {
            return None;
        }
        Some(lakeside::draw(tile, at, self.light, self.snow, |x, y| {
            self.field.block(x, y) == Some(block)
        }))
    }

    pub(super) fn draw(
        &self,
        [u, v]: [i32; 2],
        block: u16,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let (x, y) = (u.div_euclid(2), v.div_euclid(2));
        if self.field.cell(x, y) != Some("FLOOR") || tile.priority_from_row.is_some() {
            return false;
        }
        // Native block 7 was deliberately drawn with winter tracks. Its
        // movement quadrants are FLOOR in both towns, so the exact same
        // unmarked native lawn backing replaces it only in a live thaw.
        if block == 7 && !self.snow {
            let phase = (v.rem_euclid(4) * 4 + u.rem_euclid(4)) as usize;
            tile.palette = self.donor[phase].palette;
            tile.indices = self.donor[phase].indices;
            return true;
        }
        let Some(surface) = self.surface(x, y) else {
            return false;
        };
        let sides = [
            self.surface(x - 1, y),
            self.surface(x + 1, y),
            self.surface(x, y - 1),
            self.surface(x, y + 1),
        ];
        let center = match self.town {
            Town::Rapids => [22, 13],
            Town::Falls => [39, 15],
        };
        let mark = (center[0] - 1..=center[0]).all(|cx| {
            (center[1] - 1..=center[1])
                .all(|cy| self.surface(cx, cy) == Some(surface) && !self.field.reserved(cx, cy))
        });
        tile.palette = self.light.illuminate(colors(surface, self.snow));
        tile.indices = std::array::from_fn(|i| {
            let px = u * 8 + (i % 8) as i32;
            let py = v * 8 + (i / 8) as i32;
            if mark && let Some(ink) = emblem(self.town, px, py, center) {
                return ink;
            }
            let a = px.rem_euclid(16);
            let b = py.rem_euclid(16);
            let edge = [a, 15 - a, b, 15 - b]
                .into_iter()
                .zip(sides)
                .filter(|(_, s)| *s != Some(surface))
                .map(|(d, _)| d)
                .min()
                .unwrap_or(16);
            if edge == 0 {
                return 3;
            }
            if edge == 1 {
                return 0;
            }
            texture(surface, px, py)
        });
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn civic_materials_are_scoped_and_leave_source_warps_lawn_and_habitat() {
        assert_eq!(field_style(Town::Rapids, 22, 13, 1), Some(Surface::Mill));
        assert_eq!(field_style(Town::Rapids, 25, 35, 0x80), Some(Surface::Pier));
        assert_eq!(field_style(Town::Rapids, 25, 35, 6), Some(Surface::Timber));
        assert_eq!(field_style(Town::Falls, 39, 15, 1), Some(Surface::Granite));
        for id in [2, 3, 4, 7, 0x1a, 0x35, 0x45, 0x81] {
            assert_eq!(field_style(Town::Falls, 39, 15, id), None);
        }
        assert_ne!(colors(Surface::Mill, false), colors(Surface::Mill, true));
        assert_eq!(emblem(Town::Rapids, 22 * 16 + 20, 13 * 16, [22, 13]), None);
        let center = [22, 13];
        assert_ne!(
            emblem(Town::Rapids, 22 * 16 + 6, 13 * 16 + 4, center),
            emblem(Town::Falls, 22 * 16 + 6, 13 * 16 + 4, center)
        );
    }
}
