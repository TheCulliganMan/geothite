//! Image operations shared by immediate tileset loading and native prefetch.

use bevy::asset::{Assets, Handle};
use bevy::image::Image;
use crystal_assets::AssetRoot;

use super::{RenderedTilesetArt, TilesetArtKey, load_tileset_art};

#[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
pub(super) mod preload;

/// Animation builders sometimes read a base tile from the same sheet.
pub(super) trait Store {
    fn add(&mut self, image: Image) -> Handle<Image>;
    fn get(&self, handle: &Handle<Image>) -> Option<&Image>;
}

impl Store for Assets<Image> {
    fn add(&mut self, image: Image) -> Handle<Image> {
        Assets::add(self, image)
    }

    fn get(&self, handle: &Handle<Image>) -> Option<&Image> {
        Assets::get(self, handle)
    }
}

/// Resolve a visible miss without ever waiting for a predictive task.
pub(super) fn load_visible(
    cache: &mut RenderedTilesetArt,
    root: &AssetRoot,
    key: &TilesetArtKey,
    images: &mut Assets<Image>,
) {
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    if let Some(art) = cache.tileset_jobs.claim(root, key, images) {
        cache.errors.remove(key);
        cache.cache.insert(key.clone(), art.into());
        return;
    }
    match load_tileset_art(root, &key.tileset_id, &key.time_of_day, &key.palette_map, images) {
        Ok(art) => {
            cache.errors.remove(key);
            cache.cache.insert(key.clone(), art.into());
        }
        Err(error) => {
            cache.errors.insert(key.clone(), error.to_string());
        }
    }
}
