//! Prepare native Minnesota sheets without borrowing the world or renderer.

use anyhow::{Context, Result};
use bevy::asset::{AssetHandleProvider, Assets, Handle};
use bevy::image::Image;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures_lite::future};
use crystal_assets::AssetRoot;
use crystal_voxel_view::loading_trace;

use super::Store;
use crate::bevy_shell::{
    RenderedTilesetArt, ResolvedRenderSource, TilesetArt, TilesetArtKey, build_tileset_art,
};

// A stream target and a doorway can share a palette. Keep one job per exact
// sheet, with enough room for both predictions on a multi-worker client.
const MAX_JOBS: usize = 2;

struct Batch {
    handles: AssetHandleProvider,
    images: Vec<(Handle<Image>, Image)>,
}

impl Store for Batch {
    fn add(&mut self, image: Image) -> Handle<Image> {
        let handle = self.handles.reserve_handle().typed::<Image>();
        self.images.push((handle.clone(), image));
        handle
    }

    fn get(&self, handle: &Handle<Image>) -> Option<&Image> {
        self.images.iter().find(|(id, _)| id == handle).map(|(_, image)| image)
    }
}

struct Prepared {
    batch: Batch,
    art: TilesetArt,
}

impl Prepared {
    fn publish(self, key: &TilesetArtKey, images: &mut Assets<Image>) -> Result<TilesetArt> {
        let _trace = loading_trace::span("world.tileset_publish", || {
            serde_json::json!({"asset": key.tileset_id, "images": self.batch.images.len()})
        });
        // The animation families already reference these exact reservations.
        // Expose the sheet only after every base, mask and frame is installed.
        for (handle, image) in self.batch.images {
            images.insert(handle.id(), image).context("publish reserved tileset image")?;
        }
        Ok(self.art)
    }
}

struct Job {
    key: TilesetArtKey,
    root: AssetRoot,
    task: Task<Result<Prepared>>,
}

#[derive(Default)]
pub(in crate::bevy_shell) struct Queue {
    jobs: Vec<Job>,
    rooms: Option<Task<()>>,
    claimed: bool,
}

impl Queue {
    pub(in crate::bevy_shell) fn startup(minnesota_3d: bool) -> Self {
        let rooms = (minnesota_3d && !cfg!(test)).then(|| {
            AsyncComputeTaskPool::get().spawn(async {
                let _trace = loading_trace::span("world.room_catalog", || serde_json::json!({}));
                crystal_assets::timber_interiors::preload_drawings();
            })
        });
        Self { rooms, ..Self::default() }
    }

    pub(in crate::bevy_shell) fn active(&self) -> bool {
        self.claimed || self.rooms.is_some() || !self.jobs.is_empty()
    }

    /// A visible request takes priority. Consume a completed batch immediately
    /// or release the speculative job and let the live loader draw this frame.
    pub(super) fn claim(
        &mut self,
        root: &AssetRoot,
        key: &TilesetArtKey,
        images: &mut Assets<Image>,
    ) -> Option<TilesetArt> {
        let index = self.jobs.iter().position(|job| job.key == *key && job.root == *root)?;
        self.claimed = true;
        let mut job = self.jobs.swap_remove(index);
        let ready = future::block_on(future::poll_once(&mut job.task))?;
        ready.and_then(|batch| batch.publish(key, images)).ok()
    }
}

/// Retire at most one speculative sheet per update. A completion reopens
/// prediction even on an unchanged snapshot or when the queue was full.
pub(in crate::bevy_shell) fn poll(
    root: &AssetRoot,
    cache: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> bool {
    let queue = &mut cache.tileset_jobs;
    let claimed = std::mem::take(&mut queue.claimed);
    let rooms_ready = queue.rooms.as_mut().is_some_and(|task| {
        future::block_on(future::poll_once(task)).is_some()
    });
    if rooms_ready {
        queue.rooms = None;
    }
    for (index, job) in queue.jobs.iter_mut().enumerate() {
        let Some(result) = future::block_on(future::poll_once(&mut job.task)) else {
            continue;
        };
        let job = queue.jobs.swap_remove(index);
        if job.root == *root && !cache.cache.contains_key(&job.key) {
            match result.and_then(|batch| batch.publish(&job.key, images)) {
                Ok(art) => {
                    cache.errors.remove(&job.key);
                    cache.cache.insert(job.key, art.into());
                }
                Err(error) => {
                    cache.errors.insert(job.key, format!("{error:#}"));
                }
            }
        }
        return true;
    }
    claimed || rooms_ready
}

/// Return true while a missing sheet or a busy queue defers this prediction.
pub(in crate::bevy_shell) fn pending(
    root: &AssetRoot,
    map: &str,
    sources: &[ResolvedRenderSource<'_>],
    cache: &mut RenderedTilesetArt,
    images: &Assets<Image>,
) -> Result<bool> {
    if cfg!(test) || !map.starts_with("Mn") {
        return Ok(false);
    }
    let Some(pool) = AsyncComputeTaskPool::try_get() else {
        return Ok(false);
    };
    let mut missing = false;
    let limit = pool.thread_num().clamp(1, MAX_JOBS);
    let queue = &mut cache.tileset_jobs;
    for source in sources {
        let key = &source.art_key;
        if cache.cache.contains_key(key) {
            continue;
        }
        if let Some(error) = cache.errors.get(key) {
            anyhow::bail!("preparing {} for {map}: {error}", key.tileset_id);
        }
        missing = true;
        if queue.jobs.len() >= limit
            || queue.jobs.iter().any(|job| job.key == *key && job.root == *root)
        {
            continue;
        }
        let asset_root = root.clone();
        let sheet = key.clone();
        let target = map.to_owned();
        let handles = images.get_handle_provider();
        let task = pool.spawn(async move {
            let _trace = loading_trace::span("world.tileset_decode", || {
                serde_json::json!({"asset": sheet.tileset_id, "map": target, "kind": "worker"})
            });
            let mut batch = Batch {
                handles,
                images: Vec::with_capacity(sheet.palette_map.len() * 2),
            };
            let art = build_tileset_art(
                &asset_root, &sheet.tileset_id, &sheet.time_of_day, &sheet.palette_map, &mut batch,
            )?;
            Ok(Prepared { batch, art })
        });
        queue.jobs.push(Job { key: key.clone(), root: root.clone(), task });
    }
    // A speculative room must never wait on the shared drawing catalog's
    // initialization lock. Outdoor coverage and sheet decoding can proceed.
    let waiting_for_room = queue.rooms.is_some() && sources.iter().any(|source| {
        matches!(source.map.attributes.environment.as_deref(), Some("INDOOR" | "GATE" | "DUNGEON"))
            || source.map.map_name == "MnLeagueLobby"
    });
    Ok(missing || waiting_for_room)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bevy_shell::scrolled_tileset_animation;

    #[test]
    fn staged_animation_reads_local_pixels_and_keeps_the_reserved_handles() {
        let mut images = Assets::<Image>::default();
        let mut batch = Batch {
            handles: images.get_handle_provider(),
            images: Vec::new(),
        };
        let mut tile = Image::default();
        tile.data = Some((0..=255).collect());
        let base = batch.add(tile);
        let animation = scrolled_tileset_animation(&base, true, 1, 19, 4, &mut batch)
            .expect("staged tile supplies the scroll animation");
        let phase = animation.frames[1].clone();
        assert!(images.get(&base).is_none());
        assert!(images.get(&phase).is_none());
        let art = TilesetArt {
            rooms: Default::default(),
            metatile_layout: Vec::new(),
            transition_tiles: Vec::new(),
            tile_handles: vec![base.clone()],
            priority_tile_handles: vec![base.clone()],
            animated_tiles: [(0, animation)].into(),
            render_flags: Default::default(),
        };
        let key = TilesetArtKey {
            tileset_id: "mn_fixture".into(),
            time_of_day: "day".into(),
            palette_map: vec![0],
        };
        let art = Prepared { batch, art }.publish(&key, &mut images).expect("publish batch");
        assert_eq!(art.priority_tile_handles[0], base);
        assert_eq!(art.animated_tiles[&0].frames[1], phase);
        assert_eq!(images.get(&phase).and_then(|i| i.data.as_ref()).map(|p| p[0]), Some(4));
    }
}
