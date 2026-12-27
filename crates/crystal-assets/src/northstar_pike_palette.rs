//! Project the selected, previously authored pike family RGB555 colors onto
//! the older authenticated 2603 portrait banks. Both native renderers use
//! this mount; PNG and normal.gbcpal must agree before applying newer ink art.
//! This does not retint other species, shiny palettes or field sprite banks.
use anyhow::{Result, ensure};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

struct PikePalette {
    token: &'static str,
    old: [u16; 4],
    approved: [u16; 4],
    front: [&'static str; 2],
    back: [&'static str; 2],
}
const PIKE: [PikePalette; 3] = [
    PikePalette {
        token: "pikeling",
        old: [32767, 16180, 9607, 0],
        approved: [32767, 8112, 9634, 0],
        front: [
            "e784753a94eab26e5f917ade9647dcc2dd25e137cf9faf826781f217f84cc48f",
            "0ae0d87577eca2db75d4b5b611e942b109a80e4f1e01db7d415eeb391847f600",
        ],
        back: [
            "e811a23b8d810fced207d69d06fb2373a17bcddf5c2ef8ae46b8c2659924a21b",
            "fc7b9e1e98b11505f97486bd3f040ee95addbe532162c0ff565b20ae4c1b3b25",
        ],
    },
    PikePalette {
        token: "pikeman",
        old: [32767, 12983, 12645, 0],
        approved: [32767, 3839, 15713, 0],
        front: [
            "9877caea41d02d3dfd97307e362fb5340d622fc8b0fb458099c493722f59b444",
            "85e5e31d320d6a03fd3eb4c32a68807fc19ec49f26aae7f0cf8774416f60aee1",
        ],
        back: [
            "105af372462e59ea562f6b7c8adb0140459ff83d643105b3e56485dd30ae6117",
            "406fe91c7b852604e9d75d2fe95d7fd8fe4cc36f98bbaa2ece556a51371d7f20",
        ],
    },
    PikePalette {
        token: "musketunge",
        old: [32767, 26356, 8521, 0],
        approved: [32767, 32457, 20713, 0],
        front: [
            "8a9de5f7aea5077726c84790ac9affb00e211f4640f06632c369ec092d9496a9",
            "53734837f0c58f448a9d7607dc0d12057392cd0a85d8b94aa0cc5150ccf46638",
        ],
        back: [
            "72e936232f608e4c2402d1c4215b2efcf6f86b191443946d3b13a36537627987",
            "75df5a746c27ae07ae7418ef8e8d9d08a76233d6ad86c0b693f9eb1f8827071b",
        ],
    },
];
fn palette_bytes(words: [u16; 4]) -> Vec<u8> {
    words.into_iter().flat_map(u16::to_le_bytes).collect()
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn pixels(tiles: &[u8], size: usize, back: bool) -> Result<Vec<u8>> {
    ensure!(tiles.len() == size * size / 4, "pike native dimensions");
    Ok((0..size * size)
        .map(|i| {
            let (x, y) = (i % size, i / size);
            let tile = if back {
                x / 8 * (size / 8) + y / 8
            } else {
                y / 8 * (size / 8) + x / 8
            };
            let row = tile * 16 + y % 8 * 2;
            let bit = 7 - x % 8;
            ((tiles[row] >> bit) & 1) | (((tiles[row + 1] >> bit) & 1) << 1)
        })
        .collect())
}

/// Correct only the exact muted installed native source. A complete already-
/// approved bank is a no-op. Custom palettes, replacement drawings, side-
/// specific palettes and missing art are never overwritten. Both source PNGs
/// and the common normal palette update atomically, preserving original indices.
pub fn apply(files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    for spec in &PIKE {
        let root = format!("gfx/pokemon/{}", spec.token);
        let pal = format!("{root}/normal.gbcpal");
        if files.get(&pal) != Some(&palette_bytes(spec.old))
            || ["front", "back"]
                .iter()
                .any(|side| files.contains_key(&format!("{root}/{side}.gbcpal")))
        {
            continue;
        }
        let mut replacement = Vec::with_capacity(2);
        for (side, size, guard) in [("front", 56, spec.front), ("back", 48, spec.back)] {
            let key = format!("{root}/{side}");
            let tile_key = format!("{key}.2bpp");
            let png_key = format!("{key}.png");
            let (Some(tiles), Some(png)) = (files.get(&tile_key), files.get(&png_key)) else {
                break;
            };
            if hash(tiles) != guard[0] || hash(png) != guard[1] {
                break;
            }
            let indices = pixels(tiles, size, side == "back")?;
            let rgba = crate::minnesota_pokemon_pixel_art::colored(&indices, spec.approved);
            replacement.push((
                png_key,
                crate::minnesota_pokemon_pixel_art::png_rgb(size, size, &rgba)?,
            ));
        }
        if replacement.len() != 2 {
            continue;
        }
        files.insert(pal, palette_bytes(spec.approved));
        files.extend(replacement);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const SOURCE: &str = include_str!(
        "../../../planning/minnesota/pokemon/sprites/mn-f123/vibrant-20261104-v2/manifest.json"
    );
    const PALETTES: &str = include_str!("../../../planning/minnesota/pokemon/palettes.json");
    const REGISTRY: &str =
        include_str!("../../../planning/minnesota/pokemon/sprite-generation.json");

    #[test]
    fn canonical_pike_projection_matches_selected_registry_and_preserves_native_ink() -> Result<()>
    {
        let selected: serde_json::Value = serde_json::from_str(REGISTRY)?;
        assert!(
            selected["families"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["id"] == "MN_F123"
                    && f["manifest"] == "sprites/mn-f123/vibrant-20261104-v2/manifest.json")
        );
        let art: serde_json::Value = serde_json::from_str(SOURCE)?;
        let palettes: serde_json::Value = serde_json::from_str(PALETTES)?;
        let fixtures: [(&[u8], &[u8], &[u8], &[u8]); 3] = [
            (
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/pikeling-front.2bpp"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/pikeling-back.2bpp"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/pikeling-front.png"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/pikeling-back.png"
                ),
            ),
            (
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/pikeman-front.2bpp"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/pikeman-back.2bpp"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/pikeman-front.png"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/pikeman-back.png"
                ),
            ),
            (
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/musketunge-front.2bpp"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/musketunge-back.2bpp"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/musketunge-front.png"
                ),
                include_bytes!(
                    "../../../planning/minnesota/pokemon/native-craft-20261227/preimages/musketunge-back.png"
                ),
            ),
        ];
        let mut files = BTreeMap::new();
        for ((spec, (front, back, front_png, back_png)), id) in PIKE
            .iter()
            .zip(fixtures)
            .zip(["MN_263", "MN_264", "MN_265"])
        {
            assert_eq!(
                serde_json::from_value::<[u16; 4]>(
                    art["pokemon_palettes"][id]["gbc_rgb555_words"].clone()
                )?,
                spec.approved
            );
            assert_eq!(
                serde_json::from_value::<[u16; 4]>(
                    palettes["pokemon"][id]["gbc_rgb555_words"].clone()
                )?,
                spec.approved
            );
            let root = format!("gfx/pokemon/{}", spec.token);
            let _ = files.insert(format!("{root}/normal.gbcpal"), palette_bytes(spec.old));
            for (key, bytes) in [
                ("front.2bpp", front),
                ("back.2bpp", back),
                ("front.png", front_png),
                ("back.png", back_png),
                ("shiny.pal", b"unchanged shiny palette"),
                ("overworld.gbcpal", b"dedicated field ink"),
            ] {
                files.insert(format!("{root}/{key}"), bytes.to_vec());
            }
        }
        files.insert(
            "gfx/pokemon/another/normal.gbcpal".to_owned(),
            b"custom".to_vec(),
        );
        let before = files.clone();
        apply(&mut files)?;
        assert_eq!(files.len(), before.len());
        assert_eq!(
            files
                .iter()
                .filter(|(key, bytes)| before.get(*key) != Some(*bytes))
                .count(),
            9
        );
        for spec in &PIKE {
            let root = format!("gfx/pokemon/{}", spec.token);
            assert_eq!(
                files[&format!("{root}/normal.gbcpal")],
                palette_bytes(spec.approved)
            );
            for (side, size) in [("front", 56), ("back", 48)] {
                let tile = format!("{root}/{side}.2bpp");
                let png = format!("{root}/{side}.png");
                assert_eq!(files[&tile], before[&tile]);
                let expected = crate::minnesota_pokemon_pixel_art::colored(
                    &pixels(&before[&tile], size, side == "back")?,
                    spec.approved,
                );
                assert_eq!(
                    files[&png],
                    crate::minnesota_pokemon_pixel_art::png_rgb(size, size, &expected)?
                );
            }
            for key in ["shiny.pal", "overworld.gbcpal"] {
                assert_eq!(
                    files[&format!("{root}/{key}")],
                    before[&format!("{root}/{key}")]
                );
            }
        }
        let after = files.clone();
        apply(&mut files)?;
        assert_eq!(files, after);
        let mut changed = before.clone();
        changed.get_mut("gfx/pokemon/pikeling/front.2bpp").unwrap()[10] ^= 1;
        changed.get_mut("gfx/pokemon/pikeman/back.png").unwrap()[20] ^= 1;
        changed.insert("gfx/pokemon/musketunge/front.gbcpal".to_owned(), vec![0; 8]);
        let retained = changed.clone();
        apply(&mut changed)?;
        assert_eq!(changed, retained);
        Ok(())
    }
}
