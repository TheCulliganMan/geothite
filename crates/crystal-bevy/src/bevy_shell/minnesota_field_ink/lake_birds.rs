//! The Headwaters scenery pack bakes pairs of water birds into the lake.
//! Substitute the field sprite while loading the sheet so the placements,
//! collision and the underlying pack stay intact.
use std::cell::OnceCell;

use super::{BattleTransitionTile, landscape::Light};
use crate::bevy_shell::{cave_pixels, pokemon_overworld_art};

// Exact row-major 2bpp drawings from scenery-v01/landscapes.json:
// diving-loon (3 by 2) then loon-chick (2 by 1). Tile IDs vary by bank.
const DRAWINGS: [u128; 8] = [
    0xaaaa_aaaa_aaaa_aaaa_aaaa_aaaa_aabf_aff1,
    0xaaaa_aaaa_aaab_aaab_aaab_aaaf_fffc_cccf,
    0xaaaa_ffaa_f7ea_ffff_c3ea_ffaa_3eaa_feaa,
    0xabcc_aaff_02a0_a955_aa82_aaaa_a02a_aaaa,
    0xcd3f_ffff_0002_5555_a55a_aa82_aaaa_aaaa,
    0xfeaa_caaa_a802_56aa_80aa_aaaa_a82a_aaaa,
    0xaaaa_aaaa_aaaa_afff_ab7f_0a00_a555_aaaa,
    0xaaaa_bfaa_dffa_ceaa_f2aa_0a02_55aa_aaaa,
];

#[derive(Default)]
pub(in crate::bevy_shell) struct LakeBirds {
    sheet: OnceCell<Option<image::RgbaImage>>,
}

impl LakeBirds {
    pub(in crate::bevy_shell) fn paint(
        &self,
        assets: &crystal_assets::AssetRoot,
        bank: &str,
        time: &str,
        tile: &mut BattleTransitionTile,
        data: &mut [u8],
    ) {
        let key = tile
            .indices
            .iter()
            .fold(0_u128, |bits, &ink| (bits << 2) | u128::from(ink));
        let Some(part) = DRAWINGS.iter().position(|&drawing| drawing == key) else {
            return;
        };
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
