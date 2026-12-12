//! Install the Mothlight scenery and its original drawing addresses for 3D.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use crate::mothlight_lodge::{self, CEDAR, HALL};
use crate::northstar_trails::Trails;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, authored_route_surface, authored_town_geometry,
    mothlight_art, northstar_cave_overhaul, northstar_journey_revision,
};

const KEEPSAKES: [(&str, &str); 2] = [
    (
        "f4b3bbc3b451154a7361fe32f3829b6025ae9d91541385c8fdbce4b34041c583",
        "c692079fe22b516afe71424914b11eaf518ccb6ed6107d2902d64cf7dd494640",
    ),
    (
        "7b236778d5c0a09d944e176475e6fbc6f5cd32564275bc52c091cb1edf903e72",
        "9fd25d570876ab444f53ec3f7f891309cb6e87fc211dec1cd66711b249c77c2c",
    ),
];

/// Rebuilds the lodge and regional scenery with inherited checkpoint compatibility.
///
/// # Errors
/// Rejects unexpected Keepsakes archives, inconsistent hosted overlays, invalid
/// native artwork or collision changes outside the authored trails and cookbook aisle.
pub fn build_northstar_mothlight_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let trails = Trails::compile(raw_parent.pack())?;
    let editions = northstar_journey_revision::build_pair(
        raw_parent,
        hosted_parent,
        KEEPSAKES,
        16,
        "northstar-mothlight-v1",
        |pack| {
            mothlight_art::refresh(pack)?;
            mothlight_lodge::refresh_interiors(pack)?;
            crate::northstar_home_art::install(pack)?;
            crate::northstar_service_art::install(pack)?;
            trails.install(pack)?;
            crate::northstar_town_art::install(pack)?;
            crate::northstar_echoes_art::apply_scenery(pack)?;
            index_drawings(raw_parent.pack(), pack, &trails)?;
            crate::northstar_echoes_art::winona_riverfront::install(pack)
        },
    )?;
    verify_scenery(raw_parent.pack(), &editions[0], &trails)?;
    verify_scenery(hosted_parent.pack(), &editions[1], &trails)?;
    Ok(editions)
}

// Artwork can split one repeated block into many individual drawings. Record
// the original address while both maps are available. This keeps shape
// selection independent of glyph packing and of the order of the artists' edits.
fn index_drawings(
    parent: &CompiledGamePack,
    pack: &mut CompiledGamePack,
    trails: &Trails,
) -> Result<()> {
    let mut sheets = BTreeMap::new();
    for (id, old) in &parent.data.maps {
        if !id.starts_with("Mn") || matches!(id.as_str(), CEDAR | HALL | mothlight_lodge::LOFT) {
            continue;
        }
        let new = pack
            .data
            .maps
            .get(id)
            .context("missing map after painting")?;
        let source = &old.attributes.tileset_name;
        let sheet = &new.attributes.tileset_name;
        let (donor, addresses) = sheets
            .entry(sheet)
            .or_insert_with(|| (source, BTreeMap::new()));
        ensure!(source == *donor, "inconsistent source for {sheet}");
        // A newly opened path must resolve as ground in 3D, even if it
        // occupied a solid stand of trees in the parent.
        for (&from, &to) in trails.blocks(old).iter().zip(&new.blocks) {
            if from == to && source == sheet {
                continue;
            }
            if let Some(previous) = addresses.insert(to, from) {
                ensure!(previous == from, "ambiguous shape for {sheet} block {to}");
            }
        }
    }
    for (name, bindings) in sheets {
        let path = format!("data/tilesets/{name}_repaint.json");
        ensure!(
            pack.runtime_files
                .insert(path, serde_json::to_vec(&bindings)?)
                .is_none(),
            "duplicate geometry binding for {name}"
        );
    }
    Ok(())
}

fn verify_scenery(
    parent: &CompiledGamePack,
    updated: &CompiledGamePack,
    trails: &Trails,
) -> Result<()> {
    ensure!(
        parent.audio_manifest == updated.audio_manifest,
        "lodge changed audio"
    );
    ensure!(
        parent.data.maps.len() == updated.data.maps.len(),
        "map count changed"
    );
    for (name, before) in &parent.data.maps {
        let after = updated.data.maps.get(name).context("missing revised map")?;
        if !name.starts_with("Mn") {
            ensure!(before == after, "changed non-Minnesota map {name}");
            continue;
        }
        let mut expected = before.clone();
        if name != CEDAR {
            ensure!(
                before.blocks != after.blocks
                    || before.attributes.tileset_name != after.attributes.tileset_name,
                "no scenery installed in {name}"
            );
            expected.blocks.clone_from(&after.blocks);
            expected
                .attributes
                .tileset_name
                .clone_from(&after.attributes.tileset_name);
        }
        ensure!(
            after == &expected,
            "scenery changed events or geography in {name}"
        );
        northstar_cave_overhaul::validate_native_art(updated, after)?;
        expected.blocks.copy_from_slice(trails.blocks(before));
        expected
            .attributes
            .tileset_name
            .clone_from(&before.attributes.tileset_name);
        for y in 0..before.attributes.height * 2 {
            for x in 0..before.attributes.width * 2 {
                let old = authored_town_geometry::kind(parent, &expected, [x, y])?;
                let new = authored_town_geometry::kind(updated, after, [x, y])?;
                let valid = if name == HALL && y == 24 && (2..=5).contains(&x) {
                    old == "WALL" && new == "FLOOR"
                } else {
                    old == new
                };
                ensure!(
                    valid,
                    "unexpected collision at {name} ({x},{y}): {old} -> {new}"
                );
            }
        }
    }
    // Both formerly isolated chair corners and the two shelf interactions
    // must be reachable from the front door with every guest in place.
    let hall = &updated.data.maps[HALL];
    let occupied = hall.objects.iter().map(|o| [o.x, o.y]).collect();
    let paths = authored_route_surface::walking_map_distances(updated, hall, [13, 28], &occupied)?;
    for point in [[2, 23], [3, 23], [2, 24], [3, 24], [4, 24], [5, 24]] {
        ensure!(
            paths.contains_key(&point),
            "blocked cookbook aisle at {point:?}"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use anyhow::{Context, Result};

    use super::{CEDAR, HALL, Trails, mothlight_lodge, verify_scenery};

    #[test]
    #[ignore = "requires CRYSTAL_MOTHLIGHT_PARENT and CRYSTAL_MOTHLIGHT_PACK external archives"]
    fn mothlight_preserves_regional_maps_and_retained_shore_art() -> Result<()> {
        let load = |key| {
            let path = std::env::var_os(key).context("external Mothlight archive")?;
            crate::read_verified_compiled_game_pack(PathBuf::from(path))
        };
        let parent = load("CRYSTAL_MOTHLIGHT_PARENT")?;
        let target = load("CRYSTAL_MOTHLIGHT_PACK")?;
        let trails = Trails::compile(&parent)?;
        verify_scenery(&parent, &target, &trails)?;
        let riverfront = target.data.maps["MnWinonaFieldStation"].blocks[15] == 0x59;
        for (name, map) in &parent.data.maps {
            if name.starts_with("Mn")
                && !matches!(name.as_str(), CEDAR | HALL | mothlight_lodge::LOFT)
            {
                let after = &target.data.maps[name];
                let sheet = &after.attributes.tileset_name;
                let path = format!("data/tilesets/{sheet}_repaint.json");
                let (source, shapes): (String, BTreeMap<u16, u16>) =
                    serde_json::from_slice(&target.runtime_files[&path])?;
                assert_eq!(source, map.attributes.tileset_name);
                for (i, (&old, &new)) in trails.blocks(map).iter().zip(&after.blocks).enumerate() {
                    let shape = shapes
                        .get(&new)
                        .copied()
                        .or_else(|| (sheet == &source).then_some(new));
                    let expected = if riverfront {
                        crate::northstar_echoes_art::winona_riverfront::expected_shape(
                            after, i, old,
                        )?
                    } else {
                        old
                    };
                    assert_eq!(shape, Some(expected), "wrong geometry in {name} block {i}");
                }
            }
            if name.starts_with("Mn") && map.attributes.tileset_name.ends_with("_thaw") {
                let width = usize::from(map.attributes.width);
                let after = &target.data.maps[name];
                for (i, block) in map.blocks.iter().enumerate() {
                    if i < width
                        || i + width >= map.blocks.len()
                        || i.is_multiple_of(width)
                        || i % width == width - 1
                    {
                        assert_eq!(*block, after.blocks[i], "changed forest edge in {name}");
                    }
                }
            }
        }
        for name in ["mn_mothlight", "mn_mothlight_loft", "mn_mothlight_exterior"] {
            let path = format!("gfx/tilesets/{name}.2bpp");
            let graphics = &target.runtime_files[&path];
            assert_eq!(graphics.len(), 256 * 16);
            assert_ne!(graphics, &parent.runtime_files[&path], "stale {name} art");
            let png = format!("gfx/tilesets/{name}.png");
            assert_eq!(
                target.runtime_files[&png],
                crate::native_tile_png::from_2bpp(graphics)?
            );
        }
        // The original shore extends up to block 0x88. Roads, trees, the
        // existing sign and the cliff must retain both glyphs and pigments.
        let sheet = "mn_mothlight_exterior";
        let path = format!("data/tilesets/{sheet}_metatiles.bin");
        let terrain = &parent.runtime_files[&path][..0x88 * 16];
        assert_eq!(&target.runtime_files[&path][..terrain.len()], terrain);
        let path = format!("gfx/tilesets/{sheet}.2bpp");
        for &glyph in terrain {
            let id = usize::from(glyph);
            assert_eq!(
                target.data.tilesets[sheet].palette_map[id],
                parent.data.tilesets[sheet].palette_map[id]
            );
            let range = id * 16..(id + 1) * 16;
            assert_eq!(
                &target.runtime_files[&path][range.clone()],
                &parent.runtime_files[&path][range]
            );
        }
        Ok(())
    }
}
