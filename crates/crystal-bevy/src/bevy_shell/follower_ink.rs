//! Classic companions get more texels inside the same one-tile footprint.
//! The original pose determines every contour and marking. The local pack
//! determines the colors, including the shiny variant.

use anyhow::{Result, ensure};
use bevy::image::ImageSampler;
use bevy::prelude::{Assets, Image, Vec2};
use crystal_assets::AssetRoot;
use image::{ImageFormat, Rgba, RgbaImage};

use super::{Palette, SpriteArt, SpriteFrame, TILE_SIZE, moving_sprite_art, pokemon_overworld_art};

const SIZE: usize = 48;
const SHEETS: &[(&str, &[&str], &[u8])] = include!(concat!(env!("OUT_DIR"), "/follower_poses.rs"));

pub(super) struct Poses {
    pub(super) regular: SpriteArt,
    pub(super) opposite: [Option<SpriteFrame>; 2],
}

pub(super) fn load(
    root: &AssetRoot,
    token: &str,
    bank: &str,
    images: &mut Assets<Image>,
) -> Result<Option<Poses>> {
    let Ok(index) = SHEETS.binary_search_by_key(&token, |&(name, ..)| name) else {
        return Ok(None);
    };
    let (_, banks, png) = SHEETS[index];
    let Some((_, palette)) = pokemon_overworld_art::read_source(root, bank, Some(banks))? else {
        return Ok(None);
    };
    // A one- or two-ink icon cannot supply the full set of markings.
    if palette[1..3].contains(&palette[3]) || palette[1] == palette[2] {
        return Ok(None);
    }
    let sheet = image::load_from_memory_with_format(png, ImageFormat::Png)?.into_luma8();
    ensure!(
        sheet.dimensions() == (SIZE as u32, 6 * SIZE as u32),
        "invalid {token} pose sheet"
    );
    let frames = sheet.as_raw().as_chunks::<{ SIZE * SIZE }>().0;
    let mut sprite = |index: usize, reflection| {
        let pixels = paint(&frames[index], &palette, reflection);
        let mut image = Image::from_dynamic(pixels.into(), true, Default::default());
        image.sampler = ImageSampler::nearest();
        SpriteFrame {
            handle: images.add(image),
            size: Vec2::splat(TILE_SIZE * 2.),
        }
    };
    let regular = moving_sprite_art(|i, mirror| sprite(i, mirror.then_some(SIZE as i32 - 1)));
    let opposite = [0, 1]
        .map(|i| reflection_axis(&frames[i], &frames[i + 3]).map(|axis| sprite(i + 3, Some(axis))));
    Ok(Some(Poses { regular, opposite }))
}

/// Twice the center of a nearly symmetric front or rear pose. The artist's
/// center can differ from the cell center. Keep the authored step on both
/// beats when reflecting it would swap a tail or a prominent marking.
fn reflection_axis(idle: &[u8], step: &[u8]) -> Option<i32> {
    let center = SIZE as i32 - 1;
    let score = |axis: i32| {
        let mut misses = 0;
        let mut covered = 0;
        for row in idle.as_chunks::<SIZE>().0 {
            for (x, &slot) in row.iter().enumerate() {
                if slot != 0 {
                    covered += 1;
                    misses += usize::from(row.get((axis - x as i32) as usize) != Some(&slot));
                }
            }
        }
        (misses, covered)
    };
    let ((misses, covered), axis) = (center - 4..=center + 4)
        .map(|axis| (score(axis), axis))
        .min()?;
    // Require four matching pixels in five and a clear margin on both edges.
    let fits = step
        .iter()
        .enumerate()
        .all(|(i, &slot)| slot == 0 || (1..center).contains(&(axis - (i % SIZE) as i32)));
    (misses * 5 <= covered && fits).then_some(axis)
}

fn mix(rgb: [u8; 3], toward: [u8; 3], amount: u16) -> [u8; 3] {
    std::array::from_fn(|i| {
        ((u16::from(rgb[i]) * (16 - amount) + u16::from(toward[i]) * amount + 8) / 16) as u8
    })
}

/// Keep the light fixed above and to the left, including in the east view.
/// Hard bands follow the artist's color boundaries without blurring across
/// transparent gaps, such as a fence rail or a floating layer of peat.
fn paint(inks: &[u8], palette: &Palette, reflection: Option<i32>) -> RgbaImage {
    let ink = |x: i32, y: i32| {
        let x = reflection.map_or(x, |axis| axis - x);
        if !(0..SIZE as i32).contains(&x) || !(0..SIZE as i32).contains(&y) {
            return 0;
        }
        usize::from(inks[y as usize * SIZE + x as usize])
    };
    let shadow = mix(palette[3], palette[2], 4);
    RgbaImage::from_fn(SIZE as u32, SIZE as u32, |x, y| {
        let (x, y) = (x as i32, y as i32);
        let slot = ink(x, y);
        if slot == 0 {
            return Rgba([0; 4]);
        }
        let base = palette[slot];
        let light = ink(x, y - 1) != slot;
        let left = ink(x - 1, y) != slot;
        let below = ink(x, y + 1) != slot;
        let right = ink(x + 1, y) != slot;
        let [r, g, b] = if slot == 3 {
            // Keep small internal details black. Warm only the sunlit edge.
            if ink(x, y - 1) == 0 && ink(x, y + 1) != 0 {
                mix(shadow, palette[1], 2)
            } else {
                base
            }
        } else if light && !below {
            mix(base, [255; 3], if left { 9 } else { 5 })
        } else if below || (right && !left) {
            mix(base, shadow, 5)
        } else if left && !right {
            mix(base, [255; 3], 3)
        } else if ink(x + 1, y + 2) != slot && ink(x - 1, y - 2) == slot {
            mix(base, shadow, 3)
        } else {
            base
        };
        Rgba([r, g, b, 255])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposite_step_respects_markings_and_the_original_axis() {
        let mut idle = [0; SIZE * SIZE];
        idle[18..=26].fill(1);
        let mut step = idle;
        step[SIZE + 18] = 3;
        assert_eq!(reflection_axis(&idle, &step), Some(44));
        step[SIZE + 46] = 3;
        assert_eq!(reflection_axis(&idle, &step), None, "would clip a paw");
        idle[18..=21].fill(2);
        assert_eq!(reflection_axis(&idle, &idle), None, "one-sided marking");
    }
}
