//! Preserve alpha independently of the white-backed RGB used for palette sampling.

/// An opaque, noninterlaced RGB/RGBA8 PNG decoded without external image tools.
#[derive(Debug)]
pub struct MinnesotaSheet {
    pub width: usize,
    pub height: usize,
    pub(super) pixels: Vec<[u8; 3]>,
    pub(super) alpha: Vec<u8>,
}

impl MinnesotaSheet {
    pub(super) fn from_pixels(width: usize, height: usize, channels: usize, raw: &[u8]) -> Self {
        let alpha = raw
            .chunks_exact(channels)
            .map(|pixel| if channels == 4 { pixel[3] } else { 255 })
            .collect();
        let pixels = raw
            .chunks_exact(channels)
            .map(|pixel| {
                let alpha = if channels == 4 {
                    u32::from(pixel[3])
                } else {
                    255
                };
                std::array::from_fn(|i| {
                    ((u32::from(pixel[i]) * alpha + 255 * (255 - alpha) + 127) / 255) as u8
                })
            })
            .collect();
        Self {
            width,
            height,
            pixels,
            alpha,
        }
    }

    /// Read an in-bounds RGB pixel. Out-of-image positions return `None`.
    pub fn pixel(&self, x: usize, y: usize) -> Option<[u8; 3]> {
        if x < self.width && y < self.height {
            Some(self.pixels[y * self.width + x])
        } else {
            None
        }
    }

    /// Read original source alpha. Out-of-image positions return `None`.
    pub fn alpha(&self, x: usize, y: usize) -> Option<u8> {
        if x < self.width && y < self.height {
            Some(self.alpha[y * self.width + x])
        } else {
            None
        }
    }
}
