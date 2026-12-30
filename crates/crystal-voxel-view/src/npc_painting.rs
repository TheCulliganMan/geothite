//! Canonical UV resampling for browser exports, native loads and standalone builds.

pub(crate) struct Texture {
    pub size: (u32, u32),
    pub rgba: Vec<u8>,
}

pub(crate) fn decode(bytes: &[u8]) -> Result<Texture, String> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("NPC texture exceeds 4 MiB".into());
    }
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    limits.max_alloc = Some(16 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().map_err(|e| e.to_string())?;
    if image.width() != image.height() || image.width() < 128 {
        return Err("NPC UV painting must be square and at least 128px".into());
    }
    // The web and standalone build steps already normalized these paintings.
    let image = if image.width() == 512 {
        image
    } else {
        image.resize_exact(512, 512, image::imageops::FilterType::Lanczos3)
    };
    Ok(Texture {
        size: (512, 512),
        rgba: image.into_rgba8().into_raw(),
    })
}

/// Normalize a square NPC painting to the renderer's texture size.
///
/// Returns an error for an invalid or oversized PNG or an encoding failure.
pub fn normalize_npc_texture(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use image::ImageEncoder;
    let texture = decode(bytes)?;
    let mut output = Vec::new();
    image::codecs::png::PngEncoder::new_with_quality(
        &mut output,
        image::codecs::png::CompressionType::Best,
        image::codecs::png::FilterType::Adaptive,
    )
    .write_image(
        &texture.rgba,
        texture.size.0,
        texture.size.1,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|e| e.to_string())?;
    Ok(output)
}
