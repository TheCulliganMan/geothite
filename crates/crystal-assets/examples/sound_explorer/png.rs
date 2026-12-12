//! In-memory PNGs for the portable sound explorer.

#[allow(dead_code)]
#[path = "../../src/minnesota_pokemon_pixel_art.rs"]
mod pixel_art;

use anyhow::{Result, ensure};
use base64::engine::general_purpose::STANDARD;

pub(super) use pixel_art::colored;

/// Encodes an RGBA frame, failing if its dimensions and byte count disagree.
pub(super) fn data_url(width: u32, height: u32, rgba: &[u8]) -> Result<String> {
    use base64::Engine;

    let (pixels, tail) = rgba.as_chunks::<4>();
    let width = usize::try_from(width)?;
    let height = usize::try_from(height)?;
    ensure!(
        height > 0 && tail.is_empty() && width.checked_mul(height) == Some(pixels.len()),
        "invalid RGBA frame"
    );
    let bytes = pixel_art::png_rgba(width, height, pixels)?;
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}
