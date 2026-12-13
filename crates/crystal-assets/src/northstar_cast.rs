//! Pair the native trainer banks with full-color portraits and field poses.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, cast_pixels, minnesota_pokemon_pixel_art,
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

fn portrait_png(id: &str) -> Result<Vec<u8>> {
    let path = Path::new(ART).join("portraits").join(format!("{id}.json"));
    let pixels = cast_pixels::portrait(id, &fs::read(path)?)?;
    minnesota_pokemon_pixel_art::png_rgba(56, 56, &pixels)
}

fn field_png(id: &str) -> Result<Vec<u8>> {
    let path = Path::new(ART).join("field").join(format!("{id}.json"));
    let sheet = cast_pixels::field(id, &fs::read(path)?)?;
    minnesota_pokemon_pixel_art::png_rgba(16, 96, &sheet)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use anyhow::{Context, Result};

    use super::{ART, field_png, portrait_png};
    use crate::minnesota_sprite_sheet::MinnesotaSheet;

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
