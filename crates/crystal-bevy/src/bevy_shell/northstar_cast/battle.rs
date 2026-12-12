//! Battle-only full-color revisions of the original Minnesota portraits.

use anyhow::Result;
use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use image::{ImageFormat, RgbaImage};
use sha2::{Digest, Sha256};

use crate::bevy_shell::{self as shell, IntroArtKey, Palette, RenderedTilesetArt, SpriteFrame};

const REVISIONS: &[(&str, [u8; 32], &[u8])] =
    include!(concat!(env!("OUT_DIR"), "/trainer_portraits.rs"));

// New drawings, explicit masks and recolored packs keep their own artwork,
// even under the same trainer ID.
fn revision(asset_id: &str, source: &RgbaImage, palette: &Palette) -> Option<&'static [u8]> {
    let id = asset_id.strip_prefix("battle-trainer:")?;
    let index = REVISIONS
        .binary_search_by_key(&id, |&(name, ..)| name)
        .ok()?;
    let (_, expected, png) = REVISIONS[index];
    let hash: [u8; 32] = Sha256::new()
        .chain_update(palette.as_flattened())
        .chain_update(source.as_raw())
        .finalize()
        .into();
    (source.dimensions() == (56, 56) && hash == expected).then_some(png)
}

/// Resolve the complete frame before any entry or result columns are clipped.
pub(in crate::bevy_shell) fn battle_frame(
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    asset_id: &str,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let key = IntroArtKey {
        asset_id: asset_id.to_owned(),
    };
    if let Some(frame) = art.intro_cache.get(&key) {
        return Ok(frame.clone());
    }
    let frame = if let Some(frame) = super::portrait(root, asset_id, images)? {
        art.cast_portraits.insert(asset_id.to_owned());
        frame
    } else {
        let (source, palette) = shell::load_portrait_source(root, asset_id)?;
        if let Some(bytes) = revision(asset_id, &source, &palette) {
            let pixels = image::load_from_memory_with_format(bytes, ImageFormat::Png)?.into_rgba8();
            art.cast_portraits.insert(asset_id.to_owned());
            super::upload(pixels, 1.0, images)
        } else {
            shell::upload_palette_portrait(asset_id, source, &palette, images)
        }
    };
    art.intro_cache.insert(key, frame.clone());
    Ok(frame)
}
