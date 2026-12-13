//! Mothlight appends new paint to an existing sheet. Only the shape is
//! inherited. All textures still come from the live street or forest mural.

use std::collections::BTreeMap;

use crystal_runtime::CrystalRuntime;

use super::Drawing;

/// Newer sheets carry a checked address for each painted block. Earlier
/// Mothlight editions still use the two original drawing lists below.
pub(super) fn bindings(
    runtime: &CrystalRuntime,
    name: &str,
) -> Option<(String, BTreeMap<u16, u16>)> {
    // Four Calls can be installed directly on the gyms release. Its forest,
    // water and hearth paintings share this one sheet's native collisions.
    let boundary = name == "mn_boundary_safari"
        && runtime
            .pack_identity()
            .runtime_modpack_id
            .split('+')
            .any(|id| id == crystal_assets::boundary_calls::MANIFEST);
    if !boundary && !active(runtime) {
        return None;
    }
    let path = format!("data/tilesets/{name}_repaint.json");
    serde_json::from_slice(runtime.runtime_file(&path)?).ok()
}

pub(super) fn project<'a>(
    runtime: &CrystalRuntime,
    name: &'a str,
    layout: &[[u8; 16]],
    result: &mut [Option<Drawing<'a>>],
    source: &str,
    blocks: BTreeMap<u16, u16>,
) {
    let sheets = &runtime.data().tilesets;
    let (Some(current), Some(original)) = (sheets.get(name), sheets.get(source)) else {
        return;
    };
    let clinic = source == "pokecenter" && name.starts_with("mn_clinic_");
    let room = (source == "mart" && name.starts_with("mn_shop_"))
        || (matches!(
            source,
            "house" | "players_house" | "game_corner" | "traditional_house"
        ) && name.starts_with(&format!("mn_home_{source}_")));
    if name != source && !room && !clinic {
        return;
    }
    let Some(native) = runtime.runtime_file(&format!("data/tilesets/{source}_metatiles.bin"))
    else {
        return;
    };
    for (index, base) in blocks {
        let Some(collision) = current.collision.get(&format!("{index:02x}")) else {
            continue;
        };
        if original.collision.get(&format!("{base:02x}")) != Some(collision) {
            continue;
        }
        let i = usize::from(index);
        if name == source {
            if let Ok(id) = u8::try_from(base) {
                restore(runtime, name, layout, result, i, &[id]);
            }
            continue;
        }
        // The clinic animation addresses its original machine parts. Private
        // houses and shops instead wrap their live illustration on each part.
        let (family, glyphs) = if clinic {
            (
                "pokecenter",
                native.as_chunks::<16>().0.get(usize::from(base)),
            )
        } else {
            (name, layout.get(i))
        };
        if let (Some(&glyphs), Some(slot)) = (glyphs, result.get_mut(i)) {
            *slot = Some(Drawing {
                tileset: family,
                block: base,
                glyphs,
            });
        }
    }
}

fn active(runtime: &CrystalRuntime) -> bool {
    runtime
        .pack_identity()
        .runtime_modpack_id
        .split('+')
        .any(|id| id == "northstar-mothlight-v1")
}

/// The local clinics keep the full layout and repaint the glyphs in place.
/// Require a matching collision table and bank length before using the
/// original shapes, including the machine aligned to the nurse's station.
pub(super) fn clinic(
    runtime: &CrystalRuntime,
    name: &str,
) -> Option<Vec<Option<Drawing<'static>>>> {
    if !name.starts_with("mn_clinic_") || !active(runtime) {
        return None;
    }
    let sheets = &runtime.data().tilesets;
    let bank = runtime.runtime_file("data/tilesets/pokecenter_metatiles.bin")?;
    if sheets.get(name)?.collision != sheets.get("pokecenter")?.collision
        || runtime
            .runtime_file(&format!("data/tilesets/{name}_metatiles.bin"))?
            .len()
            != bank.len()
    {
        return None;
    }
    Some(
        bank.as_chunks::<16>()
            .0
            .iter()
            .enumerate()
            .map(|(i, &glyphs)| {
                Some(Drawing {
                    tileset: "pokecenter",
                    block: i as u16,
                    glyphs,
                })
            })
            .collect(),
    )
}

pub(super) fn parents(runtime: &CrystalRuntime, name: &str) -> Option<(usize, &'static [u8])> {
    if !active(runtime) {
        return None;
    }
    // The second landscape version adds water panels to the Boundary
    // Waters sheet and reorders three forest sequences. Both versions
    // share the same revision marker and the same streets.
    let expanded = runtime
        .data()
        .tilesets
        .get("mn_boundary_safari")
        .is_some_and(|sheet| sheet.collision.contains_key("95"));
    // First appended metatile and the original shape of each panel, in
    // streets-v01 order followed by scenery-v01. No glyphs or art here.
    Some(match name {
        "johto" => (
            0xd6,
            &[
                0x18, 0x1f, 0x19, 0x18, 0x1c, 0x1d, 0x1e, 0x1a, 0x1b, 0x18, 0x1a, 0x17, 5, 5, 5, 5,
                5,
            ],
        ),
        "johto_glacier_rail" => (
            0x97,
            &[0x18, 0x19, 0x90, 0x1a, 0x1b, 0x96, 0x18, 0x1a, 0x17],
        ),
        "johto_modern" => (
            0x88,
            &[
                0x18, 0x19, 0x1a, 0x1b, 0x18, 0x1a, 0x33, 0x18, 0x19, 0x18, 0x16, 0x1e, 0x1a, 0x1b,
                0x18, 0x16, 0x1a, 0x33, 0x1f, 0x1c, 0x1d, 5, 5, 5, 5,
            ],
        ),
        "kanto_glacier_rail" => (
            0x8c,
            &[
                2, 0x3a, 0x37, 0x3a, 0x7c, 2, 0x3a, 0x3a, 0x7c, 2, 0x0e, 0x20, 0x21, 0x12, 0x7c,
                0x3a, 2, 0x7c, 0x73, 2, 0x20, 0x3a, 0x7c, 0x7c, 0x72, 0x7c, 0x7c, 2, 0x3a, 2,
            ],
        ),
        "mn_boundary_safari" if expanded => (0x8c, &[0x2e, 5, 5, 0x35, 5, 0x35, 5, 5, 5, 5]),
        "mn_boundary_safari" => (0x8c, &[0x2e, 5, 5, 5]),
        "mn_detroit_lakes_glacier_rail" => (
            0x93,
            &[
                0x16, 0x18, 0x19, 0x1a, 0x1b, 0x18, 0x1a, 0x17, 0x18, 0x19, 0x16, 0x1e, 0x2e,
            ],
        ),
        "mn_duluth_expanded" => (
            0xa2,
            &[
                0x18, 0x19, 0x1f, 0x1a, 0x11, 0x10, 0x24, 0x14, 0x10, 0x10, 0x24, 0x11, 0x1a, 0x24,
                0x85, 0x87, 0x1f, 0x18, 0x1a, 0x1c, 0x1d, 0x1e, 0x1a, 0x1b, 0x18, 0x87, 0x1a, 0x33,
                0x87, 0x24, 0x14, 0x14,
            ],
        ),
        "mn_ely_snow" => (
            0x85,
            &[0x53, 0x3a, 0x20, 0x21, 0x7c, 0x72, 0x20, 0x7c, 0x73],
        ),
        "mn_echo_kitchen" => (
            0x4e,
            &[
                0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d,
            ],
        ),
        "mn_echo_loft" => (0x49, &[0x42, 0x44, 0x45, 0x46, 0x47, 0x48]),
        // Brainerd also uses the repainted forest along its gym boundary.
        "mn_gym_6" => (0x36, &[0, 0, 0, 0x20]),
        "mn_headwaters" => (
            0xa0,
            &[0x45, 0x45, 0x2e, 0x2e, 0x45, 0x45, 5, 5, 5, 5, 5, 5],
        ),
        "mn_headwaters_thaw" => (0xba, &[0x8a, 0x8a, 0x8a, 5, 5, 5, 5, 0x8a]),
        "mn_international_falls" => (0x82, &[0x18, 0x19, 0x1a, 0x1b, 0x18, 0x1a, 0x33]),
        "mn_iron_descent_thaw" => (0xee, &[0x8a, 0x8a, 0x8a, 0x8a, 5, 5, 5, 5]),
        "mn_itasca_thaw" if expanded => (0xd8, &[5, 0x8a, 0x8a, 5, 5, 5, 0x8a, 0x8a]),
        "mn_itasca_thaw" => (0xd8, &[5, 0x8a, 0x8a, 5, 0x8a]),
        "mn_marais_shore" => (
            0x8e,
            &[
                0x1c, 0x77, 0x18, 0x19, 0x18, 0x1a, 0x1b, 0x1a, 0x17, 0x18, 0x28, 0x16, 0x1e, 0x1a,
            ],
        ),
        "mn_minneapolis_city" => (
            0xba,
            &[
                0x18, 0x9f, 0x19, 0x87, 0x8a, 0x10, 0xa4, 0x11, 0xa4, 0x8a, 0x83, 0x9e, 0x10, 0xa4,
                0x11, 0xab, 0xab, 0x9e, 0x9e, 0x8a, 0x18, 0x18, 0x1a, 0x1b, 0x1a, 0x33, 0xa4, 0xab,
                0xa1, 0x1d, 0xb1, 0xa4, 0xb9, 0xa4, 0xa3,
            ],
        ),
        "mn_north_shore" => (
            0x94,
            &[
                5, 5, 0x35, 0x35, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5,
            ],
        ),
        "mn_outdoor_headwaters_stairs" => (0xc4, &[5; 6]),
        "mn_outdoor_johto_stairs" => (
            0x95,
            &[
                0x18, 0x19, 0x16, 0x1e, 0x18, 0x18, 0x1a, 0x1b, 0x1a, 0x17, 0x14, 0x1f, 0x1c, 0x1d,
                5, 5, 5,
            ],
        ),
        "mn_outdoor_modern_stairs_glacier_rail" => (
            0x8c,
            &[
                0x18, 0x19, 0x18, 0x1a, 0x1b, 0x1a, 0x33, 0x18, 0x1f, 0x1c, 0x1d, 0x1e,
            ],
        ),
        "mn_outdoor_winter_stairs" => (0x8f, &[0x8b; 5]),
        "mn_prairie_headwaters" => (0xd5, &[5; 6]),
        "mn_prairie_kanto" => (0x85, &[0xf; 8]),
        "mn_r18_shore" => (0xb3, &[5; 6]),
        "mn_river_park" => (0x48, &[0; 11]),
        "mn_shiner_narrows" => (0xbb, &[0xf; 15]),
        "mn_state_fair_native" => (
            0x8e,
            &[
                0x18, 0x1f, 0x1f, 0x16, 0x8b, 0x8b, 0x18, 0x1f, 0x1f, 0x28, 0x16, 0x8b, 0x8b,
            ],
        ),
        "mn_tamarack_thaw" if expanded => (0xd8, &[5, 5, 0x8a, 5, 0x8a, 5, 0x8a]),
        "mn_tamarack_thaw" => (0xd8, &[0x8a, 0x8a, 5, 5, 5, 5, 0x8a, 0x8a]),
        "mn_winter_bemidji" => (
            0x8b,
            &[
                0x18, 0x1f, 0x19, 0x18, 0x1c, 0x1d, 0x1e, 0x1a, 0x1b, 0x1a, 0x11, 0x1a, 0x18, 0x1a,
                0x33, 0x82,
            ],
        ),
        "mn_winter_bemidji_northwoods" => (0x84, &[5; 6]),
        "mn_winter_border_pines" => (0x4c, &[0x3f, 0x3f, 0x3f, 0x3f, 0x3f, 0x3f, 0x3f, 5, 5, 5]),
        "mn_winter_border_pines_south" => (0x3c, &[5; 5]),
        "mn_winter_grand_rapids" => (0x83, &[0x18, 0x19, 0x1a, 0x1b, 0x1a, 0x18, 0x1a, 0x33]),
        "mn_winter_gunflint" => (0x5a, &[0x49; 7]),
        "mn_winter_headwaters" => (0x86, &[5; 4]),
        "mn_winter_headwaters_stairs" => (0x8e, &[5; 5]),
        "mn_winter_iron_range" => (0x91, &[5; 6]),
        "mn_winter_itasca_trail" => (0x8c, &[5; 6]),
        "mn_winter_north_shore" => (0x8f, &[0x8b, 0x8b, 5, 5, 0x8b, 0x8b, 0x8b]),
        "mn_winter_outdoor" => (0x49, &[0x3f; 5]),
        "mn_winter_tamarack" => (0x90, &[5; 4]),
        _ => return None,
    })
}

pub(super) fn restore<'a>(
    runtime: &CrystalRuntime,
    name: &'a str,
    layout: &[[u8; 16]],
    result: &mut [Option<Drawing<'a>>],
    first: usize,
    parents: &[u8],
) {
    let Some(sheet) = runtime.data().tilesets.get(name) else {
        return;
    };
    for (i, &base) in parents.iter().enumerate() {
        let index = first + i;
        let Some(&glyphs) = layout.get(usize::from(base)) else {
            continue;
        };
        let Some(collision) = sheet.collision.get(&format!("{index:02x}")) else {
            continue;
        };
        if index >= result.len() || sheet.collision.get(&format!("{base:02x}")) != Some(collision) {
            continue;
        }
        let block = u16::from(base);
        // The base winter canopy is normally recognized in Projection::source
        // before the regional donor lookup. Restore that same shape for its
        // appended paintings even when all of the snow pixels changed.
        if name == "mn_winter_outdoor"
            && base == 0x3f
            && let Some(donor) = runtime
                .runtime_file("data/tilesets/forest_metatiles.bin")
                .and_then(|bytes| bytes.as_chunks::<16>().0.get(5))
        {
            result[index] = Some(Drawing {
                tileset: "forest",
                block: 5,
                glyphs: *donor,
            });
            continue;
        }
        let fallback = Drawing {
            tileset: super::super::tileset_for_block(name, block),
            block,
            glyphs,
        };
        result[index] = Some(result[usize::from(base)].unwrap_or(fallback));
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_runtime::CrystalRuntime;

    #[test]
    #[ignore = "requires CRYSTAL_INTERIOR_PACK containing the Four Calls landscape"]
    fn boundary_repaints_retain_their_native_tree_water_and_floor_geometry() {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("Boundary pack"));
        let root = AssetRoot::new(path.parent().expect("pack directory"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(&path).expect("verified pack"),
        )
        .expect("Boundary runtime");
        let name = "mn_boundary_safari";
        let (donor, bindings) = super::bindings(&runtime, name).expect("repaint bindings");
        assert_eq!(donor, name);
        let shapes = super::super::resolve(&runtime, name, false).expect("Boundary drawing table");
        for base in [2, 5, 0x35] {
            let original = shapes[usize::from(base)].expect("native shape");
            assert_eq!((original.tileset, original.block), ("johto", base));
            assert!(
                bindings.values().any(|&parent| parent == base),
                "missing {base:x} repaint"
            );
            for (&id, _) in bindings.iter().filter(|&(_, &parent)| parent == base) {
                let restored = shapes[usize::from(id)].expect("restored drawing");
                assert_eq!((restored.tileset, restored.block), ("johto", base));
                assert_eq!(restored.glyphs, original.glyphs, "{id:x}");
            }
        }
    }
}
