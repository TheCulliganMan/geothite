//! Fit the opening town and its three rooms to the Mothlight drawings.
//! All four maps keep their entrances, events and per-quadrant permissions.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};

use super::{Atlas, Scene, Sheet};
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, authored_town_publication,
    northstar_cave_overhaul, northstar_journey_revision,
};

const TOWN: &str = "MnWinona";
const LAB: &str = "MnWinonaFieldStation";
const KITCHEN: &str = "MnWinonaHome1F";
const LOFT: &str = "MnWinonaHome2F";

const LAYOUT: &str = include_str!("../../../planning/minnesota/revisions/winona-v01/town.txt");
const RIVERFRONT: &str =
    include_str!("../../../planning/minnesota/revisions/winona-v01/riverfront.json");
const FIELD_STATION: &str =
    include_str!("../../../planning/minnesota/revisions/winona-v01/field-station.json");
const HOME: &str = include_str!("../../../planning/minnesota/revisions/winona-v01/home.json");

const MOTHLIGHT_R4: [(&str, &str); 2] = [
    (
        "0d6d73738608c14be00264806594e2d64e7cf3c837d2f4e07cf30b7fbf213c10",
        "c7be7ae099f30f22432e18fb8936ee2afa0be79f5187432eaaeef4029622846e",
    ),
    (
        "1455897ca1ad05515c34b41a04b7d5359433c2e58415ac3bdbc2d559bc95e86a",
        "ccd441d5cd13f4f9bcc2d15551cd1359fbabcd773143f81fa1d3ec571e6bc6d7",
    ),
];

/// Paints the Winona riverfront and opening rooms in raw and hosted editions.
/// The source archives and their inherited checkpoints remain valid parents.
///
/// # Errors
/// Rejects unexpected Mothlight r4 archives, invalid art, changed collision,
/// ambiguous shape bindings or any mismatch between raw and hosted overlays.
pub fn build_northstar_winona_riverfront(
    raw: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        raw,
        hosted,
        MOTHLIGHT_R4,
        17,
        "northstar-winona-riverfront-v1",
        install,
    )
}

fn atlas(source: &str) -> Result<Atlas> {
    let atlas: Atlas = serde_json::from_str(source)?;
    for (name, art) in &atlas.motifs {
        art.check(&atlas.inks).with_context(|| name.clone())?;
    }
    Ok(atlas)
}

pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    for source in [RIVERFRONT, FIELD_STATION, HOME] {
        let mut art = atlas(source)?;
        for (name, scene) in std::mem::take(&mut art.rooms) {
            paint(pack, &name, scene, &art).with_context(|| format!("Winona art in {name}"))?;
        }
    }
    Ok(())
}

// The twin dots preserve the current facade, seam, landing or other terrain.
// Hex addresses choose the *shape* below each illustration. In particular,
// 0a lends the limestone faces the connected 3D mountain bank, not a pine.
fn riverfront(map: &mut MapModule, sheet: &mut Sheet, parents: &BTreeMap<u16, u16>) -> Result<()> {
    let (w, h) = (
        usize::from(map.attributes.width),
        usize::from(map.attributes.height),
    );
    ensure!(
        w == 16 && h == 14 && LAYOUT.lines().count() == h,
        "town extent"
    );
    let mut keep: BTreeSet<_> = map.blocks.iter().copied().collect();
    keep.extend(parents.values().copied());
    keep.extend([0, u16::from(map.attributes.border_block)]);
    for (y, line) in LAYOUT.lines().enumerate() {
        ensure!(line.split_ascii_whitespace().count() == w, "town row {y}");
        for (x, cell) in line.split_ascii_whitespace().enumerate() {
            if cell == ".." {
                continue;
            }
            let id = u16::from_str_radix(cell, 16)?;
            ensure!(
                matches!(id, 1 | 2 | 4 | 0x0a | 0x35 | 0x59),
                "unknown terrain {cell}"
            );
            keep.insert(id);
            map.blocks[y * w + x] = id;
        }
    }

    // The private rail bank also carries unused city and cave recipes.
    // Release only their slots. Keep the original town's entire vocabulary,
    // all geometry donors, animated destinations and custom foregrounds.
    let mut live = BTreeSet::from([0x20, 0x38, 0x40, 0x5b, 0x71, 0x72, 0xb1, 0xb5]);
    live.extend(sheet.shades.keys().copied());
    for (i, block) in sheet.layout.as_chunks_mut::<16>().0.iter_mut().enumerate() {
        if keep.contains(&u16::try_from(i)?) {
            live.extend(block.iter().copied());
        } else {
            block.fill(0);
        }
    }
    sheet.available = (32..=254).filter(|id| !live.contains(id)).collect();
    Ok(())
}

// These fixtures have their own relief. Everything else keeps the original
// (pre-repaint) geometry while sampling the new texture.
fn fixture_at(name: &str, index: usize) -> Option<u16> {
    match (name, index) {
        (LAB, 15) => Some(0x59),
        (LAB, 16) => Some(0x5a),
        (LAB, 18) => Some(0x5b),
        (LAB, 19) => Some(0x5c),
        (LAB, 3) => Some(0x5d),
        (LAB, 4) | (KITCHEN, 6) => Some(0x5e),
        (LOFT, 1) => Some(0x50),
        _ => None,
    }
}

fn paint(pack: &mut CompiledGamePack, name: &str, mut scene: Scene, art: &Atlas) -> Result<()> {
    let old = pack.data.maps.get(name).context("missing opening map")?;
    let bank = &scene.source;
    ensure!(
        matches!(name, TOWN | LAB | KITCHEN | LOFT)
            && old.attributes.tileset_name == *bank
            && old.script_block_changes.is_empty()
            && scene.surfaces.is_empty()
            && scene.private.is_none(),
        "unexpected opening sheet"
    );
    let path = format!("data/tilesets/{bank}_repaint.json");
    let (source, mut parents): (String, BTreeMap<u16, u16>) = serde_json::from_slice(
        pack.runtime_files
            .get(&path)
            .context("missing shape bindings")?,
    )?;
    ensure!(source == *bank, "unexpected donor bank");
    let mut sheet = Sheet::private_room(pack, old)?;
    let mut map = old.clone();
    if name == TOWN {
        riverfront(&mut map, &mut sheet, &parents)?;
    }
    let terrain = map.blocks.clone();
    if name == LAB {
        // Assign the two benches first, left to right. The cutaway uses
        // these four addresses to distinguish them from older bookshelves.
        let (benches, rest) = scene.layers.into_iter().partition(|&(_, y, _)| y == 12);
        scene.layers = benches;
        sheet.paint(&mut map, &scene, art)?;
        scene.layers = rest;
    }
    sheet.paint(&mut map, &scene, art)?;
    for (i, &block) in map.blocks.iter().enumerate() {
        let collision = &sheet.definition.collision;
        let original = collision
            .get(&format!("{:02x}", old.blocks[i]))
            .context("source collision")?;
        ensure!(
            collision.get(&format!("{block:02x}")) == Some(original),
            "changed collision in block {i}"
        );
        let from = terrain[i];
        if let Some(fixture) = fixture_at(name, i) {
            ensure!(
                block == fixture && !parents.contains_key(&block),
                "unexpected model address at block {i}"
            );
        } else if block != from {
            let shape = parents.get(&from).copied().unwrap_or(from);
            if let Some(previous) = parents.insert(block, shape) {
                ensure!(previous == shape, "conflicting shape for {block:02x}");
            }
        }
    }
    pack.runtime_files
        .insert(path, serde_json::to_vec(&(source, parents))?);
    super::write_sheet(pack, bank, sheet)?;
    northstar_cave_overhaul::validate_native_art(pack, &map)?;
    authored_town_publication::replace(pack, map)
}

// The Mothlight provenance check compares against the pre-art source.
// Only the explicit terrain plan and the new modeled pieces change shapes.
#[cfg(test)]
pub(crate) fn expected_shape(map: &MapModule, index: usize, original: u16) -> Result<u16> {
    let shape = match (map.id.as_str(), index) {
        (TOWN, _) => {
            let stamp = LAYOUT
                .split_ascii_whitespace()
                .nth(index)
                .context("town shape")?;
            if stamp == ".." {
                original
            } else {
                u16::from_str_radix(stamp, 16)?
            }
        }
        _ => fixture_at(&map.id, index).unwrap_or(original),
    };
    Ok(shape)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use anyhow::{Context, Result};

    use super::{FIELD_STATION, HOME, KITCHEN, LAB, LOFT, RIVERFRONT, TOWN};
    use crate::authored_route_surface;

    #[test]
    fn native_drawings_fit_the_four_opening_maps() -> Result<()> {
        let mut maps = BTreeSet::new();
        for data in [RIVERFRONT, FIELD_STATION, HOME] {
            let atlas = super::atlas(data)?;
            let mut used = BTreeSet::new();
            for (name, room) in &atlas.rooms {
                assert!(maps.insert(name.clone()));
                let (width, height) = match name.as_str() {
                    TOWN => (64, 56),
                    KITCHEN => (20, 16),
                    LOFT => (16, 12),
                    LAB => (20, 24),
                    _ => anyhow::bail!("unexpected opening map {name}"),
                };
                for (x, y, key) in &room.layers {
                    let tile = atlas.motifs.get(key).context("missing drawing")?;
                    assert!(
                        *x + tile.colors[0].len() <= width && *y + tile.colors.len() <= height,
                        "{key} exceeds {name}"
                    );
                    used.insert(key);
                }
            }
            assert_eq!(used.len(), atlas.motifs.len());
        }
        assert_eq!(maps.len(), 4);
        Ok(())
    }

    #[test]
    #[ignore = "requires CRYSTAL_WINONA_PARENT pointing to a Mothlight r4 pack"]
    fn winona_keeps_opening_events_and_approaches() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_WINONA_PARENT").context("external Mothlight pack")?;
        let mut pack = crate::read_verified_compiled_game_pack(PathBuf::from(path))?;
        let mut before = [TOWN, LAB, LOFT, KITCHEN].map(|id| pack.data.maps[id].clone());
        super::install(&mut pack)?;
        for original in &mut before {
            let updated = &pack.data.maps[&original.id];
            assert_ne!(updated.blocks, original.blocks);
            original.blocks.clone_from(&updated.blocks);
            assert_eq!(&*original, updated, "non-layout changes to {}", original.id);
        }
        let lab = &pack.data.maps[LAB];
        assert_eq!(&lab.blocks[15..20], &[0x59, 0x5a, 0x4b, 0x5b, 0x5c]);
        assert_eq!(&lab.blocks[3..5], &[0x5d, 0x5e]);
        assert_eq!(pack.data.maps[LOFT].blocks[1], 0x50);
        assert_eq!(pack.data.maps[KITCHEN].blocks[6], 0x5e);
        let approaches = |name: &str, start, targets: &[[u16; 2]]| -> Result<()> {
            let map = &pack.data.maps[name];
            let occupied = map.objects.iter().map(|o| [o.x, o.y]).collect();
            let paths =
                authored_route_surface::walking_map_distances(&pack, map, start, &occupied)?;
            for point in targets {
                assert!(
                    paths.contains_key(point),
                    "blocked {name} approach at {point:?}"
                );
            }
            Ok(())
        };
        approaches(LOFT, [3, 3], &[[2, 3], [7, 1]])?;
        approaches(KITCHEN, [9, 1], &[[8, 4], [7, 5], [6, 6], [7, 6]])?;
        approaches(
            TOWN,
            [7, 8],
            &[
                [11, 6],
                [17, 8],
                [18, 20],
                [7, 24],
                [3, 18],
                [3, 19],
                [25, 8],
            ],
        )?;
        approaches(
            LAB,
            [4, 10],
            &[[4, 2], [5, 3], [6, 4], [7, 4], [8, 4], [3, 9], [5, 10]],
        )
    }
}
