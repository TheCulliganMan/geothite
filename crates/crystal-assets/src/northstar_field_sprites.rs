//! Contrast for the three visible inks of 16×16 party and field miniatures.
//! All six poses share a palette. Keep their exact pixels, alpha, and gait.

use anyhow::{Context, Result, ensure};

use crate::CompiledGamePack;
use crate::minnesota_overworld_sprites;
use crate::northstar_regional_roster::RegionalRoster;

/// Checks the installed walking banks and adjusts their two field palettes.
/// Fails on incomplete banks, disagreeing PNGs or invalid colour data.
pub(crate) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let files = &mut pack.runtime_files;
    for name in RegionalRoster::current()?.allowed {
        let stem = format!("gfx/pokemon/{}/overworld", name.to_ascii_lowercase());
        let Some(tiles) = files.get(&format!("{stem}.2bpp")) else {
            // Later additions without an authored walking bank use party art only.
            continue;
        };
        let indices = minnesota_overworld_sprites::decode_overworld_bitplanes(tiles)
            .with_context(|| format!("{name} walking bank"))?;
        let image = files
            .get(&format!("{stem}.png"))
            .with_context(|| format!("{name} walking sheet"))?;
        minnesota_overworld_sprites::validate_indexed_png(image, &indices)
            .with_context(|| format!("{name} walking pixels"))?;
        for suffix in [".gbcpal", "-shiny.gbcpal"] {
            let key = format!("{stem}{suffix}");
            let bytes = files
                .get_mut(&key)
                .with_context(|| format!("missing {key}"))?;
            *bytes = field_palette(bytes).with_context(|| format!("adjust {key}"))?;
        }
    }
    Ok(())
}

// Nine steps separate black, shadow and light on the 0..31 scale. Leave
// five steps above the light so pale accents show against a white menu.
const GAP: u32 = 9;
const LIGHT_LIMIT: u32 = 26;

/// Separates the two coloured inks while preserving their order and hue.
/// Returns an error for an invalid four-word RGB555 field palette.
pub(crate) fn field_palette(bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(bytes.len() == 8, "expected four RGB555 words");
    let mut palette: [u16; 4] =
        std::array::from_fn(|i| u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]));
    ensure!(
        palette[0] == 0x7fff
            && palette[3] == 0
            && palette[1] != palette[2]
            && palette[1..3].iter().all(|c| (1..0x7fff).contains(c)),
        "expected two distinct field colours between white and black"
    );
    let (shadow, light) = if luma(palette[1]) <= luma(palette[2]) {
        (1, 2)
    } else {
        (2, 1)
    };
    let low = rounded_luma(palette[shadow]);
    let high = rounded_luma(palette[light]);
    // Share a shortfall between the two inks, leaving a good ramp untouched.
    let shortfall = GAP.saturating_sub(high - low);
    let floor = low
        .saturating_sub(shortfall / 2)
        .clamp(GAP, LIGHT_LIMIT - GAP);
    palette[shadow] = at_luma(palette[shadow], floor);
    palette[light] = at_luma(palette[light], high.clamp(floor + GAP, LIGHT_LIMIT));
    Ok(palette.into_iter().flat_map(u16::to_le_bytes).collect())
}

fn channels(word: u16) -> [u32; 3] {
    [0, 5, 10].map(|shift| u32::from((word >> shift) & 31))
}

fn luma(word: u16) -> u32 {
    let [r, g, b] = channels(word);
    299 * r + 587 * g + 114 * b
}

fn rounded_luma(word: u16) -> u32 {
    (luma(word) + 500) / 1000
}

fn at_luma(word: u16, target: u32) -> u16 {
    if rounded_luma(word) == target {
        return word;
    }
    let source = luma(word);
    let target = target * 1000;
    let rgb = channels(word);
    let peak = rgb[0].max(rgb[1]).max(rgb[2]);
    let [r, g, b] = rgb.map(|channel| {
        if peak * target <= 31 * source {
            (channel * target + source / 2) / source
        } else {
            // Scaling from black would clip the brightest channel. Pin it to
            // 31 and scale distances from white together to retain the hue.
            let range = peak * 1000 - source;
            31 - ((peak - channel) * (31_000 - target) + range / 2) / range
        }
    });
    (r | g << 5 | b << 10) as u16
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::{GAP, LIGHT_LIMIT, field_palette, luma, rounded_luma};

    fn bytes(words: [u16; 4]) -> Vec<u8> {
        words.into_iter().flat_map(u16::to_le_bytes).collect()
    }

    #[test]
    fn preserves_good_inks_and_rejects_ambiguous_palettes() -> Result<()> {
        let pouchid = bytes([32767, 13151, 7686, 0]);
        assert_eq!(field_palette(&pouchid)?, pouchid);
        assert!(field_palette(&pouchid[1..]).is_err());
        for word in [0, 7686, 32767, 0x8000] {
            assert!(field_palette(&bytes([32767, word, 7686, 0])).is_err());
        }
        Ok(())
    }

    #[test]
    fn field_inks_retain_order_and_settle_in_one_pass() -> Result<()> {
        for (a, b) in [(1, 2), (31, 31 << 10), (0x7ffe, 0x7ffd), (0x7100, 0x6080)] {
            for (a, b) in [(a, b), (b, a)] {
                let result = field_palette(&bytes([32767, a, b, 0]))?;
                let first = u16::from_le_bytes([result[2], result[3]]);
                let second = u16::from_le_bytes([result[4], result[5]]);
                assert_eq!(luma(a) < luma(b), luma(first) < luma(second));
                let x = rounded_luma(first);
                let y = rounded_luma(second);
                assert!(x.min(y) >= GAP && x.max(y) <= LIGHT_LIMIT && x.abs_diff(y) >= GAP);
                assert_eq!(field_palette(&result)?, result);
            }
        }
        Ok(())
    }
}
