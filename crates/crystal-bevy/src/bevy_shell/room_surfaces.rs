//! Keep independent CPU copies of two static rooms. Never cache the mutable
//! LCD handles themselves. The large fullscreen halo is mostly repeated rows.

use bevy::asset::{AssetId, Assets, Handle};
use bevy::image::Image;

use super::{
    BattleTransitionTile, CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y, RenderedViewport,
    SOURCE_TILE_SIZE,
};

const COLUMNS: usize = CLASSIC_SCROLL_TILES_X as usize;
const ROWS: usize = CLASSIC_SCROLL_TILES_Y as usize;
const STRIDE: usize = COLUMNS * SOURCE_TILE_SIZE * 4;
const LENGTH: usize = STRIDE * ROWS * SOURCE_TILE_SIZE;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Key {
    pub(super) map_visual: u64,
    pub(super) origin: (i16, i16),
    pub(super) art: AssetId<Image>,
}

#[derive(Default)]
pub(super) struct Cache(Vec<Room>);

struct Room {
    key: Key,
    frame: u64,
    base: Rows<u8>,
    priority: Rows<u8>,
    transition: Rows<BattleTransitionTile>,
}

struct Rows<T> {
    offsets: Box<[usize]>,
    data: Box<[T]>,
}

impl<T: Clone + Eq> Rows<T> {
    fn capture(source: &[T], width: usize, remaining: &mut usize) -> Option<Self> {
        let mut data = Vec::new();
        let mut offsets = Vec::with_capacity(source.len() / width);
        *remaining = remaining.checked_sub(offsets.capacity() * size_of::<usize>())?;
        for row in source.chunks_exact(width) {
            // Black margins and transparent rows repeat immediately. A border
            // metatile can repeat its four source rows in succession.
            let offset = data.len();
            let previous = data.chunks_exact(width).rev().take(4).position(|r| r == row);
            if let Some(distance) = previous {
                offsets.push(offset - (distance + 1) * width);
            } else {
                *remaining = remaining.checked_sub(size_of_val(row))?;
                offsets.push(offset);
                data.extend_from_slice(row);
            }
        }
        Some(Self { offsets: offsets.into_boxed_slice(), data: data.into_boxed_slice() })
    }

    fn restore(&self, target: &mut [T], width: usize) {
        for (row, &at) in target.chunks_exact_mut(width).zip(self.offsets.iter()) {
            row.clone_from_slice(&self.data[at..at + width]);
        }
    }
}

fn pixels<'a>(images: &'a Assets<Image>, handle: &Handle<Image>) -> Option<&'a [u8]> {
    images.get(handle)?.data.as_deref().filter(|data| data.len() == LENGTH)
}

impl Cache {
    pub(super) fn remember(
        &mut self,
        key: Key,
        frame: u64,
        images: &Assets<Image>,
        base: &Handle<Image>,
        priority: &Handle<Image>,
        transition: &[BattleTransitionTile],
    ) -> Option<()> {
        if transition.len() != COLUMNS * ROWS {
            return None;
        }
        // Cap each entry at one MiB including indices. Skip complex rooms
        // rather than retaining two full 928 × 912 RGBA buffers per entry.
        let mut budget = 1024 * 1024;
        let room = Room {
            key,
            frame,
            base: Rows::capture(pixels(images, base)?, STRIDE, &mut budget)?,
            priority: Rows::capture(pixels(images, priority)?, STRIDE, &mut budget)?,
            transition: Rows::capture(transition, COLUMNS, &mut budget)?,
        };
        self.0.retain(|r| r.key != key);
        if self.0.len() == 2 {
            self.0.remove(0);
        }
        self.0.push(room);
        Some(())
    }
}

pub(super) fn restore(
    view: &mut RenderedViewport,
    key: Key,
    images: &mut Assets<Image>,
) -> Option<u64> {
    let room = view.rooms.0.iter().find(|r| r.key == key)?;
    let base = view.map_texture.as_ref()?;
    let priority = view.map_priority_texture.as_ref()?;
    pixels(images, base)?;
    pixels(images, priority)?;
    if view.transition_tiles.len() != COLUMNS * ROWS {
        return None;
    }
    if view.tile_frame_key != Some(room.frame) {
        #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
        super::native_profile::stage("room.restore", true);
        for (handle, rows) in [(base, &room.base), (priority, &room.priority)] {
            let mut image = images.get_mut(handle)?;
            rows.restore(image.data.as_deref_mut()?, STRIDE);
        }
        // The previous outdoor map can have a retained bridge and moving
        // water. Clear their presentation state just as a fresh room would.
        if let Some(bridge) = &view.map_bridge_texture {
            images.get_mut(bridge)?.data.as_mut()?.fill(0);
        }
        view.water_motion.bind(&[], &[], None, None, Default::default(), &mut []);
        room.transition.restore(&mut view.transition_tiles, COLUMNS);
        view.transition_bridge_mask.fill(false);
        #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
        super::native_profile::stage("room.restore", false);
    }
    Some(room.frame)
}
