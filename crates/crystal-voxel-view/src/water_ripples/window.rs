//! Bounded, cell-aligned region of the retained shore texture.
use bevy::prelude::{IVec2, Image, UVec2, Vec2};
use crystal_render_api::{TileEdits, VisualWorldFrame};

use super::{Field, HEIGHT_RANGE, SAMPLES, SIDE};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Window {
    pub offset: UVec2,
    pub extent: UVec2,
}

impl Window {
    pub(super) fn of(frame: &VisualWorldFrame, field: &Field) -> Self {
        Self {
            offset: (field.origin - frame.grid_origin).as_uvec2(),
            extent: UVec2::new(field.width as u32, field.height as u32) / SAMPLES as u32,
        }
    }

    pub(super) fn around(frame: &VisualWorldFrame, focus: Option<Vec2>, old: Option<Self>) -> Self {
        let extent = frame.grid_size.min(UVec2::splat(SIDE));
        let limit = frame.grid_size - extent;
        let mut offset = old.map_or(limit / 2, |w| w.offset);
        if let Some(point) = focus {
            let target = point.floor().as_ivec2() - frame.grid_origin - extent.as_ivec2() / 2;
            let target = target.clamp(IVec2::ZERO, limit.as_ivec2());
            if old.is_none() || (target - offset.as_ivec2()).abs().max_element() > 8 {
                offset = target.as_uvec2();
            }
        }
        Self { offset, extent }
    }

    pub(super) fn wet_mask(self, known: &[bool], shore: &Image) -> Vec<bool> {
        self.mask(
            known,
            shore.width() as usize,
            shore.data.as_deref().expect("validated shore"),
        )
    }

    pub(super) fn mask(self, known: &[bool], stride: usize, pixels: &[u8]) -> Vec<bool> {
        let width = self.extent.x as usize * SAMPLES;
        let mut wet = vec![false; width * self.extent.y as usize * SAMPLES];
        for row in 0..self.extent.y as usize {
            let y = row + self.offset.y as usize;
            for col in 0..self.extent.x as usize {
                let x = col + self.offset.x as usize;
                if !known.is_empty() && !known[y * (stride / SAMPLES) + x] {
                    continue;
                }
                for dy in 0..SAMPLES {
                    let i = (row * SAMPLES + dy) * width + col * SAMPLES;
                    let j = (y * SAMPLES + dy) * stride + x * SAMPLES;
                    for dx in 0..SAMPLES {
                        wet[i + dx] = pixels[(j + dx) * 4] > 127;
                    }
                }
            }
        }
        wet
    }

    // Only mark 8x8 upload tiles whose encoded heights actually changed.
    // A small blade wake seldom touches more than a few of them.
    pub(super) fn write(
        self,
        shore: &mut Image,
        field: Option<&Field>,
        mut patch: Option<&mut TileEdits>,
    ) {
        let _publish = crate::loading_trace::span(
            "water.ripples.publish",
            || serde_json::json!({"cells":self.extent.to_array()}),
        );
        let stride = shore.width() as usize;
        let pixels = shore
            .data
            .as_mut()
            .expect("registered shore")
            .as_chunks_mut::<4>()
            .0;
        // An exactly level sample encodes as 128. Center the quantization
        // bin there so a vanishingly small negative wave also rounds to rest.
        let encode = |h: f32| (128. + h * (255. / HEIGHT_RANGE)).round() as u8;
        let width = self.extent.x as usize * SAMPLES;
        let offset = self.offset * SAMPLES as u32;
        for y in 0..self.extent.y as usize * SAMPLES {
            let row = y + offset.y as usize;
            let start = row * stride + offset.x as usize;
            let mut marked = None;
            for (x, pixel) in pixels[start..start + width].iter_mut().enumerate() {
                let next = field.map_or([128; 2], |field| {
                    let i = y * width + x;
                    [encode(field.heights[i]), encode(field.previous[i])]
                });
                if pixel[2..] == next {
                    continue;
                }
                pixel[2..].copy_from_slice(&next);
                let col = (offset.x + x as u32) / 8;
                if marked != Some(col)
                    && let Some(edits) = patch.as_deref_mut()
                {
                    edits.include(col, row as u32 / 8);
                    marked = Some(col);
                }
            }
        }
    }
}
