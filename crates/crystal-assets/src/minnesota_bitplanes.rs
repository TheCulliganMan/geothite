//! Encode two-bit pixels in row-major Game Boy tile order.

pub(crate) fn bitplanes(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(width * height / 4);
    for tile_y in 0..height / 8 {
        for tile_x in 0..width / 8 {
            for y in 0..8 {
                let mut lo = 0;
                let mut hi = 0;
                for x in 0..8 {
                    let value = pixels[(tile_y * 8 + y) * width + tile_x * 8 + x];
                    lo |= (value & 1) << (7 - x);
                    hi |= ((value >> 1) & 1) << (7 - x);
                }
                bytes.extend([lo, hi]);
            }
        }
    }
    bytes
}
