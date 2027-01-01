//! Move the resident source grid and its unpainted RGBA image together.

use bevy::math::{IVec2, UVec2};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::VisualWorldWindow;

pub(in crate::bevy_shell) struct Slide {
    size: UVec2,
    delta: IVec2,
    refresh: Vec<bool>,
    count: usize,
}

impl Slide {
    /// Only the exposed strips and overlapping animation slots need live art.
    pub(in crate::bevy_shell) fn new(
        previous: IVec2,
        window: VisualWorldWindow,
        animated: impl IntoIterator<Item = usize>,
    ) -> Option<Self> {
        let size = window.size;
        let delta = window.origin - previous;
        let extent = size.as_ivec2();
        if delta == IVec2::ZERO || delta.abs().cmpge(extent).any() {
            return None;
        }
        let first = (-delta).max(IVec2::ZERO);
        let end = extent - delta.max(IVec2::ZERO);
        let total = size.element_product() as usize;
        let mut count = total - (end - first).element_product() as usize;
        if count * 2 >= total {
            return None;
        }

        let width = size.x as usize;
        let mut refresh = vec![true; total];
        for y in first.y..end.y {
            let row = y as usize * width;
            refresh[row + first.x as usize..row + end.x as usize].fill(false);
        }
        for index in animated {
            let old = IVec2::new((index % width) as i32, (index / width) as i32);
            let local = old - delta;
            if local.cmpge(first).all() && local.cmplt(end).all() {
                refresh[local.y as usize * width + local.x as usize] = true;
                count += 1;
            }
        }
        (count * 2 < total).then_some(Self { size, delta, refresh, count })
    }

    pub(in crate::bevy_shell) fn refresh_count(&self) -> usize {
        self.count
    }

    pub(in crate::bevy_shell) fn needs_refresh(&self, x: usize, y: usize) -> bool {
        self.refresh[y * self.size.x as usize + x]
    }

    /// Commit only once all new tiles have resolved. In row-major order every
    /// surviving cell moves by the same signed offset, even on diagonal steps.
    pub(in crate::bevy_shell) fn finish(
        &self,
        mut tiles: Vec<VisualTile>,
        changes: impl IntoIterator<Item = VisualTile>,
    ) -> Vec<VisualTile> {
        let width = self.size.x as usize;
        let offset = self.delta.y * self.size.x as i32 + self.delta.x;
        let shift = offset.rem_euclid(tiles.len() as i32) as usize;
        tiles.rotate_left(shift);
        for (y, row) in tiles.chunks_exact_mut(width).enumerate() {
            for (x, tile) in row.iter_mut().enumerate() {
                tile.column = x as u32;
                tile.row = y as u32;
            }
        }
        let mut updated = 0;
        for tile in changes {
            let slot = tile.row as usize * width + tile.column as usize;
            debug_assert!(self.refresh[slot]);
            tiles[slot] = tile;
            updated += 1;
        }
        debug_assert_eq!(updated, self.count);
        tiles
    }

    /// The renderer owns an independent grid. Reuse it only when it still
    /// contains the exact predecessor and no intermediate slide was skipped.
    pub(in crate::bevy_shell) fn follows(
        &self,
        frame: &VisualWorldFrame,
        origin: IVec2,
    ) -> bool {
        frame.grid_size == self.size
            && frame.grid_origin + self.delta == origin
            && frame.tiles.len() == self.refresh.len()
    }

    pub(in crate::bevy_shell) fn publish(
        &self,
        previous: Vec<VisualTile>,
        current: &[VisualTile],
    ) -> Vec<VisualTile> {
        let changed = current.iter().zip(&self.refresh)
            .filter(|(_, refresh)| **refresh)
            .map(|(tile, _)| tile.clone());
        self.finish(previous, changed)
    }

    pub(in crate::bevy_shell) fn matches_size(&self, width: usize, height: usize) -> bool {
        self.size == UVec2::new(width as u32, height as u32)
    }

    fn byte_offset(&self, tile_size: usize) -> isize {
        let row = self.size.x as usize * tile_size;
        (self.delta.y as isize * row as isize + self.delta.x as isize)
            * (tile_size * 4) as isize
    }

    /// Copy the overlap in one move. Bytes that cross a scanline boundary
    /// land in an exposed strip and will all be overwritten by the compositor.
    pub(in crate::bevy_shell) fn shift_rgba(&self, data: &mut [u8], tile_size: usize) {
        let offset = self.byte_offset(tile_size);
        if offset > 0 {
            data.copy_within(offset as usize.., 0);
        } else {
            let remaining = data.len() - offset.unsigned_abs();
            data.copy_within(..remaining, offset.unsigned_abs());
        }
    }

    /// Preloaded textures can still be visible. Copy directly into their
    /// successor, leaving the original allocation and image handle untouched.
    pub(in crate::bevy_shell) fn copy_rgba(&self, data: &[u8], tile_size: usize) -> Vec<u8> {
        let offset = self.byte_offset(tile_size);
        let start = offset.max(0) as usize;
        let prefix = (-offset).max(0) as usize;
        let mut result = Vec::with_capacity(data.len());
        result.resize(prefix, 0);
        result.extend_from_slice(&data[start..data.len() - prefix]);
        result.resize(data.len(), 0);
        result
    }
}

#[cfg(test)]
mod tests {
    use crystal_render_api::VisualTileSource;

    use super::*;

    fn tile(at: IVec2, id: u16) -> VisualTile {
        VisualTile {
            column: at.x as u32,
            row: at.y as u32,
            source: VisualTileSource {
                tileset_id: "mn_fixture".into(),
                metatile_id: 0,
                subtile_column: 0,
                subtile_row: 0,
                tile_index: id,
            },
            priority: false,
            texture: Default::default(),
            animation_frames: None,
        }
    }

    #[test]
    fn walking_refreshes_only_exposed_and_still_visible_animated_cells() {
        let window = VisualWorldWindow {
            origin: IVec2::new(-12, 8),
            size: UVec2::splat(80),
        };
        let previous = window.origin - IVec2::new(4, 0);
        let plan = Slide::new(previous, window, [3, 4, 79, 80]).expect("four-cell shift");
        // Two animations left the grid and the other two moved four cells west.
        assert_eq!(plan.refresh_count(), 320 + 2);
        assert!(plan.needs_refresh(0, 0));
        assert!(plan.needs_refresh(75, 0));
        assert!(!plan.needs_refresh(0, 1));
        assert!(plan.needs_refresh(76, 79));
        for delta in [IVec2::ZERO, IVec2::X * 40, -IVec2::Y * 80] {
            assert!(Slide::new(window.origin - delta, window, []).is_none());
        }
        assert!(Slide::new(previous, window, 0..6400).is_none());
    }

    #[test]
    fn records_and_both_pixel_paths_follow_the_same_world_coordinates() {
        const WIDTH: usize = 12;
        const HEIGHT: usize = 10;
        const TILE: usize = 8;
        const STRIDE: usize = WIDTH * TILE * 4;
        let window = VisualWorldWindow {
            origin: IVec2::new(-24, -12),
            size: UVec2::new(WIDTH as u32, HEIGHT as u32),
        };
        let position = |i: usize| IVec2::new((i % WIDTH) as i32, (i / WIDTH) as i32);
        let previous: Vec<_> = (0..WIDTH * HEIGHT).map(|i| tile(position(i), i as u16)).collect();
        let pixels: Vec<u8> = (0..STRIDE * HEIGHT * TILE).map(|i| (i % 251) as u8).collect();
        for dx in [-2, 0, 2] {
            for dy in [-1, 0, 1] {
                let delta = IVec2::new(dx, dy);
                if delta == IVec2::ZERO {
                    continue;
                }
                let plan = Slide::new(window.origin - delta, window, [55]).expect("overlap");
                let mut moved = pixels.clone();
                plan.shift_rgba(&mut moved, TILE);
                let copied = plan.copy_rgba(&pixels, TILE);
                let mut changes = Vec::new();
                let mut expected = Vec::new();
                for i in 0..previous.len() {
                    let at = position(i);
                    let from = at + delta;
                    let inside = from.min_element() >= 0 && from.cmplt(window.size.as_ivec2()).all();
                    let old = from.y * WIDTH as i32 + from.x;
                    let refresh = !inside || old == 55;
                    assert_eq!(plan.needs_refresh(at.x as usize, at.y as usize), refresh);
                    if refresh {
                        changes.push(tile(at, 999));
                        expected.push(tile(at, 999));
                        continue;
                    }
                    expected.push(tile(at, old as u16));
                    for row in 0..TILE {
                        let offset = |p: IVec2| {
                            (p.y as usize * TILE + row) * STRIDE + p.x as usize * TILE * 4
                        };
                        let source = &pixels[offset(from)..offset(from) + TILE * 4];
                        for buffer in [&moved, &copied] {
                            assert_eq!(&buffer[offset(at)..offset(at) + TILE * 4], source);
                        }
                    }
                }
                assert_eq!(plan.finish(previous.clone(), changes), expected);
                assert_eq!(plan.publish(previous.clone(), &expected), expected);
            }
        }
    }
}
