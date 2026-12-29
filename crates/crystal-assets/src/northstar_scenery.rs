//! Minnesota overlays shared by the painted and graphical renderers.
//! The mounted pack, its identity and its collision data never change.

struct Drawing {
    profile: Option<usize>,
    parts: &'static [(u128, u128)],
}

include!(concat!(env!("OUT_DIR"), "/scenery_tiles.rs"));

/// Recognises an unaltered 16px furnishing on a local service sheet.
/// Input quadrants are in reading order, before colour or night lighting.
/// Ambiguous designs stay on the illustrated source.
pub fn service_drawing(tiles: [&[u8; 64]; 4]) -> Option<&'static str> {
    let key = tiles.map(|indices| {
        indices.iter().fold(0_u128, |bits, &ink| (bits << 2) | u128::from(ink))
    });
    let mut matches = SERVICE.iter().filter(|(sample, _)| *sample == key);
    let name = matches.next()?.1;
    matches.next().is_none().then_some(name)
}

/// Physical slots of the two Loobit drawings on one native tile sheet.
#[derive(Default)]
pub struct LakeProfiles(Vec<Option<usize>>);

impl LakeProfiles {
    /// The full-size profile occupies parts 0 through 5, the small profile
    /// parts 6 and 7. Other drawings use their ordinary field colours.
    pub fn part(&self, tile: usize) -> Option<usize> {
        self.0.get(tile).copied().flatten()
    }
}

fn indices(rgba: &[u8], stride: usize, start: usize) -> Option<u128> {
    let mut signature = 0;
    for row in 0..8 {
        let left = start + row * stride;
        for pixel in rgba[left..left + 32].chunks_exact(4) {
            let &[r, g, b, 255] = pixel else { return None };
            if r != g || g != b || !r.is_multiple_of(85) {
                return None;
            }
            signature = (signature << 2) | u128::from(3 - r / 85);
        }
    }
    Some(signature)
}

/// Refresh complete known mosaics on a decoded RGBA sheet, before palette
/// selection. Leaves partial, recoloured and unrelated sheets alone. Width
/// is in pixels. Returns the Loobit slots eligible for full-colour sprites.
pub fn refresh(bank: &str, width: usize, rgba: &mut [u8]) -> LakeProfiles {
    let Some(stride) = width.checked_mul(4) else { return LakeProfiles::default() };
    if !bank.starts_with("mn_") || width == 0 || !width.is_multiple_of(8)
        || rgba.is_empty() || stride > rgba.len() / 8 || !rgba.len().is_multiple_of(stride)
        || !(rgba.len() / stride).is_multiple_of(8)
    {
        return LakeProfiles::default();
    }
    let columns = width / 8;
    let origin = |tile: usize| tile / columns * 8 * stride + tile % columns * 32;
    let tiles = (0..rgba.len() / 256)
        .map(|slot| indices(rgba, stride, origin(slot)))
        .collect::<Vec<_>>();
    let mut profiles = LakeProfiles(vec![None; tiles.len()]);
    for drawing in DRAWINGS {
        // No bank-wide tile number assumption. A single similar fleck in
        // another scene is insufficient to identify a complete drawing.
        let inherited = drawing.parts.iter().all(|&(old, _)| tiles.contains(&Some(old)));
        if !inherited && (drawing.profile.is_none()
            || !drawing.parts.iter().all(|&(_, new)| tiles.contains(&Some(new))))
        {
            continue;
        }
        for (slot, &key) in tiles.iter().enumerate() {
            let Some(key) = key else { continue };
            let Some(part) = drawing.parts.iter().position(|&(old, current)| {
                key == if inherited { old } else { current }
            }) else { continue };
            if let Some(first) = drawing.profile {
                profiles.0[slot] = Some(first + part);
            }
            if inherited {
                let current = drawing.parts[part].1;
                for i in 0..64 {
                    let at = origin(slot) + i / 8 * stride + i % 8 * 4;
                    let gray = 255 - ((current >> ((63 - i) * 2)) & 3) as u8 * 85;
                    rgba[at..at + 3].fill(gray);
                }
            }
        }
    }
    profiles
}
