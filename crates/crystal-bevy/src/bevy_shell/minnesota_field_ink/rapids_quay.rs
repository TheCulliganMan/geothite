use super::{BattleTransitionTile, ResolvedRenderSource, landscape::Light};
use crate::bevy_shell::tileset_collision_tokens;
use crystal_render_api::rapids_quay as q;
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    layout: &'a [u8],
    light: Light,
    snow: bool,
    valid: Vec<bool>,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        snow: bool,
    ) -> Option<Self> {
        if source.map.map_name != q::MAP
            || source.tileset.tileset_id != q::BANK
            || source.map.attributes.width != 24
            || source.map.attributes.height != 24
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let valid = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(i, a)| {
                q::recipe(i as u16).is_some_and(|(exact, mask)| {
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
            blocks: &source.map.blocks,
            layout,
            light,
            snow,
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
        let Some(deck) = q::site(q::MAP, q::BANK, x, y, b, g.into()) else {
            return false;
        };
        let i = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        if self
            .blocks
            .get((y.div_euclid(4) * 24 + x.div_euclid(4)) as usize)
            != Some(&b)
            || self.layout.get(b as usize * 16 + i) != Some(&g)
            || !self.valid.get(b as usize).copied().unwrap_or(false)
            || t.priority_from_row.is_some()
        {
            return false;
        }
        t.palette = self.light.illuminate(q::palette(deck, self.snow));
        t.indices =
            std::array::from_fn(|i| q::ink(deck, x * 8 + (i % 8) as i32, y * 8 + (i / 8) as i32));
        true
    }
}
