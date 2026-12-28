//! Native mineral cap material, matching the voxel palette and chart grain.
use super::{BattleTransitionTile, ResolvedRenderSource, landscape::Light};
use crate::bevy_shell::tileset_collision_tokens;
use crystal_render_api::shore_terrace::{self, Stone};
pub(super) struct Art<'a> {
    map: &'a str,
    bank: &'a str,
    blocks: &'a [u16],
    layout: &'a [u8],
    width: i32,
    height: i32,
    stone: Stone,
    snow: bool,
    light: Light,
    valid: Vec<bool>,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        snow: bool,
    ) -> Option<Self> {
        let map = source.map.map_name.as_str();
        let bank = source.tileset.tileset_id.as_str();
        let stone = shore_terrace::owner(map, bank)?;
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let valid = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(i, a)| {
                shore_terrace::recipe(map, bank, i as u16).is_some_and(|(exact, mask)| {
                    a == exact
                        && tileset_collision_tokens(source.tileset, i as u16).is_some_and(|r| {
                            (0..16).all(|k| {
                                mask & (1 << k) == 0
                                    || r.get(k / 8 * 2 + k % 4 / 2).is_some_and(|v| v == "FLOOR")
                            })
                        })
                })
            })
            .collect();
        Some(Self {
            map,
            bank,
            blocks: &source.map.blocks,
            layout,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            stone,
            snow,
            light,
            valid,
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
        let (u, v) = (x.rem_euclid(4) as u8, y.rem_euclid(4) as u8);
        if bx < 0
            || by < 0
            || bx >= self.width
            || by >= self.height
            || self.blocks.get((by * self.width + bx) as usize) != Some(&b)
            || self
                .layout
                .get(b as usize * 16 + v as usize * 4 + u as usize)
                != Some(&g)
            || !self.valid.get(b as usize).copied().unwrap_or(false)
            || t.priority_from_row.is_some()
            || !shore_terrace::cap(self.map, self.bank, b, u, v, g.into())
        {
            return false;
        }
        let [cx, cy] = super::world_art_south::chart_origin(self.map);
        t.palette = self
            .light
            .illuminate(shore_terrace::palette(self.stone, self.snow));
        t.indices = std::array::from_fn(|i| {
            shore_terrace::ink(
                self.stone,
                (x + cx) * 8 + (i % 8) as i32,
                (y + cy) * 8 + (i / 8) as i32,
                self.snow,
            )
        });
        true
    }
}
