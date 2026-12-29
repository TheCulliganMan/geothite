//! Place the regional field sprite in each authenticated Loobit wake.
//! The source mosaic already depicts Loobit if sprite art is unavailable.
use std::cell::OnceCell;

use super::{BattleTransitionTile, landscape::Light};
use crate::bevy_shell::{cave_pixels, pokemon_overworld_art};

#[derive(Default)]
pub(in crate::bevy_shell) struct Loobit {
    sheet: OnceCell<Option<image::RgbaImage>>,
}

impl Loobit {
    pub(in crate::bevy_shell) fn paint(
        &self,
        part: usize,
        assets: &crystal_assets::AssetRoot,
        bank: &str,
        time: &str,
        tile: &mut BattleTransitionTile,
        data: &mut [u8],
    ) {
        let Some(sheet) = self
            .sheet
            .get_or_init(|| pokemon_overworld_art::walker(assets, "LOOBIT", false))
            .as_ref()
        else {
            return;
        };
        // These tiles no longer match the water bank after compositing.
        // Resolve its field colors first, including the winter shoreline.
        let light = Light::for_time(time).unwrap_or(Light::Day);
        let water = if time == "dark" {
            None
        } else if super::seasonal_palette::is_winter(bank) {
            Some(light.illuminate(super::winter::WATER))
        } else {
            super::field_palette(super::Pattern::Other, tile.palette, time)
        }
        .unwrap_or(tile.palette);

        let (left, top, margin, width, height, wake) = if part < 6 {
            (part % 3 * 8, part / 3 * 8, 4, 16, 14, 10)
        } else {
            ((part - 6) * 8, 0, 3, 10, 8, 5)
        };
        let pixels = std::array::from_fn(|i| {
            let x = left + i % 8;
            let y = top + i / 8;
            // East-facing side frame with the feet below the water.
            if (margin..margin + width).contains(&x) && y < height {
                let col = (x - margin) * 16 / width;
                let row = y * 14 / height;
                use crystal_assets::minnesota_small_sprite::FieldPose;
                let profile = FieldPose::Rest.frame(2) as u32 * 16;
                let [r, g, b, a] = sheet.get_pixel(15 - col as u32, profile + row as u32).0;
                if a != 0 {
                    return light.illuminate([[r, g, b]; 4])[0];
                }
            }
            // Keep the native wake but remove all of the previous silhouette.
            water[if y >= wake {
                tile.indices[i] as usize
            } else {
                2
            }]
        });
        for (dst, rgb) in data.chunks_exact_mut(4).zip(pixels) {
            dst[..3].copy_from_slice(&rgb);
        }
        cave_pixels::reduce(&pixels, tile);
    }
}
