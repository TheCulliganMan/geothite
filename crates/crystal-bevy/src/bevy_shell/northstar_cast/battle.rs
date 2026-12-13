//! Full-color revisions of the original Minnesota trainer portraits.

use anyhow::Result;
use bevy::prelude::{Assets, Image};
use crystal_assets::{AssetRoot, trainer_portraits};

use crate::bevy_shell::{self as shell, IntroArtKey, RenderedTilesetArt, SpriteFrame};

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
        let (mut source, palette) = shell::load_portrait_source(root, asset_id)?;
        if let Some(stem) = asset_id.strip_prefix("battle-trainer:")
            && source.dimensions() == (56, 56)
            && trainer_portraits::refresh(stem, &mut source, Some(&palette))
        {
            art.cast_portraits.insert(asset_id.to_owned());
            super::upload(source, 1.0, images)
        } else {
            shell::upload_palette_portrait(asset_id, source, &palette, images)
        }
    };
    art.intro_cache.insert(key, frame.clone());
    Ok(frame)
}
