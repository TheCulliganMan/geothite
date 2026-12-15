//! Match the curated Minnesota roster to the supplied pack's cries and front sprites.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::CompiledGamePack;
use crystal_audio::original_cry::CryDesignBook;
use serde::Deserialize;
use serde_json::{Value, json};

use super::png;

#[derive(Deserialize)]
struct Roster {
    families: Vec<Family>,
}

#[derive(Deserialize)]
struct Family {
    id: String,
    rarity: Option<String>,
    members: Vec<Member>,
}

#[derive(Deserialize)]
struct Member {
    id: String,
    name: String,
    types: Vec<String>,
}

#[derive(Deserialize)]
struct Curation {
    active_species_count: usize,
    retired_families: Vec<RetiredFamily>,
}

#[derive(Deserialize)]
struct RetiredFamily {
    id: String,
}

/// Lists the pack's active regional cries in displayed Pokédex order.
///
/// Returns an error if the roster, notes, native artwork or cry assignments disagree.
pub(super) fn entries(pack: &CompiledGamePack) -> Result<Vec<Value>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota/pokemon");
    let read = |name: &str| fs::read(root.join(name)).with_context(|| format!("read {name}"));
    let roster: Roster = serde_json::from_slice(&read("roster.json")?)?;
    let curation: Curation = serde_json::from_slice(&read("roster-curation.json")?)?;
    let book: CryDesignBook = serde_json::from_slice(&read("cry-designs.json")?)?;
    let retired: BTreeSet<_> = curation
        .retired_families
        .into_iter()
        .map(|f| f.id)
        .collect();
    let numbers = pack.data().minnesota_dex_numbers();
    let mut ordered = BTreeMap::new();
    for family in roster.families {
        if retired.contains(&family.id) {
            continue;
        }
        let design = book
            .families
            .get(&family.id)
            .with_context(|| format!("missing cry designs for {}", family.id))?;
        for mut member in family.members {
            let token = member.name.to_ascii_uppercase();
            let number = *numbers
                .get(token.as_str())
                .with_context(|| format!("missing regional number for {token}"))?;
            let cry = pack
                .data()
                .pokemon_cries
                .get(&token)
                .with_context(|| format!("missing cry for {token}"))?;
            ensure!(
                cry.cry == format!("CRY_{}", member.id),
                "unexpected cry for {token}"
            );
            let variant = design
                .species
                .get(&member.id)
                .with_context(|| format!("missing cry notes for {token}"))?;
            let note = variant
                .character
                .strip_prefix(&format!("{}: ", member.name))
                .unwrap_or(&variant.character);
            for kind in &mut member.types {
                kind.get_mut(1..)
                    .context("invalid species type")?
                    .make_ascii_lowercase();
            }
            let entry = json!({
                "id": cry.cry,
                "kind": "cry",
                "name": member.name,
                "number": number,
                "types": member.types,
                "family": family.id,
                "legendary": family.rarity.as_deref() == Some("legendary"),
                "image": front_image(pack, &token)?,
                "note": note
            });
            ensure!(
                ordered.insert(number, entry).is_none(),
                "duplicate regional number {number}"
            );
        }
    }
    ensure!(
        ordered.len() == curation.active_species_count
            && ordered.len() == numbers.len()
            && ordered
                .keys()
                .copied()
                .eq(1..=u16::try_from(numbers.len())?),
        "pack and curated regional roster disagree"
    );
    Ok(ordered.into_values().collect())
}

const SIDE: usize = 56;

fn front_image(pack: &CompiledGamePack, token: &str) -> Result<String> {
    let species = token.to_ascii_lowercase();
    let folder = format!("gfx/pokemon/{species}");
    let read = |file: &str| {
        pack.runtime_files()
            .get(&format!("{folder}/{file}"))
            .with_context(|| format!("missing {file} for {token}"))
    };
    let palette = read("normal.gbcpal")?;
    ensure!(palette.len() == 8, "invalid palette for {token}");
    let inks = std::array::from_fn(|i| u16::from_le_bytes([palette[2 * i], palette[2 * i + 1]]));
    let front = read("front.2bpp")?
        .get(..SIDE * SIDE / 4)
        .with_context(|| format!("truncated front sprite for {token}"))?;

    // Front tiles are row-major with two bitplanes interleaved per scanline.
    let mut indices = [0; SIDE * SIDE];
    for (tile, bytes) in front.as_chunks::<16>().0.iter().enumerate() {
        let start = tile / 7 * 8 * SIDE + tile % 7 * 8;
        for (row, pair) in bytes.as_chunks::<2>().0.iter().enumerate() {
            for x in 0..8 {
                let shift = 7 - x;
                indices[start + row * SIDE + x] =
                    ((pair[0] >> shift) & 1) | (((pair[1] >> shift) & 1) << 1);
            }
        }
    }
    let pixels = front_pixels(&species, &mut indices, inks);
    png::data_url(SIDE as u32, SIDE as u32, pixels.as_flattened())
}

fn front_pixels(species: &str, indices: &mut [u8], inks: [u16; 4]) -> Vec<[u8; 4]> {
    let mut mask =
        crystal_assets::sprite_mask::background(SIDE, SIDE, Some(species), |i| indices[i] == 0);
    crystal_assets::sprite_mask::finish_portrait(species, indices, [0, 1, 2, 3], Some(&mut mask));
    png::colored(indices, inks)
        .into_iter()
        .zip(mask)
        .map(|([r, g, b], clear)| [r, g, b, if clear { 0 } else { 255 }])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{SIDE, front_pixels};

    const INKS: [u16; 4] = [32767, 31, 1024, 0];

    #[test]
    fn exterior_paper_is_clear_but_eye_whites_remain() {
        let mut indices = [0; SIDE * SIDE];
        let eye = SIDE * 2 + 2;
        for i in [eye - SIDE, eye + SIDE, eye - 1, eye + 1] {
            indices[i] = 3;
        }
        let pixels = front_pixels("test", &mut indices, INKS);
        assert_eq!(pixels[eye], [255; 4]);
        assert_eq!(pixels[eye + 1], [0, 0, 0, 255]);
        assert_eq!(pixels[eye + 2][3], 0);
    }

    #[test]
    fn pyropine_branch_gap_is_clear_but_flame_is_white() {
        let mut indices = [3; SIDE * SIDE];
        for y in 19..22 {
            indices[y * SIDE + 32..y * SIDE + 38].fill(0);
        }
        let flame = 13 * SIDE + 33;
        indices[flame] = 0;
        let pixels = front_pixels("pyropine", &mut indices, INKS);
        assert_eq!(pixels[20 * SIDE + 35][3], 0);
        assert_eq!(pixels[flame], [255; 4]);
        assert_eq!(pixels.iter().filter(|p| p[3] == 0).count(), 18);
    }
}
