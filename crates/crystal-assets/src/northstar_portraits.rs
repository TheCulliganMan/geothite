//! Native four-ink portrait finishing for the curated Northstar roster.
//!
//! The two palettes share one drawing. Work in its original index space and
//! keep both the coloured PNG and the native tile bank in lockstep.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::CompiledGamePack;
use crate::minnesota_pokemon_graphics;
use crate::minnesota_pokemon_pixel_art as art;
use crate::minnesota_sprite_sheet::{MinnesotaSheet, SpriteView};
use crate::northstar_regional_roster::RegionalRoster;

const DETAILS: &str =
    include_str!("../../../planning/minnesota/pokemon/sprites/northstar-v01/portrait-details.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Details {
    front: Vec<Stroke>,
    back: Vec<Stroke>,
}

/// Every painted pixel must still be on the intended flat area in the
/// original. A dot leaves the shared lighting in place.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stroke {
    x: usize,
    y: usize,
    base: u8,
    rows: Vec<String>,
}

impl Stroke {
    fn paint(&self, source: &[u8], result: &mut [u8], side: usize) -> Result<()> {
        ensure!(matches!(self.base, 1 | 2), "expected a coloured surface");
        ensure!(
            self.x < side && self.y < side && self.rows.len() <= side - self.y,
            "stroke outside portrait"
        );
        for (dy, row) in self.rows.iter().enumerate() {
            ensure!(row.len() <= side - self.x, "stroke crosses portrait edge");
            for (dx, ink) in row.bytes().enumerate() {
                if ink == b'.' {
                    continue;
                }
                let x = self.x + dx;
                let y = self.y + dy;
                let i = y * side + x;
                ensure!(
                    source[i] == self.base,
                    "stale portrait detail at ({x}, {y})"
                );
                ensure!(matches!(ink, b'0'..=b'3'), "unknown detail ink");
                result[i] = ink - b'0';
            }
        }
        Ok(())
    }
}

/// Applies one lighting pass to each parent portrait during edition assembly.
/// Fails on missing, inconsistent or unsupported native art.
pub(crate) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let mut details: BTreeMap<String, Details> = serde_json::from_str(DETAILS)?;
    for name in RegionalRoster::current()?.allowed {
        let accents = details.remove(&name);
        let root = format!("gfx/pokemon/{}", name.to_ascii_lowercase());
        let bytes = pack
            .runtime_files
            .get(&format!("{root}/normal.gbcpal"))
            .with_context(|| format!("missing {name} palette"))?;
        ensure!(bytes.len() == 8, "expected four {name} inks");
        let palette = std::array::from_fn(|i| u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]));
        ensure!(
            palette[0] == 0x7fff && palette[3] == 0,
            "{name} palette endpoints"
        );
        for view in [SpriteView::Front, SpriteView::Back] {
            let strokes = match (&accents, view) {
                (Some(details), SpriteView::Front) => details.front.as_slice(),
                (Some(details), SpriteView::Back) => details.back.as_slice(),
                _ => &[],
            };
            let stem = format!("{root}/{}", view.suffix());
            let png = format!("{stem}.png");
            let tiles = format!("{stem}.2bpp");
            let files = &mut pack.runtime_files;
            let (image, bank) = finish(
                files.get(&png).with_context(|| format!("missing {png}"))?,
                files
                    .get(&tiles)
                    .with_context(|| format!("missing {tiles}"))?,
                palette,
                view,
                strokes,
            )
            .with_context(|| format!("finish {stem}"))?;
            files.insert(png, image);
            files.insert(tiles, bank);
        }
    }
    ensure!(
        details.is_empty(),
        "portrait details refer to inactive species"
    );
    Ok(())
}

/// Validates a native portrait and returns its row-major four-ink indices.
/// Back tiles are stored in columns. Front tiles are stored in rows.
///
/// # Errors
/// Rejects malformed, wrongly sized or translucent images, foreign colors and
/// tile banks that disagree with the supplied PNG.
pub fn northstar_portrait_indices(
    image: &[u8],
    bank: &[u8],
    palette: [u16; 4],
    back: bool,
) -> Result<Vec<u8>> {
    let side = if back {
        SpriteView::Back
    } else {
        SpriteView::Front
    }
    .canvas();
    let sheet = MinnesotaSheet::from_png(image)?;
    ensure!(
        sheet.width == side && sheet.height == side,
        "portrait dimensions"
    );
    let inks = art::colored(&[0, 1, 2, 3], palette);
    let mut source = Vec::with_capacity(side * side);
    for y in 0..side {
        for x in 0..side {
            ensure!(sheet.alpha(x, y) == Some(255), "expected opaque keyed PNG");
            let pixel = sheet.pixel(x, y).context("portrait pixel")?;
            let ink = inks
                .iter()
                .position(|&rgb| pixel == rgb)
                .context("unknown portrait ink")?;
            source.push(ink as u8);
        }
    }
    ensure!(
        minnesota_pokemon_graphics::encode_bitplanes(&source, side, back) == bank,
        "PNG and native tiles disagree"
    );
    Ok(source)
}

fn finish(
    image: &[u8],
    bank: &[u8],
    palette: [u16; 4],
    view: SpriteView,
    strokes: &[Stroke],
) -> Result<(Vec<u8>, Vec<u8>)> {
    let side = view.canvas();
    let columns = view == SpriteView::Back;
    let source = northstar_portrait_indices(image, bank, palette, columns)?;
    let inks = art::colored(&[0, 1, 2, 3], palette);
    // Several species put their lighter accent in the second slot.
    let luma = |[r, g, b]: [u8; 3]| 299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b);
    let light = if luma(inks[1]) > luma(inks[2]) { 1 } else { 2 };
    // Keep black contours on ice and other pale subjects where both
    // intermediate inks are brighter than mid-grey.
    let pale = luma(inks[1]).min(luma(inks[2])) > 128_000;
    let outside = exterior(&source, side);
    let mut pixels = shade(&source, &outside, side, light, pale);
    for stroke in strokes {
        stroke.paint(&source, &mut pixels, side)?;
    }
    ensure!(pixels != source, "no supported portrait strokes");
    ensure!(exterior(&pixels, side) == outside, "changed silhouette");
    Ok((
        art::png_rgb(side, side, &art::colored(&pixels, palette))?,
        minnesota_pokemon_graphics::encode_bitplanes(&pixels, side, columns),
    ))
}

// Match the battle renderer's four-connected border fill. Enclosed white
// pixels belong to the subject, including eyes, snow, and pale markings.
fn exterior(pixels: &[u8], side: usize) -> Vec<bool> {
    let mut outside = vec![false; pixels.len()];
    let mut stack = Vec::new();
    let mut visit = |i: usize, stack: &mut Vec<usize>| {
        if pixels[i] == 0 && !outside[i] {
            outside[i] = true;
            stack.push(i);
        }
    };
    for i in 0..side {
        for edge in [i, pixels.len() - 1 - i, side * i, side * (i + 1) - 1] {
            visit(edge, &mut stack);
        }
    }
    while let Some(i) = stack.pop() {
        if i >= side {
            visit(i - side, &mut stack);
        }
        if i + side < pixels.len() {
            visit(i + side, &mut stack);
        }
        if !i.is_multiple_of(side) {
            visit(i - 1, &mut stack);
        }
        if i % side + 1 < side {
            visit(i + 1, &mut stack);
        }
    }
    outside
}

fn neighbors(i: usize, side: usize) -> [usize; 8] {
    let above = i - side;
    let below = i + side;
    [
        above - 1,
        above,
        above + 1,
        i - 1,
        i + 1,
        below - 1,
        below,
        below + 1,
    ]
}

/// Selectively ink the upper-left and lower-right contours. Reflect light on
/// broad shapes and deepen their undersides, leaving thin anatomy alone.
fn shade(source: &[u8], outside: &[bool], side: usize, light: u8, pale: bool) -> Vec<u8> {
    let dark = 3 - light;
    let mut strokes = vec![None; source.len()];
    for y in 1..side - 1 {
        for x in 1..side - 1 {
            let i = y * side + x;
            let ink = source[i];
            if ink == 0 {
                continue;
            }
            let nw = i - side - 1;
            let se = i + side + 1;
            if ink == 3 {
                if !pale
                    && (outside[i - side] || outside[i - 1])
                    && source[i + side] != 0
                    && source[i + 1] != 0
                    && (source[se] == light || source[se] == 3)
                {
                    strokes[i] = Some(dark);
                }
                continue;
            }
            let adjacent = neighbors(i, side).map(|j| source[j]);
            let same = adjacent.iter().filter(|&&v| v == ink).count();
            if (outside[i + side] || outside[i + 1])
                && !outside[i - side]
                && !outside[i - 1]
                && source[nw] != 0
                && same >= 2
            {
                strokes[i] = Some(3);
                continue;
            }
            if adjacent.contains(&0) {
                continue;
            }
            // Probe the actual silhouette. Clipped back portraits do not
            // get an artificial rim along the bottom of the canvas.
            let exposed = |dx: isize, dy: isize| {
                let x = x.wrapping_add_signed(dx);
                let y = y.wrapping_add_signed(dy);
                x < side && y < side && outside[y * side + x]
            };
            if same >= 5
                && source[se] == ink
                && source[i + side] == ink
                && (exposed(-2, -2) || exposed(-1, -3))
                && !exposed(2, 2)
            {
                strokes[i] = Some(if pale || ink == light { 0 } else { light });
            } else if ink == light
                && same >= 4
                && source[nw] == ink
                && source[i - side] == ink
                && (exposed(2, 2) || exposed(2, 3) || exposed(1, 4))
                && !exposed(-2, -2)
            {
                strokes[i] = Some(dark);
            }
        }
    }
    // Keep connected strokes only. A single isolated highlight reads as
    // speckle at the native resolution.
    let mut result = source.to_vec();
    for (i, &stroke) in strokes.iter().enumerate() {
        if let Some(ink) = stroke
            && neighbors(i, side)
                .iter()
                .any(|&j| strokes[j] == stroke && source[j] == source[i])
        {
            result[i] = ink;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use anyhow::{Context, Result};

    use super::{DETAILS, Details, apply, exterior, finish, shade};
    use crate::minnesota_pokemon_graphics;
    use crate::minnesota_pokemon_pixel_art as art;
    use crate::minnesota_sprite_sheet::SpriteView;
    use crate::northstar_regional_roster::RegionalRoster;

    #[test]
    fn lights_flat_planes_but_preserves_eyes_and_transparency() -> Result<()> {
        let palette = [0x7fff, 0x2946, 0x325f, 0];
        for view in [SpriteView::Front, SpriteView::Back] {
            let side = view.canvas();
            let mut source = vec![0; side * side];
            for y in 4..23 {
                for x in 12..39 {
                    source[y * side + x] = if matches!(x, 12 | 38) || matches!(y, 4 | 22) {
                        3
                    } else {
                        2
                    };
                }
            }
            let eye = 10 * side + 20;
            source[eye..eye + 4].copy_from_slice(&[3, 0, 3, 3]);
            let outside = exterior(&source, side);
            assert!(!outside[eye + 1]);
            let expected = shade(&source, &outside, side, 2, false);
            assert_eq!(expected[5 * side + 26], 0, "upper rim catches light");
            assert_eq!(expected[21 * side + 26], 1, "lower edge in shade");
            assert_eq!(&expected[eye..eye + 4], &[3, 0, 3, 3]);
            assert_eq!(exterior(&expected, side), outside);
            let encode = |indices| {
                minnesota_pokemon_graphics::encode_bitplanes(
                    indices,
                    side,
                    view == SpriteView::Back,
                )
            };
            let png = |indices| art::png_rgb(side, side, &art::colored(indices, palette));
            let original = png(&source)?;
            let updated = finish(&original, &encode(&source), palette, view, &[])?;
            assert_eq!(updated, (png(&expected)?, encode(&expected)));
            assert!(finish(&original, &updated.1, palette, view, &[]).is_err());
        }
        Ok(())
    }

    #[test]
    fn details_cover_both_views_and_reject_changed_underpainting() -> Result<()> {
        let roster = RegionalRoster::current()?;
        let details: BTreeMap<String, Details> = serde_json::from_str(DETAILS)?;
        for (name, pair) in details {
            assert!(roster.allowed.contains(&name));
            for (view, strokes) in [
                (SpriteView::Front, pair.front),
                (SpriteView::Back, pair.back),
            ] {
                let side = view.canvas();
                assert!(!strokes.is_empty());
                for stroke in strokes {
                    let mut source = vec![stroke.base; side * side];
                    let mut result = source.clone();
                    stroke.paint(&source, &mut result, side)?;
                    assert_ne!(result, source);
                    assert!(stroke.paint(&result, &mut source, side).is_err());
                }
            }
        }
        Ok(())
    }

    #[test]
    fn pack_polish_only_changes_active_portrait_pairs() -> Result<()> {
        let Some(path) = std::env::var_os("NORTHSTAR_PORTRAIT_PARENT") else {
            return Ok(());
        };
        let mut pack = crate::read_verified_compiled_game_pack(path)?;
        let before = pack.runtime_files.clone();
        apply(&mut pack)?;
        assert_eq!(before.len(), pack.runtime_files.len());
        let roster = RegionalRoster::current()?;
        let mut changed = 0;
        for (key, data) in before {
            if pack.runtime_files[&key] != data {
                let key = key.strip_prefix("gfx/pokemon/").context("portrait path")?;
                let (species, asset) = key.split_once('/').context("portrait file")?;
                assert!(roster.allowed.contains(&species.to_ascii_uppercase()));
                assert!(matches!(
                    asset,
                    "front.png" | "front.2bpp" | "back.png" | "back.2bpp"
                ));
                changed += 1;
            }
        }
        assert_eq!(changed, 4 * roster.allowed.len());
        Ok(())
    }
}
