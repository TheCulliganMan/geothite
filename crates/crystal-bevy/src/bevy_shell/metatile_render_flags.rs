//! Compile immutable collision strings once for the source tile compositor.
//!
//! Each cache belongs to one TilesetArt and its fixed metatile layout. Map
//! callbacks replace block IDs; they do not mutate the pack's collision rows.

use std::sync::OnceLock;

use anyhow::{Result, bail};
use crystal_runtime::RuntimeTilesetCatalogSnapshot;

const METATILE_GLYPHS: usize = 16;

// The eight upper rock-floor glyphs and eight cliff-face glyphs are shared
// across the standard regional banks, their stair variants, and the thaw /
// snow aliases. Match the installed art, not a single bank's block number:
// a derived bank can append an identical crown at a different native ID.
const ROCK_CROWN: [u8; METATILE_GLYPHS] = [
    0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c,
];
const ROCK_CORNER: [u8; METATILE_GLYPHS] = [
    0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x4c, 0x4c, 0x4c, 0x3c, 0x4c, 0x4c, 0x3b, 0x3c,
];

fn is_exposed_floor(tileset: &str, block: u16, art: &[u8]) -> bool {
    // Cliffs have no eaves extending over the floor to their north. This is
    // a presentation distinction only: keep the lower wall quadrants and
    // directional collision intact. Actual building eaves, counters and
    // fences that have the same collision pattern retain their foreground.
    (tileset.starts_with("mn_") && (art == ROCK_CROWN || art == ROCK_CORNER))
        || matches!(
            (tileset, block),
            ("mn_winter_border_pines", 0x33 | 0x4b)
                | ("mn_winter_gunflint", 0x33)
                | ("mn_iron_descent_thaw", 0xa0 | 0xc4)
                | ("mn_tamarack_thaw", 0xa8)
                | ("mn_winter_iron_range", 0x8e)
        )
        || super::inland_winter_render::is_cleared_cliff_floor(tileset, block)
        || (tileset.starts_with("mn_gym_") && tileset.ends_with("_spotlight"))
}

#[derive(Clone, Default)]
pub(super) struct MetatileRenderFlags {
    entries: OnceLock<Vec<Entry>>,
}

#[derive(Clone, Copy)]
enum Entry {
    Missing,
    InvalidLength,
    Present {
        quadrants: [bool; 4],
        foreground: bool,
    },
}

impl MetatileRenderFlags {
    pub(super) fn resolve(
        &self,
        tileset: &RuntimeTilesetCatalogSnapshot,
        metatile_layout: &[u8],
        block: u16,
        sub_x: usize,
        sub_y: usize,
    ) -> Result<(bool, bool)> {
        let entries = self.entries.get_or_init(|| {
            (0..metatile_layout.len().div_ceil(METATILE_GLYPHS))
                .map(|block| {
                    let Some(tokens) = u16::try_from(block)
                        .ok()
                        .and_then(|block| super::tileset_collision_tokens(tileset, block))
                    else {
                        return Entry::Missing;
                    };
                    if tokens.len() != 4 {
                        return Entry::InvalidLength;
                    }
                    Entry::Present {
                        quadrants: std::array::from_fn(|index| {
                            super::priority_collision_token(&tokens[index])
                        }),
                        foreground: tokens[0] == "FLOOR"
                            && tokens[1] == "FLOOR"
                            && !is_exposed_floor(
                                &tileset.tileset_id,
                                block as u16,
                                metatile_layout
                                    .get(block * METATILE_GLYPHS..(block + 1) * METATILE_GLYPHS)
                                    .unwrap_or_default(),
                            )
                            && tokens[2..4].iter().all(|token| {
                                token == "WALL" || super::priority_collision_token(token)
                            }),
                    }
                })
                .collect()
        });
        match entries
            .get(usize::from(block))
            .copied()
            .unwrap_or(Entry::Missing)
        {
            Entry::Missing => bail!("source collision row"),
            Entry::InvalidLength => bail!("source collision row must have four quadrants"),
            Entry::Present {
                quadrants,
                foreground,
            } => {
                let quadrant = usize::from(sub_y >= 2) * 2 + usize::from(sub_x >= 2);
                Ok((
                    quadrants[quadrant] || (foreground && sub_y >= 1),
                    foreground,
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_runtime::{CrystalRuntime, RuntimeTilesetCatalogSnapshot};

    use super::{METATILE_GLYPHS, MetatileRenderFlags, ROCK_CORNER, ROCK_CROWN, is_exposed_floor};

    #[test]
    fn cached_priority_matches_every_external_pack_collision_quadrant() {
        let root = AssetRoot::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                root.repository_root
                    .join("content-packs/text-tui.crystalpack")
            });
        let loaded = read_loaded_verified_compiled_game_pack(path).expect("load external pack");
        let pack = loaded.pack();
        let mut checked = 0;
        for (id, definition) in &pack.data().tilesets {
            let tileset = RuntimeTilesetCatalogSnapshot {
                tileset_id: id.clone(),
                collision: definition.collision.clone(),
                palette_map: definition.palette_map.clone(),
            };
            let rows = tileset
                .collision
                .iter()
                .map(|(key, tokens)| {
                    (
                        u16::from_str_radix(key, 16).expect("canonical block ID"),
                        tokens,
                    )
                })
                .collect::<Vec<_>>();
            let metatiles = &pack.runtime_files()[&format!("data/tilesets/{id}_metatiles.bin")];
            let flags = MetatileRenderFlags::default();
            for (block, tokens) in rows {
                // Some stock banks reserve collision codes beyond the end of
                // their artwork, for example the unused Forest 0x28..0x3f.
                // The source compositor never resolves these unpainted slots.
                let Some(art) = metatiles.get(
                    usize::from(block) * METATILE_GLYPHS
                        ..(usize::from(block) + 1) * METATILE_GLYPHS,
                ) else {
                    continue;
                };
                assert_eq!(tokens.len(), 4);
                let foreground = tokens[0] == "FLOOR"
                    && tokens[1] == "FLOOR"
                    && !is_exposed_floor(id, block, art)
                    && tokens[2..4].iter().all(|token| {
                        token == "WALL" || super::super::priority_collision_token(token)
                    });
                for sub_y in 0..4 {
                    for sub_x in 0..4 {
                        let quadrant = (if sub_y < 2 { 0 } else { 2 }) + usize::from(sub_x >= 2);
                        let expected = super::super::priority_collision_token(&tokens[quadrant])
                            || (foreground && sub_y >= 1);
                        assert_eq!(
                            flags
                                .resolve(&tileset, metatiles, block, sub_x, sub_y)
                                .expect("resolve source flags"),
                            (expected, foreground),
                            "tileset {id} block {block} subtile ({sub_x}, {sub_y})"
                        );
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 1_000, "exercise the production collision catalog");
    }

    #[test]
    fn cliff_crowns_and_gym_rails_do_not_turn_walkable_floor_into_a_building_eave() {
        let collision = ["FLOOR", "FLOOR", "WALL", "WALL"]
            .map(str::to_owned)
            .to_vec();
        // Use the actual glyph recipe, including a reused logical ID in
        // an authored bank, rather than hard-coding the ordinary crown ID.
        for (id, block) in [
            ("mn_outdoor_johto_stairs", 0x72),
            ("mn_outdoor_headwaters_stairs", 0x72),
            ("mn_duluth_expanded", 0x72),
            ("mn_winter_bemidji", 0x72),
            ("mn_headwaters_thaw", 0xae),
            ("mn_outdoor_headwaters_stairs", 0xc1),
            ("mn_winter_border_pines", 0x33),
            ("mn_winter_border_pines", 0x4b),
            ("mn_winter_gunflint", 0x33),
            ("mn_winter_iron_range", 0x8e),
            ("mn_iron_descent_thaw", 0xa0),
            ("mn_iron_descent_thaw", 0xc4),
            ("mn_tamarack_thaw", 0xa8),
            ("mn_winter_iron_descent", 0x88),
            ("mn_iron_descent_thaw", 0xd0),
            ("mn_iron_descent_thaw", 0xd3),
            ("mn_iron_descent_thaw", 0xd6),
            ("mn_gym_1_spotlight", 0x1b),
            ("mn_gym_1_spotlight", 0x1c),
            ("mn_gym_5_spotlight", 0x0b),
        ] {
            let tileset = RuntimeTilesetCatalogSnapshot {
                tileset_id: id.into(),
                collision: BTreeMap::from([(format!("{block:02x}"), collision.clone())]),
                palette_map: Vec::new(),
            };
            let mut metatiles = vec![0; (usize::from(block) + 1) * METATILE_GLYPHS];
            let tile = &mut metatiles[usize::from(block) * METATILE_GLYPHS..];
            if block == 0x72 || block == 0xae {
                tile.copy_from_slice(&ROCK_CROWN);
            } else if block == 0xc1 {
                tile.copy_from_slice(&ROCK_CORNER);
            }
            let flags = MetatileRenderFlags::default();
            for y in 0..2 {
                for x in 0..4 {
                    assert_eq!(
                        flags.resolve(&tileset, &metatiles, block, x, y).unwrap(),
                        (false, false),
                        "cleared playable upper floor {id}:{block:02x}"
                    );
                }
            }
            // A normal native facade keeps its existing foreground behavior.
            let ordinary = RuntimeTilesetCatalogSnapshot {
                tileset_id: "johto".into(),
                ..tileset
            };
            assert_eq!(
                MetatileRenderFlags::default()
                    .resolve(&ordinary, &metatiles, block, 0, 1)
                    .unwrap(),
                (true, true)
            );
        }
        let fence = RuntimeTilesetCatalogSnapshot {
            tileset_id: "mn_outdoor_johto_stairs".into(),
            collision: BTreeMap::from([("49".into(), collision)]),
            palette_map: Vec::new(),
        };
        assert_eq!(
            MetatileRenderFlags::default()
                .resolve(&fence, &[0; 0x4a * METATILE_GLYPHS], 0x49, 0, 1)
                .unwrap(),
            (true, true),
            "the neighboring fence retains its foreground"
        );
    }

    #[test]
    #[ignore = "requires a Northstar review pack"]
    fn route_one_and_five_cliff_priority_preserves_native_fence_and_facade_flags() {
        let path = PathBuf::from(
            std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("Northstar review pack path"),
        );
        let root = AssetRoot::new(path.parent().expect("pack parent"));
        let loaded = read_loaded_verified_compiled_game_pack(&path).expect("load review pack");
        let metatiles =
            loaded.pack().runtime_files()["data/tilesets/mn_outdoor_johto_stairs_metatiles.bin"]
                .clone();
        let headwaters = loaded.pack().runtime_files()
            ["data/tilesets/mn_outdoor_headwaters_stairs_metatiles.bin"].clone();
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).expect("runtime");
        let route = &runtime.data().maps["MnR01C00R00"];
        assert_eq!(route.attributes.tileset_name, "mn_outdoor_johto_stairs");
        assert!(
            route.blocks.contains(&0x72),
            "Route 1 must use the cliff crown"
        );
        let definition = &runtime.data().tilesets["mn_outdoor_johto_stairs"];
        let tileset = RuntimeTilesetCatalogSnapshot {
            tileset_id: "mn_outdoor_johto_stairs".into(),
            collision: definition.collision.clone(),
            palette_map: definition.palette_map.clone(),
        };
        let ordinary = RuntimeTilesetCatalogSnapshot {
            tileset_id: "johto".into(),
            ..tileset.clone()
        };
        let flags = MetatileRenderFlags::default();
        let ordinary_flags = MetatileRenderFlags::default();
        for x in 0..4 {
            assert_eq!(
                flags
                    .resolve(&tileset, &metatiles, 0x72, x, 1)
                    .expect("cliff"),
                (false, false)
            );
        }
        let r05 = &runtime.data().maps["MnR05C00R00"];
        let bank = &r05.attributes.tileset_name;
        assert_eq!(bank, "mn_outdoor_headwaters_stairs");
        let block = r05.blocks[20 * usize::from(r05.attributes.width) + 8];
        let definition = &runtime.data().tilesets[bank];
        assert_eq!(
            definition.collision[&format!("{block:02x}")],
            ["FLOOR", "FLOOR", "WALL", "WALL"],
            "the (16,40) shelf remains walkable while its face is solid"
        );
        let route5 = RuntimeTilesetCatalogSnapshot {
            tileset_id: bank.clone(),
            collision: definition.collision.clone(),
            palette_map: definition.palette_map.clone(),
        };
        let r05_flags = MetatileRenderFlags::default();
        for y in 0..2 {
            for x in 0..4 {
                assert_eq!(
                    r05_flags
                        .resolve(&route5, &headwaters, block, x, y)
                        .unwrap(),
                    (false, false),
                    "Route 5 crest stops occluding Iris's boots"
                );
            }
        }
        for block in [0x16, 0x1e, 0x49] {
            for y in 0..4 {
                for x in 0..4 {
                    assert_eq!(
                        flags
                            .resolve(&tileset, &metatiles, block, x, y)
                            .expect("regional block"),
                        ordinary_flags
                            .resolve(&ordinary, &metatiles, block, x, y)
                            .expect("ordinary block"),
                        "facade or fence block {block:02x} at ({x}, {y})"
                    );
                }
            }
        }
    }

    #[test]
    fn malformed_rows_keep_the_source_compositor_errors() {
        let tileset = RuntimeTilesetCatalogSnapshot {
            tileset_id: "test".to_string(),
            collision: BTreeMap::from([("01".to_string(), vec!["FLOOR".to_string()])]),
            palette_map: Vec::new(),
        };
        let flags = MetatileRenderFlags::default();
        assert_eq!(
            flags
                .resolve(&tileset, &[0; 2 * METATILE_GLYPHS], 0, 0, 0)
                .expect_err("missing row")
                .to_string(),
            "source collision row"
        );
        assert_eq!(
            flags
                .resolve(&tileset, &[0; 2 * METATILE_GLYPHS], 1, 0, 0)
                .expect_err("short row")
                .to_string(),
            "source collision row must have four quadrants"
        );
    }
}
