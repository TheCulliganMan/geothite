//! The exposed lake around the beacon and freighter uses the same animated tile
//! as the adjoining cove. The regular building painter supplies its precise
//! background mask, so no imported mural or color-keyed silhouette survives.
use bevy::prelude::{Assets, Image};

use super::super::{RenderedTilesetArt, minnesota_field_ink};
use super::{
    BattleTransitionTile, CLASSIC_SCROLL_TILES_X, Cache, ResolvedRenderSource, cave_pixels, plots,
};

pub(in super::super) struct WaterFrame {
    building: usize,
    pub(in super::super) phase: usize,
    pixels: [[u8; 3]; 64],
    lake: Option<BattleTransitionTile>,
}

impl Cache {
    pub(in super::super) fn beacon_water(
        &self,
        sources: &[ResolvedRenderSource<'_>],
        tilesets: &RenderedTilesetArt,
        images: &Assets<Image>,
        frame: u64,
        duluth: Option<&minnesota_field_ink::Sheet<'_>>,
    ) -> Option<WaterFrame> {
        let (id, building) = self.buildings.iter().enumerate().find(|(id, building)| {
            matches!(
                (building.plot.kind, sources[building.source].map.map_name.as_str()),
                (plots::Kind::Beacon, "MnGrandMarais") | (plots::Kind::OreCarrier, "MnDuluth")
            ) && self.owners.iter().any(|owner| *owner == Some(*id))
        })?;
        let source = &sources[building.source];
        let art = tilesets.cache.get(&source.art_key)?;
        // This is the authenticated open-water metatile of the harbor sheet.
        if art.metatile_layout.get(0x35 * 16) != Some(&0x14) {
            return None;
        }
        let handle = art.tile_handle_at_frame(0x35, 0, 0, frame, false)?;
        let animation = art.animated_tiles.get(&0x14)?;
        let phase = animation.frames.iter().position(|h| *h == handle)?;
        let bytes: &[u8; 256] = images.get(&handle)?.data.as_deref()?.try_into().ok()?;
        let pixels = std::array::from_fn(|i| [bytes[i * 4], bytes[i * 4 + 1], bytes[i * 4 + 2]]);
        let lake = if building.plot.kind == plots::Kind::OreCarrier {
            // Decode the animated frame in its native ramp before applying
            // the same time-of-day and seasonal colors as the adjoining lake.
            let mut tile = art.transition_tiles.get(0x14)?.clone();
            for (ink, rgb) in tile.indices.iter_mut().zip(pixels) {
                if tile.palette[*ink as usize] != rgb
                    && let Some(index) = tile.palette.iter().position(|&color| color == rgb)
                {
                    *ink = index as u8;
                }
            }
            tile.palette = duluth?.tiles.get(0x14)?.palette;
            Some(tile)
        } else {
            None
        };
        Some(WaterFrame {
            building: id,
            phase,
            pixels,
            lake,
        })
    }

    pub(in super::super) fn animate_beacon_water<'a>(
        &self,
        frame: &'a WaterFrame,
        data: &mut [u8],
        tiles: &mut [BattleTransitionTile],
        fields: &mut Vec<minnesota_field_ink::Paint<'a>>,
    ) {
        let columns = CLASSIC_SCROLL_TILES_X as usize;
        for paint in &self.painted {
            if paint.building != frame.building || paint.priority {
                continue;
            }
            let mask = self.buildings[paint.building].cells[paint.offset].water;
            if mask == 0 {
                continue;
            }
            if let Some(wave) = &frame.lake {
                let plot = self.buildings[paint.building].plot;
                let x = plot.x + paint.offset as i32 % plot.width;
                let y = plot.y + paint.offset as i32 / plot.width;
                let field = minnesota_field_ink::Paint::masked_lake(paint.slot, [x, y], mask, wave);
                minnesota_field_ink::blit(std::slice::from_ref(&field), tiles, data);
                fields.push(field);
            }
            let left = paint.slot % columns * 8;
            let top = paint.slot / columns * 8;
            let mut colors = [[0; 3]; 64];
            for (i, color) in colors.iter_mut().enumerate() {
                let offset = ((top + i / 8) * columns * 8 + left + i % 8) * 4;
                let rgb = &mut data[offset..offset + 3];
                if frame.lake.is_none() && mask & (1u64 << i) != 0 {
                    rgb.copy_from_slice(&frame.pixels[i]);
                }
                color.copy_from_slice(rgb);
            }
            cave_pixels::reduce(&colors, &mut tiles[paint.slot]);
        }
    }
}
