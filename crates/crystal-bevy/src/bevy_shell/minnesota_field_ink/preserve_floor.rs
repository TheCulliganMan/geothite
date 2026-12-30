//! Moss, pine duff and the worn soil of the canoe trails. The same inks
//! carry through the clear pixels under encounter grass and small props.

use super::landscape::Light;
use super::northern_floor::contour;
use super::{BattleTransitionTile, Fill, Ground, Paint, ResolvedRenderSource, world_art_south};

pub(super) struct Floor {
    origin: [i32; 2],
    underlay: BattleTransitionTile,
    shore: bool,
}

impl Floor {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        ground: Ground,
        meadow: &BattleTransitionTile,
    ) -> Option<Self> {
        let map = &source.map.map_name;
        let shore = map.starts_with("MnR11C") && source.tileset.tileset_id == "mn_north_shore";
        let preserve = map.starts_with("MnBoundarySafariC")
            && source.tileset.tileset_id == "mn_boundary_safari";
        if !(shore || preserve)
            || ground != Ground::Green
            || !matches!(Light::for_time(&source.art_key.time_of_day), Some(Light::Day))
            || meadow.palette[..2] != [[181, 239, 132], [165, 222, 115]]
        {
            return None;
        }
        let mut underlay = meadow.clone();
        underlay.palette = if shore {
            [[145, 190, 126], [123, 171, 112], [83, 140, 100], [33, 74, 57]]
        } else {
            [[148, 190, 114], [135, 178, 104], [89, 144, 83], [33, 74, 57]]
        };
        Some(Self {
            origin: world_art_south::chart_origin(map),
            underlay,
            shore,
        })
    }

    pub(super) fn finish<'a>(
        &'a self,
        [x, y]: [i32; 2],
        glyph: u8,
        frame: &mut BattleTransitionTile,
        paint: &mut Paint<'a>,
    ) {
        if let Fill::Meadow(ink, _) = paint.fill {
            paint.fill = Fill::Meadow(ink, &self.underlay);
        } else if !matches!(paint.fill, Fill::Tile) {
            return;
        }

        // Carry cloud-sized patches of sun and shade across the 8px grid.
        // Limit the change to the resolved native daytime pigments.
        let light = contour(x + self.origin[0], y + self.origin[1], 11, 7, 43);
        let bias = (light as i32 - 128) / 9;
        let lit = |[r, g, b]: [u8; 3]| {
            [r, g, b].map(|ink| (i32::from(ink) + bias) as u8)
        };
        for ink in &mut frame.palette {
            *ink = match *ink {
                [181, 239, 132] if self.shore => lit([145, 190, 126]),
                [165, 222, 115] if self.shore => lit([123, 171, 112]),
                [115, 198, 99] if self.shore => lit([83, 140, 100]),
                [115, 206, 82] if self.shore => lit([81, 153, 98]),
                [255, 247, 206] if self.shore && glyph == 6 => lit([226, 204, 163]),
                [231, 214, 173] if self.shore && glyph == 6 => lit([194, 162, 137]),
                [148, 123, 107] if self.shore && glyph == 6 => lit([127, 100, 91]),
                [181, 239, 132] => lit([148, 190, 114]),
                [165, 222, 115] => lit([132, 174, 102]),
                [115, 198, 99] => lit([93, 146, 88]),
                [115, 206, 82] => lit([93, 168, 85]),
                [49, 132, 74] => lit([43, 115, 75]),
                [255, 247, 206] if glyph == 6 => lit([220, 198, 149]),
                [231, 214, 173] if glyph == 6 => lit([199, 174, 127]),
                [148, 123, 107] if glyph == 6 => lit([121, 99, 79]),
                other => other,
            };
        }
    }
}
