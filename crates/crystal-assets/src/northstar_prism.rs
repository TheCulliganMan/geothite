//! Paired battle portrait revision for the Daybreak editions.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::minnesota_pokemon_graphics::encode_bitplanes;
use crate::minnesota_pokemon_pixel_art as art;
use crate::minnesota_sprite_sheet::SpriteView;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, northstar_friend, northstar_journey_revision,
    northstar_portrait_indices, sprite_mask,
};

const SHEETS: [&str; 5] = [
    include_str!("../../../planning/minnesota/pokemon/sprites/northstar-v01/prism/partner.json"),
    include_str!("../../../planning/minnesota/pokemon/sprites/northstar-v01/prism/valley.json"),
    include_str!("../../../planning/minnesota/pokemon/sprites/northstar-v01/prism/prairie.json"),
    include_str!("../../../planning/minnesota/pokemon/sprites/northstar-v01/prism/lakes.json"),
    include_str!("../../../planning/minnesota/pokemon/sprites/northstar-v01/prism/north.json"),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Portraits {
    // Keep the original Mayquip and Vergloom faces.
    front: Option<Vec<String>>,
    back: Vec<String>,
}

/// The source distinguishes opaque white from paper even though both encode
/// as zero. Check the exact mask the clients will use before writing either bank.
fn indices(name: &str, view: SpriteView, rows: &[String]) -> Result<Vec<u8>> {
    let side = view.canvas();
    ensure!(
        rows.len() == side && rows.iter().all(|row| row.len() == side),
        "expected a {side} by {side} drawing"
    );
    let mut pixels = Vec::with_capacity(side * side);
    let mut paper = Vec::with_capacity(side * side);
    for row in rows {
        for ink in row.bytes() {
            paper.push(ink == b'.');
            pixels.push(match ink {
                b'.' => 0,
                b'0'..=b'3' => ink - b'0',
                _ => anyhow::bail!("unknown ink"),
            });
        }
    }
    for edge in 0..side {
        ensure!(
            paper[edge]
                && paper[side * side - 1 - edge]
                && paper[edge * side]
                && paper[(edge + 1) * side - 1],
            "drawing touches the frame"
        );
    }
    let actual = match view {
        SpriteView::Front => sprite_mask::background(side, side, Some(name), |i| pixels[i] == 0),
        SpriteView::Back => {
            let mut rendered = pixels.clone();
            let mask = sprite_mask::back_portrait(side, side, name, &mut rendered, 0, 3);
            ensure!(rendered == pixels, "legacy crop correction changed artwork");
            mask
        }
    };
    ensure!(actual == paper, "mask changes white details or openings");
    ensure!((0..=3).all(|index| pixels.contains(&index)), "missing ink");
    Ok(pixels)
}

fn portraits() -> Result<BTreeMap<String, Portraits>> {
    let mut all = BTreeMap::new();
    for book in SHEETS {
        for (id, pair) in serde_json::from_str::<BTreeMap<String, Portraits>>(book)? {
            ensure!(
                pair.front.is_none() == matches!(id.as_str(), "MAYQUIP" | "VERGLOOM"),
                "unexpected front selection for {id}"
            );
            ensure!(!all.contains_key(&id), "duplicate portrait for {id}");
            all.insert(id, pair);
        }
    }
    ensure!(
        all.keys().eq(RegionalRoster::current()?.allowed.iter()),
        "portrait set differs from the active roster"
    );
    Ok(all)
}

fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    for (id, pair) in portraits()? {
        let name = id.to_ascii_lowercase();
        let root = format!("gfx/pokemon/{name}");
        let files = &mut pack.runtime_files;
        let bytes = files
            .get(&format!("{root}/normal.gbcpal"))
            .with_context(|| format!("missing palette for {id}"))?;
        ensure!(bytes.len() == 8, "expected four inks for {id}");
        let palette = std::array::from_fn(|i| u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]));
        for (view, drawing) in [
            (SpriteView::Front, pair.front),
            (SpriteView::Back, Some(pair.back)),
        ] {
            let Some(rows) = drawing else { continue };
            let stem = format!("{root}/{}", view.suffix());
            let png = format!("{stem}.png");
            let bank = format!("{stem}.2bpp");
            let back = view == SpriteView::Back;
            let original = northstar_portrait_indices(
                files.get(&png).with_context(|| format!("missing {png}"))?,
                files
                    .get(&bank)
                    .with_context(|| format!("missing {bank}"))?,
                palette,
                back,
            )?;
            let pixels = indices(&name, view, &rows).with_context(|| format!("compile {stem}"))?;
            ensure!(pixels != original, "unchanged {stem}");
            let side = view.canvas();
            files.insert(
                png,
                art::png_rgb(side, side, &art::colored(&pixels, palette))?,
            );
            files.insert(bank, encode_bitplanes(&pixels, side, back));
        }
    }
    Ok(())
}

/// Finish the active roster's front and back portraits in both Daybreak editions.
/// Each edition inherits the original checkpoint policy and both parent identities.
///
/// # Errors
/// Rejects unrecognized parents, inconsistent native artwork, and any difference
/// between the rebuilt hosted overlay and the independently updated hosted pack.
pub fn build_northstar_prism_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::DAYBREAK,
        32,
        "northstar-prism-v3",
        apply,
    )
}

#[cfg(test)]
mod tests {
    use std::env;

    use anyhow::{Context, Result};

    use crate::minnesota_pokemon_pixel_art;
    use crate::minnesota_sprite_sheet::{MinnesotaSheet, SpriteView};
    use crate::northstar_regional_roster::RegionalRoster;
    use crate::{northstar_portrait_indices, read_verified_compiled_game_pack};

    #[test]
    fn prism_native_drawings_preserve_opaque_ink_and_clear_frame_edges() -> Result<()> {
        let all = super::portraits()?;
        assert_eq!(all.len(), 225);
        for (id, pair) in all {
            let name = id.to_ascii_lowercase();
            if let Some(rows) = pair.front {
                super::indices(&name, SpriteView::Front, &rows)
                    .with_context(|| format!("{id} front"))?;
            }
            super::indices(&name, SpriteView::Back, &pair.back)
                .with_context(|| format!("{id} back"))?;
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires matching CRYSTAL_PRISM_PARENT and CRYSTAL_PRISM_TARGET archives"]
    fn prism_updates_only_active_portrait_pairs_and_save_lineage() -> Result<()> {
        let mut parent = read_verified_compiled_game_pack(env::var("CRYSTAL_PRISM_PARENT")?)?;
        let mut target = read_verified_compiled_game_pack(env::var("CRYSTAL_PRISM_TARGET")?)?;
        let roster = RegionalRoster::current()?;
        assert_eq!(roster.allowed.len(), 225);
        for name in roster.allowed {
            let root = format!("gfx/pokemon/{}", name.to_ascii_lowercase());
            let palette = &parent.runtime_files[&format!("{root}/normal.gbcpal")];
            assert_eq!(palette.len(), 8, "{name}");
            let colors =
                std::array::from_fn(|i| u16::from_le_bytes([palette[2 * i], palette[2 * i + 1]]));
            let inks = minnesota_pokemon_pixel_art::colored(&[0, 1, 2, 3], colors);
            for view in [SpriteView::Front, SpriteView::Back] {
                if matches!(name.as_str(), "MAYQUIP" | "VERGLOOM") && view == SpriteView::Front {
                    // Leave both files in the exact parent/target comparison below.
                    continue;
                }
                let stem = format!("{root}/{}", view.suffix());
                let mut changed = |extension: &str| -> Result<(Vec<u8>, Vec<u8>)> {
                    let key = format!("{stem}.{extension}");
                    let old = parent
                        .runtime_files
                        .remove(&key)
                        .with_context(|| format!("missing Daybreak {key}"))?;
                    let new = target
                        .runtime_files
                        .remove(&key)
                        .with_context(|| format!("missing Prism {key}"))?;
                    assert!(old != new, "unchanged {key}");
                    Ok((old, new))
                };
                let (prior_png, image) = changed("png")?;
                let (prior_tiles, tiles) = changed("2bpp")?;
                let png = MinnesotaSheet::from_png(&image)?;
                let back = view == SpriteView::Back;
                let prior = northstar_portrait_indices(&prior_png, &prior_tiles, colors, back)?;
                let current = northstar_portrait_indices(&image, &tiles, colors, back)?;
                assert!(prior != current, "{stem} changed only the container");
                let size = view.canvas();
                assert_eq!((png.width, png.height), (size, size), "{stem}");
                assert_eq!(tiles.len(), size * size / 4, "{stem}");
                for y in 0..size {
                    for x in 0..size {
                        let tile = match view {
                            SpriteView::Front => y / 8 * (size / 8) + x / 8,
                            SpriteView::Back => x / 8 * (size / 8) + y / 8,
                        };
                        let row = tile * 16 + y % 8 * 2;
                        let bit = 7 - x % 8;
                        let ink = ((tiles[row] >> bit) & 1) | (((tiles[row + 1] >> bit) & 1) << 1);
                        assert_eq!(png.alpha(x, y), Some(255), "{stem} {x},{y}");
                        assert_eq!(
                            png.pixel(x, y),
                            Some(inks[usize::from(ink)]),
                            "{stem} {x},{y}"
                        );
                    }
                }
            }
        }
        let policy = "data/northstar-save-compatibility.json";
        assert!(parent.runtime_files.remove(policy).is_some());
        assert!(target.runtime_files.remove(policy).is_some());
        assert!(
            parent.runtime_files == target.runtime_files,
            "unrelated art or files changed"
        );
        assert!(
            parent.data == target.data,
            "game data or music programs changed"
        );
        assert!(parent.compiled_audio == target.compiled_audio);
        assert!(parent.audio_manifest == target.audio_manifest);
        assert_eq!(parent.audio_compression, target.audio_compression);
        let index = target
            .report
            .manifests
            .iter()
            .position(|id| id == "northstar-prism-v3")
            .context("missing Prism marker")?;
        target.report.manifests.remove(index);
        assert!(
            parent.report == target.report,
            "unrelated compile report changes"
        );
        Ok(())
    }
}
