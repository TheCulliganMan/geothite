//! Pair the native trainer banks with full-color portraits and field poses.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, minnesota_pokemon_pixel_art,
    northstar_journey_revision, northstar_trainers_revision,
};

const GYMS: [(&str, &str); 2] = [
    (
        "5c3dafd004c78f97accb0f0d12d615e562aa031a4c2cd4d01c677bd3cd5d765e",
        "df9f206b7752a6e7af1fb98af75fde1466f95d8ef8087b7bf6c670bd0efd728f",
    ),
    (
        "b243c07c63c8a74e46f119c40266bb1f6d8d1563a5cb9a2769d2640ce6b92c64",
        "95d8a41a7ee19d777260f84ee023317bb1a15e07411fddd0b63fb501f87ec093",
    ),
];
const ART: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../planning/minnesota/npcs/northstar-v02"
);
const POSES: [&str; 6] = [
    "down_idle",
    "up_idle",
    "left_idle",
    "down_step",
    "up_step",
    "left_step",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Portrait {
    id: String,
    palette: Vec<String>,
    battle_rows: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    id: String,
    palette: Vec<String>,
    overworld_frames: [Frame; 6],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    pose: String,
    rows: Vec<String>,
}

/// Builds the standard and hosted Cast editions from their matching Gyms archives.
///
/// # Errors
/// Rejects an unknown parent, incomplete or invalid sprite banks, and a mismatch
/// between the hosted overlays and the independently updated hosted archive.
pub fn build_northstar_cast(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(standard, hosted, GYMS, 18, "northstar-cast-v1", install)
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    for id in northstar_trainers_revision::install(pack)? {
        let portrait = portrait_png(&id).with_context(|| format!("{id} portrait"))?;
        let field = field_png(&id).with_context(|| format!("{id} field art"))?;
        let stem = northstar_trainers_revision::field_name(&id);
        pack.runtime_files
            .insert(format!("gfx/trainers/{id}.color.png"), portrait);
        pack.runtime_files
            .insert(format!("gfx/sprites/{stem}.color.png"), field);
    }
    Ok(())
}

fn palette(colors: &[String], limit: usize) -> Result<Vec<[u8; 4]>> {
    ensure!((2..=limit).contains(&colors.len()), "invalid palette size");
    let mut inks = Vec::with_capacity(colors.len());
    for color in colors {
        let hex = color.strip_prefix('#').context("expected #RRGGBB")?;
        ensure!(
            hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid color {color}"
        );
        let [_, r, g, b] = u32::from_str_radix(hex, 16)?.to_be_bytes();
        inks.push([r, g, b, 255]);
    }
    // Reserve index zero for transparency. Opaque white is a valid visible ink.
    inks[0] = [0; 4];
    Ok(inks)
}

fn pixels(rows: &[String], side: usize, inks: &[[u8; 4]]) -> Result<Vec<[u8; 4]>> {
    ensure!(
        rows.len() == side && rows.iter().all(|r| r.len() == side),
        "expected {side}×{side} grid"
    );
    let mut pixels = Vec::with_capacity(side * side);
    for row in rows {
        for ch in row.bytes() {
            let index = match ch {
                b'.' => 0,
                b'1'..=b'9' => ch - b'0',
                b'a'..=b'z' => ch - b'a' + 10,
                _ => anyhow::bail!("invalid pixel {:?}", char::from(ch)),
            };
            pixels.push(
                *inks
                    .get(usize::from(index))
                    .context("unknown palette index")?,
            );
        }
    }
    ensure!(
        pixels.contains(&[0; 4]) && pixels.iter().any(|p| p[3] == 255),
        "expected a visible sprite with a transparent background"
    );
    Ok(pixels)
}

fn portrait_png(id: &str) -> Result<Vec<u8>> {
    let path = Path::new(ART).join("portraits").join(format!("{id}.json"));
    let art: Portrait = serde_json::from_slice(&fs::read(&path)?)?;
    ensure!(art.id == id, "portrait identity mismatch");
    let colors = palette(&art.palette, 36)?;
    let pixels = pixels(&art.battle_rows, 56, &colors)?;
    minnesota_pokemon_pixel_art::png_rgba(56, 56, &pixels)
}

fn field_png(id: &str) -> Result<Vec<u8>> {
    let path = Path::new(ART).join("field").join(format!("{id}.json"));
    let art: Field = serde_json::from_slice(&fs::read(&path)?)?;
    ensure!(art.id == id, "field identity mismatch");
    let colors = palette(&art.palette, 16)?;
    let mut sheet = Vec::with_capacity(16 * 96);
    for (frame, pose) in art.overworld_frames.iter().zip(POSES) {
        ensure!(frame.pose == pose, "expected {pose}");
        let tile = pixels(&frame.rows, 16, &colors).with_context(|| pose)?;
        ensure!(
            !sheet
                .as_chunks::<256>()
                .0
                .iter()
                .any(|old| old == tile.as_slice()),
            "duplicate {pose} frame"
        );
        sheet.extend(tile);
    }
    minnesota_pokemon_pixel_art::png_rgba(16, 96, &sheet)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use anyhow::{Context, Result};

    use super::{ART, field_png, palette, pixels, portrait_png};
    use crate::minnesota_sprite_sheet::MinnesotaSheet;

    #[test]
    fn transparent_background_and_opaque_white_are_distinct() -> Result<()> {
        let colors = vec!["#ffffff".to_owned(); 36];
        let inks = palette(&colors, 36)?;
        let rows = [".1".to_owned(), "az".to_owned()];
        let tile = pixels(&rows, 2, &inks)?;
        assert_eq!(tile, [[0; 4], [255; 4], [255; 4], [255; 4]]);
        assert!(pixels(&rows, 2, &inks[..16]).is_err());
        assert!(palette(&colors, 16).is_err());
        assert!(pixels(&["01".into(), "..".into()], 2, &inks).is_err());
        Ok(())
    }

    #[test]
    fn full_cast_has_distinct_visible_portraits_and_walking_frames() -> Result<()> {
        let mut faces = BTreeSet::new();
        let mut steps = BTreeSet::new();
        for item in fs::read_dir(Path::new(ART).join("portraits"))? {
            let path = item?.path();
            let id = path.file_stem().and_then(|s| s.to_str()).context("name")?;
            let portrait = portrait_png(id).with_context(|| id.to_owned())?;
            let image = MinnesotaSheet::from_png(&portrait)?;
            assert_eq!((image.width, image.height), (56, 56));
            assert!(faces.insert(portrait), "duplicate {id} portrait");
            let field = field_png(id).with_context(|| id.to_owned())?;
            let sheet = MinnesotaSheet::from_png(&field)?;
            assert_eq!((sheet.width, sheet.height), (16, 96));
            for frame in 0..6 {
                let mut pose = Vec::with_capacity(256);
                for y in frame * 16..(frame + 1) * 16 {
                    for x in 0..16 {
                        let rgb = sheet.pixel(x, y).context("field pixel")?;
                        let alpha = sheet.alpha(x, y).context("field alpha")?;
                        assert!(matches!(alpha, 0 | 255));
                        pose.push((rgb, alpha));
                    }
                }
                assert!(steps.insert(pose), "duplicate {id} frame {frame}");
            }
        }
        assert_eq!((faces.len(), steps.len()), (51, 306));
        Ok(())
    }
}
