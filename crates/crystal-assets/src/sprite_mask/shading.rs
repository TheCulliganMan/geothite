//! Native ink layers for specific Minnesota portraits. Dots keep the source
//! pixel. Digits select white, light, shade or black in that order. A layer
//! with dashes defines its own silhouette. Dashes clear the pixel and digits
//! are visible, including white. Other layers retain the original mask.

mod backs;
mod fronts;

struct Layer {
    // CRC32 of the unmirrored, row-major palette indices, one byte per pixel.
    source: u32,
    left: usize,
    top: usize,
    rows: &'static [&'static str],
}

#[derive(PartialEq, Eq)]
pub(super) enum Change {
    Shading,
    Replacement,
}

pub(super) fn apply<T: Copy + Eq>(
    species: &str,
    pixels: &mut [T],
    inks: [T; 4],
    clear: Option<&mut [bool]>,
) -> Option<Change> {
    let (width, layer) = match pixels.len() {
        3136 => (56, fronts::layer(species)?),
        2304 => (48, backs::layer(species)?),
        _ => return None,
    };
    // The same species may have a newer drawing or a user-supplied replacement.
    // Even an identical silhouette can have different eyes or color boundaries.
    if inks.iter().enumerate().any(|(i, ink)| inks[..i].contains(ink)) {
        return None;
    }
    let mut indices = [0_u8; 56 * 56];
    for (index, pixel) in indices.iter_mut().zip(pixels.iter()) {
        let ink = inks.iter().position(|color| color == pixel)?;
        *index = ink as u8;
    }
    let mut crc = flate2::Crc::new();
    crc.update(&indices[..pixels.len()]);
    if crc.sum() != layer.source {
        return None;
    }
    let replacement = layer.rows.iter().any(|row| row.contains('-'));
    let mut clear = clear.filter(|_| replacement);
    for (y, marks) in (layer.top..width).zip(layer.rows) {
        for (x, mark) in (layer.left..width).zip(marks.bytes()) {
            let i = y * width + x;
            pixels[i] = match mark {
                b'-' => inks[0],
                b'0'..=b'3' => inks[usize::from(mark - b'0')],
                _ => continue,
            };
            if let Some(mask) = clear.as_deref_mut() {
                mask[i] = mark == b'-';
            }
        }
    }
    Some(if replacement {
        Change::Replacement
    } else {
        Change::Shading
    })
}
