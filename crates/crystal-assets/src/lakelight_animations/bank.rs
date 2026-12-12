//! Pack the new tiles beside the earlier Minnesota art. The native HORN
//! frameset uses two rows of three tiles, centered on each script anchor.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{art, choreography};
use crate::{GameDataSet, minnesota_signature_animations, starter_signature_animations};

/// Add poses and bind each attack to its already allocated move slot.
/// Returns an error on missing ingredients or a duplicate program or graphic.
pub(crate) fn install(
    data: &mut GameDataSet,
    runtime_files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let mut bundle: Value = serde_json::from_str(&data.battle_anim_bundle)
        .context("decode the Lakelight parent animation bank")?;
    ensure!(
        bundle["framesets"]
            .get("BATTLE_ANIM_FRAMESET_HORN")
            .is_some(),
        "Lakelight attacks require the six-tile HORN frameset"
    );
    for section in ["objects", "gfx_table", "gfx_sources"] {
        ensure!(
            bundle[section].is_object(),
            "missing animation bank {section}"
        );
    }
    for &(name, mask, palette) in art::POSES {
        minnesota_signature_animations::install_pose(
            &mut bundle,
            runtime_files,
            name,
            palette,
            &pixels(name, mask),
        )?;
    }
    let scripts = choreography::programs();
    for (id, commands) in &scripts {
        let label = minnesota_signature_animations::animation_label(id);
        ensure!(
            !data.battle_animations.contains_key(&label),
            "duplicate animation {label}"
        );
        for command in commands {
            if let Some(spawn) = command.strip_prefix("anim_obj ") {
                let (object, _) = spawn.split_once(',').context("missing pose coordinates")?;
                ensure!(
                    bundle["objects"].get(object).is_some(),
                    "missing {object} for {id}"
                );
            }
        }
    }
    data.battle_anim_bundle = serde_json::to_string(&bundle)?;
    minnesota_signature_animations::install_programs(data, scripts)
}

fn pixels(name: &str, mask: &[&str]) -> [u8; 384] {
    let mut image = starter_signature_animations::pixels(mask);
    match name {
        "MOSAIC_R" => {
            for row in image.as_chunks_mut::<24>().0 {
                row.reverse();
            }
        }
        // Turn the lower jaw so the long teeth pass beside one another.
        "FANG_LOWER" => image.reverse(),
        _ => {}
    }
    image
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{art, choreography, pixels};

    #[test]
    fn each_pose_is_a_distinct_six_tile_drawing_used_in_battle() {
        let scripts = choreography::programs();
        let mut images = BTreeSet::new();
        for &(name, mask, _) in art::POSES {
            assert_eq!(mask.len(), 16, "{name}");
            for row in mask {
                assert_eq!(row.len(), 24, "{name} {row}");
                assert!(
                    row.bytes().all(|ink| matches!(ink, b'.' | b'1'..=b'3')),
                    "{name}"
                );
            }
            let image = pixels(name, mask);
            for ink in 0..=3 {
                assert!(image.contains(&ink), "{name} lacks ink {ink}");
            }
            assert!(images.insert(image), "{name} duplicates an earlier pose");
            let object = format!("anim_obj BATTLE_ANIM_OBJ_MN_{name},");
            assert!(
                scripts
                    .iter()
                    .flat_map(|(_, s)| s)
                    .any(|line| line.starts_with(&object)),
                "unused pose {name}"
            );
        }
    }
}
