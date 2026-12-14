//! Refresh an existing Northwoods guide from the installed battle portraits.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::{CompiledGamePack, northstar_portrait_indices, sprite_mask};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::minnesota_pokemon_pixel_art as art;
use super::sprite::SpriteView;
use super::{locations, read, string, swatches};

fn shiny_colors(text: &[u8]) -> Result<[[u16; 3]; 2]> {
    let mut lines = std::str::from_utf8(text)?.lines();
    let mut colors = [[0; 3]; 2];
    for color in &mut colors {
        let mut fields = lines
            .next()
            .and_then(|line| line.strip_prefix("RGB "))
            .context("expected shiny RGB row")?
            .split(',');
        for channel in color {
            *channel = fields.next().context("missing channel")?.trim().parse()?;
            ensure!(*channel < 32, "invalid RGB555 channel");
        }
        ensure!(fields.next().is_none(), "extra shiny channel");
    }
    ensure!(lines.next().is_none(), "extra shiny color");
    Ok(colors)
}

// The game keys the normal inks first. The same openings, white details
// and repaired back edges must survive the shiny palette substitution.
fn pictures(
    token: &str,
    view: SpriteView,
    mut indices: Vec<u8>,
    palettes: [[u16; 4]; 2],
) -> Result<[Vec<u8>; 2]> {
    let size = view.canvas();
    let clear = match view {
        SpriteView::Front => sprite_mask::background(size, size, Some(token), |i| indices[i] == 0),
        SpriteView::Back => sprite_mask::back_portrait(size, size, token, &mut indices, 0, 3),
    };
    let encode = |palette| {
        let pixels: Vec<_> = art::colored(&indices, palette)
            .into_iter()
            .zip(&clear)
            .map(|([r, g, b], &empty)| if empty { [0; 4] } else { [r, g, b, 255] })
            .collect();
        art::png_rgba(size, size, &pixels)
    };
    Ok([encode(palettes[0])?, encode(palettes[1])?])
}

fn replace_swatches(page: &mut String, id: &str, palette: &[u16; 4]) -> Result<()> {
    let start = page
        .find(&format!("id=\"palette-{id}\""))
        .context("missing palette panel")?;
    let start = start + page[start..].find('>').context("missing palette tag")? + 1;
    let end = start
        + page[start..]
            .find("</div>")
            .context("unterminated palette panel")?;
    page.replace_range(start..end, &swatches(palette));
    Ok(())
}

fn export_species(
    pack: &CompiledGamePack,
    entry: &mut Value,
    token: &str,
    page: &mut String,
    images: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let id = string(&entry["identity"]["id"]);
    ensure!(
        id.strip_prefix("MN_")
            .is_some_and(|n| n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit())),
        "invalid regional species ID"
    );
    let name = token.to_ascii_uppercase();
    let cry = pack
        .data()
        .pokemon_cries
        .get(&name)
        .context("missing regional cry")?;
    ensure!(
        cry.cry == format!("CRY_{id}") && page.contains(&format!("data-species=\"{id}\"")),
        "species ID mismatch"
    );
    let stem = id.to_ascii_lowercase().replace('_', "-");
    let file = |name: &str| {
        let key = format!("gfx/pokemon/{token}/{name}");
        pack.runtime_files()
            .get(&key)
            .with_context(|| format!("missing {key}"))
    };
    let bytes = file("normal.gbcpal")?;
    ensure!(bytes.len() == 8, "expected four normal inks");
    let normal = std::array::from_fn(|i| u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]));
    let colors = shiny_colors(file("shiny.pal")?)?;
    let [first, second] = colors.map(|[r, g, b]| r | (g << 5) | (b << 10));
    let shiny = [32767, first, second, 0];
    for view in [SpriteView::Front, SpriteView::Back] {
        let side = view.suffix();
        let indices = northstar_portrait_indices(
            file(&format!("{side}.png"))?,
            file(&format!("{side}.2bpp"))?,
            normal,
            view == SpriteView::Back,
        )?;
        let frames = pictures(token, view, indices, [normal, shiny])?;
        for (suffix, png) in ["", "-shiny"].into_iter().zip(frames) {
            let path = format!("{stem}-{side}{suffix}.png");
            ensure!(
                page.contains(&format!("/sprites/{path}\"")),
                "missing {path} link"
            );
            ensure!(images.insert(path, png).is_none(), "duplicate portrait");
        }
    }
    replace_swatches(page, "normal", &normal)?;
    replace_swatches(page, "shiny", &shiny)?;
    entry["normal_rgb555"] = json!(normal);
    entry["shiny_rgb555"] = json!(shiny);
    entry["profile"]["shiny_rgb5"] = json!(colors);
    Ok(())
}

fn release_name(index: &str) -> Result<&str> {
    let (_, suffix) = index
        .split_once("/pokedex/releases/")
        .context("missing release URL")?;
    let (name, _) = suffix.split_once('/').context("missing release folder")?;
    ensure!(
        !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
        "invalid release name"
    );
    Ok(name)
}

pub(super) fn publish(pack: &CompiledGamePack, source: &Path, output: &Path) -> Result<()> {
    let source = source.canonicalize()?;
    let output = output
        .parent()
        .context("output parent")?
        .canonicalize()?
        .join(output.file_name().context("output name")?);
    ensure!(
        !output.starts_with(&source) && !output.exists(),
        "choose a fresh output outside the source guide"
    );
    let index = fs::read_to_string(source.join("index.html"))?;
    let previous = release_name(&index)?;
    let mut catalog = read(&source.join("releases").join(previous).join("pokedex.json"))?;
    let mut numbers = pack.data().minnesota_dex_numbers();
    ensure!(
        !numbers.is_empty() && catalog["species_count"] == numbers.len(),
        "regional roster mismatch"
    );
    let mut images = BTreeMap::new();
    let mut pages = BTreeMap::new();
    for entry in catalog["species"]
        .as_array_mut()
        .context("missing active species")?
    {
        let identity = &entry["identity"];
        let name = string(&identity["name"]);
        let number = numbers
            .remove(name.to_ascii_uppercase().as_str())
            .with_context(|| format!("unknown or duplicate species {name}"))?;
        ensure!(
            identity["regional_number"] == number && name.bytes().all(|b| b.is_ascii_alphabetic()),
            "invalid guide entry for {name}"
        );
        let token = name.to_ascii_lowercase();
        let path = format!("species/{token}.html");
        let mut page = fs::read_to_string(source.join(&path))?;
        export_species(pack, entry, &token, &mut page, &mut images)
            .with_context(|| format!("export {token} portraits"))?;
        pages.insert(path, page);
    }
    ensure!(numbers.is_empty(), "guide is missing active species");

    // Version the rendered bytes too, so a mask correction invalidates old
    // images even if the game pack has not changed.
    let identity = pack.identity()?.content_hash;
    let mut digest = Sha256::new();
    digest.update(identity.as_bytes());
    for (name, png) in &images {
        digest.update(name);
        digest.update(png);
    }
    let hash = format!("{:x}", digest.finalize());
    let release = format!("portraits-{}", &hash[..16]);
    let old = format!("/pokedex/releases/{previous}/");
    let new = format!("/pokedex/releases/{release}/");
    locations::copy_release(&source, &output, &old, &new)?;
    let releases = output.join("releases");
    let assets = releases.join(&release);
    if previous != release {
        fs::rename(releases.join(previous), &assets)?;
    }
    for (name, png) in images {
        fs::write(assets.join("sprites").join(name), png)?;
    }
    for (path, page) in &pages {
        fs::write(output.join(path), page.replace(&old, &new))?;
    }
    catalog["portrait_pack_content_hash"] = json!(identity);
    catalog["original_art_preserved"] = json!(false);
    fs::write(
        assets.join("pokedex.json"),
        serde_json::to_string(&catalog)?.replace(&old, &new),
    )?;
    println!(
        "Exported four portraits per active species ({} species) under {new}",
        pages.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::{pictures, release_name, replace_swatches, shiny_colors};
    use crate::sprite::{MinnesotaSheet, SpriteView};

    const PALETTES: [[u16; 4]; 2] = [[32767, 31, 992, 0], [32767, 31744, 992, 0]];

    #[test]
    fn normal_and_shiny_share_white_details_and_a_transparent_exterior() -> Result<()> {
        let mut pixels = vec![1; 56 * 56];
        pixels[0] = 0;
        pixels[57] = 0;
        let [normal, shiny] = pictures("test", SpriteView::Front, pixels, PALETTES)?;
        for (bytes, color) in [(normal, [255, 0, 0]), (shiny, [0, 0, 255])] {
            let sheet = MinnesotaSheet::from_png(&bytes)?;
            assert_eq!(sheet.alpha(0, 0), Some(0));
            assert_eq!(sheet.alpha(1, 1), Some(255));
            assert_eq!(sheet.pixel(1, 1), Some([255; 3]));
            assert_eq!(sheet.pixel(2, 2), Some(color));
        }
        Ok(())
    }

    #[test]
    fn cropped_white_tail_survives_both_back_palettes() -> Result<()> {
        let mut pixels = vec![1; 48 * 48];
        for row in pixels.as_chunks_mut::<48>().0.iter_mut().skip(37) {
            row[8..18].fill(0);
            row[25] = 0;
        }
        for bytes in pictures("birchit", SpriteView::Back, pixels, PALETTES)? {
            let sheet = MinnesotaSheet::from_png(&bytes)?;
            assert_eq!(sheet.alpha(8, 47), Some(255));
            assert_eq!(sheet.alpha(25, 47), Some(0));
        }
        Ok(())
    }

    #[test]
    fn versioned_links_and_palette_updates_stay_bounded() -> Result<()> {
        assert_eq!(
            release_name("/pokedex/releases/regional-48/sprites/mn-001-front.png")?,
            "regional-48"
        );
        assert!(release_name("/pokedex/releases/../sprites/").is_err());
        let mut page = String::from("<div id=\"palette-shiny\" hidden>old</div>after");
        replace_swatches(&mut page, "shiny", &PALETTES[1])?;
        assert!(
            page.contains("hidden><i") && page.contains("#0000ff") && page.ends_with("</div>after")
        );
        assert_eq!(
            shiny_colors(b"RGB 0, 0, 31\nRGB 0, 31, 0\n")?,
            [[0, 0, 31], [0, 31, 0]]
        );
        assert!(shiny_colors(b"RGB 0, 0, 32\nRGB 0, 31, 0\n").is_err());
        Ok(())
    }
}
