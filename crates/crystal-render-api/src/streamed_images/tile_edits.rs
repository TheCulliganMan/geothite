//! Narrow the CPU scan to tiles touched by a single authenticated phase.

use std::collections::HashMap;

use bevy::{
    asset::AssetId,
    prelude::{Image, Message, UVec2},
};

use super::changed_region::Rect;

const TILE: u32 = 8;
const BANDS: u32 = 8;

/// Spatial hint for one tracked, pixel-only modification of a streamed RGBA
/// image. Include every changed 8×8 tile and send once during `Update`, before
/// Bevy publishes that edit's asset event. Omit the hint for general edits.
#[derive(Message)]
pub struct TileEdits {
    image: AssetId<Image>,
    grid: UVec2,
    side: u32,
    regions: Vec<Option<[u32; 4]>>,
}

impl TileEdits {
    /// Start a patch for an atlas whose dimensions are given in tiles.
    pub fn new(image: AssetId<Image>, grid: UVec2) -> Self {
        Self {
            image,
            grid,
            // Same upper bound as a regular upload. Align to whole tiles,
            // including the right and bottom edges of non-square atlases.
            side: grid.max_element().div_ceil(BANDS).max(32),
            regions: vec![None; (BANDS * BANDS) as usize],
        }
    }

    /// Include a destination tile. An out-of-range address forces the normal
    /// comparison of the complete surface.
    pub fn include(&mut self, column: u32, row: u32) {
        if column >= self.grid.x || row >= self.grid.y {
            self.grid = UVec2::ZERO;
            return;
        }
        let index = row / self.side * BANDS + column / self.side;
        let [left, top, right, bottom] =
            self.regions[index as usize].get_or_insert([column, row, column, row]);
        *left = (*left).min(column);
        *top = (*top).min(row);
        *right = (*right).max(column);
        *bottom = (*bottom).max(row);
    }

    pub(super) fn update(&self, mirror: &mut [u8], data: &[u8], size: UVec2) -> Option<Vec<Rect>> {
        if self.grid.min_element() == 0
            || self.grid.x.checked_mul(TILE) != Some(size.x)
            || self.grid.y.checked_mul(TILE) != Some(size.y)
            || self.regions.iter().all(Option::is_none)
        {
            return None;
        }
        let mut dirty = Vec::new();
        let stride = size.x as usize * 4;
        for &[left, top, right, bottom] in self.regions.iter().flatten() {
            let [x, y, w, h] =
                [left, top, right - left + 1, bottom - top + 1].map(|n| (n * TILE) as usize);
            let mut changed = false;
            for row in y..y + h {
                let start = row * stride + x * 4;
                let range = start..start + w * 4;
                let dst = &mut mirror[range.clone()];
                let src = &data[range];
                if dst != src {
                    dst.copy_from_slice(src);
                    changed = true;
                }
            }
            if changed {
                dirty.push([x, y, w, h]);
            }
        }
        Some(dirty)
    }
}

type Hints<'a> = HashMap<AssetId<Image>, Option<&'a TileEdits>>;

pub(super) struct Changes<'a> {
    hints: Hints<'a>,
    updates: Hints<'a>,
}

impl<'a> Changes<'a> {
    pub(super) fn new(edits: impl Iterator<Item = &'a TileEdits>) -> Self {
        let mut hints = HashMap::new();
        for edit in edits {
            hints
                .entry(edit.image)
                .and_modify(|e| *e = None)
                .or_insert(Some(edit));
        }
        Self {
            hints,
            updates: HashMap::new(),
        }
    }

    pub(super) fn full(&mut self, id: AssetId<Image>) {
        self.updates.insert(id, None);
    }

    pub(super) fn modified(&mut self, id: AssetId<Image>) {
        let hint = self.hints.remove(&id).flatten();
        self.updates
            .entry(id)
            .and_modify(|e| *e = None)
            .or_insert(hint);
    }

    pub(super) fn uploads(self) -> Hints<'a> {
        self.updates
    }
}

#[cfg(test)]
mod tests {
    use super::{Changes, TileEdits};
    use bevy::prelude::{Handle, Image, UVec2};

    #[test]
    fn scattered_tiles_preserve_the_whole_surface_and_bound_the_upload() {
        let grid = UVec2::new(216, 173);
        let size = grid * 8;
        let mut patch = TileEdits::new(Handle::<Image>::default().id(), grid);
        let mut mirror = vec![3; (size.x * size.y * 4) as usize];
        let mut data = mirror.clone();
        for (x, y) in [(0, 0), (215, 172), (31, 32), (32, 32)] {
            patch.include(x, y);
            let i = ((y * 8 + 7) * size.x + x * 8 + 7) as usize * 4;
            data[i..i + 4].copy_from_slice(&[0, 111, 4, 255]);
        }
        let dirty = patch
            .update(&mut mirror, &data, size)
            .expect("matching grid");
        assert_eq!(
            dirty.iter().map(|[_, _, w, h]| w * h).sum::<usize>(),
            4 * 64
        );
        assert_eq!(mirror, data);
        assert_eq!(patch.update(&mut mirror, &data, size), Some(vec![]));
        assert!(patch.update(&mut mirror, &data, size + UVec2::X).is_none());
        patch.include(grid.x, 0);
        assert!(patch.update(&mut mirror, &data, size).is_none());
    }

    #[test]
    fn a_hint_is_valid_only_for_a_single_matching_pixel_edit() {
        let id = Handle::<Image>::default().id();
        let patch = TileEdits::new(id, UVec2::ONE);
        assert!(Changes::new([&patch].into_iter()).uploads().is_empty());
        let make = || Changes::new([&patch].into_iter());
        let mut changes = make();
        changes.modified(id);
        assert!(changes.uploads()[&id].is_some());
        let mut changes = make();
        changes.modified(id);
        changes.modified(id);
        assert!(changes.uploads()[&id].is_none());
        for mut changes in [make(), Changes::new([&patch, &patch].into_iter())] {
            changes.full(id);
            changes.modified(id);
            assert!(changes.uploads()[&id].is_none());
        }
    }
}
