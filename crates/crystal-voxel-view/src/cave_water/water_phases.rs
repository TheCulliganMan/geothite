//! Reuse the water drawing of a retained surface across sparse atlas updates.
//! Source geometry and phase families belong to the terrain publication.
//! Only authenticated member handles may change inside that publication.

use bevy::asset::AssetId;
use bevy::prelude::{Assets, Handle, Image, Messages, Vec2, Vec4};
use crystal_render_api::{TileEdits, VisualWorldFrame};

#[derive(Default)]
pub(crate) struct WaterPhases {
    surface: Option<AssetId<Image>>,
    slots: Vec<WaterSlot>,
    open: bool,
    rapids: bool,
    sources: Vec<AssetId<Image>>,
    updates: Vec<MaskEdit>,
}

struct WaterSlot {
    tile: usize,
    role: [u8; 2],
}

struct MaskEdit {
    column: u32,
    row: u32,
    next: [u8; 3],
}

#[derive(Default)]
struct Scan {
    roles_changed: bool,
    steps: [Option<f32>; 2],
}

impl WaterPhases {
    /// Check every clock, including stationary slots that veto interpolation.
    /// Mask and palette must reflect the same accepted source handles.
    pub(crate) fn refresh(
        &mut self,
        frame: &VisualWorldFrame,
        handle: &Handle<Image>,
        images: &mut Assets<Image>,
        new_surface: bool,
        edits: Option<&mut Messages<TileEdits>>,
    ) -> (bool, Vec2, Option<[Vec4; 2]>) {
        if new_surface || self.surface != Some(handle.id()) {
            self.surface = None;
        }
        let Some(data) = images.get(handle).and_then(|mask| {
            let bytes = mask.data.as_deref()?;
            (mask.width() == frame.grid_size.x * 8
                && mask.height() == frame.grid_size.y * 8
                && bytes.len() == mask.width() as usize * mask.height() as usize * 4)
                .then_some(bytes)
        }) else {
            self.surface = None;
            return (false, Vec2::ZERO, self.palette(frame, images));
        };
        self.updates.clear();
        let scan = if self.surface.is_some()
            && let Some(scan) = self.scan_slots(frame, data)
        {
            scan
        } else {
            self.index_surface(frame, handle.id(), data)
        };
        let palette = self.palette(frame, images);
        if self.updates.is_empty() {
            return (false, Vec2::ZERO, palette);
        }

        if scan.roles_changed
            && let Some(rebuilt) = super::mask(frame)
        {
            // Changed roles can move cascade foam outside the edited cells.
            images.get_mut(handle).expect("validated mask").data = rebuilt.data;
            return (true, Vec2::ZERO, palette);
        }

        let mut mask = images.get_mut(handle).expect("validated mask");
        let pixels = mask.data.as_mut().expect("validated mask pixels");
        if scan.roles_changed {
            // No water remains. Clear impact even in the former receiving pool.
            for pixel in pixels.as_chunks_mut::<4>().0 {
                pixel[3] = 255;
            }
        }
        let width = frame.grid_size.x as usize * 8;
        let mut patch = TileEdits::new(handle.id(), frame.grid_size);
        for &MaskEdit { column, row, next } in &self.updates {
            patch.include(column, row);
            for y in 0..8 {
                let i = ((row as usize * 8 + y) * width + column as usize * 8) * 4;
                for pixel in pixels[i..i + 32].as_chunks_mut::<4>().0 {
                    if scan.roles_changed {
                        pixel[..3].copy_from_slice(&next);
                    } else {
                        pixel[2] = next[2];
                    }
                }
            }
        }
        if !scan.roles_changed
            && let Some(edits) = edits
        {
            edits.write(patch);
        }
        let steps = if scan.roles_changed {
            Vec2::ZERO
        } else {
            Vec2::from_array(scan.steps.map(Option::unwrap_or_default))
        };
        (true, steps, palette)
    }

    fn index_surface(
        &mut self,
        frame: &VisualWorldFrame,
        mask: AssetId<Image>,
        data: &[u8],
    ) -> Scan {
        self.slots.clear();
        self.updates.clear();
        self.sources.clear();
        let mut scan = Scan::default();
        let whirlpools = super::den_whirlpool_water(frame);
        // A vortex borrows a neighboring clock. Its complete source drawing
        // must remain authenticated, as must any previously broken family.
        let mut stable = whirlpools.is_empty();
        self.rapids = false;
        let width = frame.grid_size.x as usize * 8;
        for (index, tile) in frame.tiles.iter().enumerate() {
            self.rapids |=
                tile.source.metatile_id >= 0x80 && crate::minnesota::rapids(&tile.source);
            if tile.column >= frame.grid_size.x || tile.row >= frame.grid_size.y {
                stable = false;
                continue;
            }
            let (role, clock) = match whirlpools.get(&(tile.column, tile.row)) {
                Some(&clock) => ([255, 128], clock),
                None => (super::role_for_map(tile, &frame.map_id), tile),
            };
            let (phase, count) = if role != [0, 0] {
                self.slots.push(WaterSlot { tile: index, role });
                self.record_source(tile.texture.id());
                super::phase_info(clock).expect("authenticated water family")
            } else {
                stable &= tile
                    .animation_frames
                    .as_ref()
                    .is_none_or(|frames| frames.len() <= 1 || frames.contains(&tile.texture));
                (0, 0)
            };
            let next = [role[0], role[1], phase];
            let edit = MaskEdit {
                column: tile.column,
                row: tile.row,
                next,
            };
            scan.observe(edit, count, width, data, &mut self.updates);
        }
        self.surface = stable.then_some(mask);
        self.open = stable && super::outdoor_source_palette(frame);
        scan
    }

    fn scan_slots(&mut self, frame: &VisualWorldFrame, data: &[u8]) -> Option<Scan> {
        self.sources.clear();
        let mut scan = Scan::default();
        let width = frame.grid_size.x as usize * 8;
        for slot in &self.slots {
            let tile = frame.tiles.get(slot.tile)?;
            if tile.column >= frame.grid_size.x || tile.row >= frame.grid_size.y {
                return None;
            }
            let (phase, count) = super::phase_info(tile)?;
            if count < 2 {
                return None;
            }
            let id = tile.texture.id();
            if self.sources.last() != Some(&id) {
                self.sources.push(id);
            }
            let next = [slot.role[0], slot.role[1], phase];
            let edit = MaskEdit {
                column: tile.column,
                row: tile.row,
                next,
            };
            scan.observe(edit, count, width, data, &mut self.updates);
        }
        Some(scan)
    }

    fn record_source(&mut self, source: AssetId<Image>) {
        if self.sources.last() != Some(&source) {
            self.sources.push(source);
        }
    }

    fn palette(&self, frame: &VisualWorldFrame, images: &Assets<Image>) -> Option<[Vec4; 2]> {
        let cave = super::native_cave_source(frame);
        if !cave && !super::outdoor(&frame.map_id) {
            return None;
        }
        // Pixels can be recolored in place without any handle change. Keep the
        // source list sparse but always sample the current swatches.
        let current = if self.surface.is_some() {
            super::palette_from_sources(
                frame,
                images,
                self.open,
                self.rapids,
                self.sources.iter().copied(),
            )
        } else {
            super::native_palette(frame, images)
        };
        current.or_else(|| cave.then_some([Vec4::ZERO; 2]))
    }
}

impl Scan {
    fn observe(
        &mut self,
        edit: MaskEdit,
        count: usize,
        width: usize,
        data: &[u8],
        updates: &mut Vec<MaskEdit>,
    ) {
        let first = (edit.row as usize * width + edit.column as usize) * 32;
        let mut previous = [data[first], data[first + 1], data[first + 2]];
        // The high bit authenticates a pool. Its other seven bits may carry
        // a static river tangent, which must survive every sparse phase edit.
        if previous[1] == 0 {
            previous[0] = if previous[0] >= 128 { 255 } else { 0 };
        }
        let next = edit.next;
        let same_role = previous[..2] == next[..2];
        if count > 1 {
            let step = &mut self.steps[usize::from(next[1] == 255)];
            // An unchanged clock invalidates blending for its entire role.
            // Zero is sticky, even if later slots advance coherently.
            if previous[2] == next[2] || !same_role {
                *step = Some(0.0);
            } else if *step != Some(0.0) {
                let delta = ((f32::from(next[2]) - f32::from(previous[2])) / 255.0).rem_euclid(1.0);
                let radians = delta * std::f32::consts::TAU;
                if (delta - 1.0 / count as f32).abs() >= 1.5 / 255.0
                    || step.is_some_and(|prior| (prior - radians).abs() >= 0.04)
                {
                    *step = Some(0.0);
                } else {
                    step.get_or_insert(radians);
                }
            }
        }
        if previous != next {
            self.roles_changed |= !same_role;
            updates.push(edit);
        }
    }
}
