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
        self.mask(known, shore.width() as usize, shore.data.as_deref().expect("validated shore"))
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

    pub(super) fn include(self, patch: &mut TileEdits) {
        // An 8x8 upload tile covers two by two source cells. Odd image
        // extents already fall back to the streamer's full comparison.
        let end = (self.offset + self.extent + UVec2::ONE) / 2;
        for y in self.offset.y / 2..end.y {
            for x in self.offset.x / 2..end.x {
                patch.include(x, y);
            }
        }
    }

    pub(super) fn write(self, shore: &mut Image, field: Option<&Field>) {
        let _publish = crate::loading_trace::span("water.ripples.publish", || {
            serde_json::json!({"cells":self.extent.to_array()})
        });
        let stride = shore.width() as usize;
        let pixels = shore.data.as_mut().expect("registered shore").as_chunks_mut::<4>().0;
        let encode = |height: f32| ((height / HEIGHT_RANGE + 0.5) * 255.).round() as u8;
        let width = self.extent.x as usize * SAMPLES;
        for y in 0..self.extent.y as usize * SAMPLES {
            let start = (y + self.offset.y as usize * SAMPLES) * stride + self.offset.x as usize * SAMPLES;
            let row = &mut pixels[start..start + width];
            if let Some(field) = field {
                for (x, pixel) in row.iter_mut().enumerate() {
                    let i = y * width + x;
                    pixel[2] = encode(field.heights[i]);
                    pixel[3] = encode(field.previous[i]);
                }
            } else {
                for pixel in row {
                    pixel[2..].fill(128);
                }
            }
        }
    }
}
