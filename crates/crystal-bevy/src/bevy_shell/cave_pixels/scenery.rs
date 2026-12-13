//! Resolve cave scenery once per room. For example, a gravel drawing in
//! Rock Cut uses the same block number as a wall in Driftless Hollow.
use crystal_runtime::CrystalRuntime;

use super::Style;
use crate::bevy_shell::scenery_bindings;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::bevy_shell) enum Surface {
    #[default]
    Native,
    Floor,
    Bedrock,
    Inlay,
}

impl Surface {
    pub(super) fn solid(self, style: Style, block: u16) -> bool {
        match self {
            Self::Native => style.rock(block),
            Self::Floor => false,
            Self::Bedrock | Self::Inlay => true,
        }
    }
}

pub(super) fn surfaces(runtime: &CrystalRuntime, style: Style, sheet: &str) -> Vec<Surface> {
    let Some((source, bindings)) = scenery_bindings::bindings(runtime, sheet) else {
        return Vec::new();
    };
    let Some(bank) = runtime.data().tilesets.get(sheet) else {
        return Vec::new();
    };
    let Some(bytes) = runtime.runtime_file(&format!("data/tilesets/{sheet}_metatiles.bin")) else {
        return Vec::new();
    };
    let (layout, tail) = bytes.as_chunks::<16>();
    if source != sheet || !tail.is_empty() {
        return Vec::new();
    }
    let mut result = vec![Surface::Native; layout.len()];
    let mut strata = None;
    for (block, base) in bindings {
        let index = usize::from(block);
        let (Some(art), Some(original), Some(collision)) = (
            layout.get(index),
            layout.get(usize::from(base)),
            bank.collision.get(&format!("{block:02x}")),
        ) else {
            continue;
        };
        if bank.collision.get(&format!("{base:02x}")) != Some(collision) {
            continue;
        }
        // The gravel recipe scatters chips among glyphs of plain dust.
        // Whole murals, mine equipment and sliding ice keep their own ink.
        if *original == [1; 16] && art.contains(&1) && collision.iter().all(|c| c == "FLOOR") {
            result[index] = Surface::Floor;
        } else if style.rock(base) && collision.iter().all(|c| c == "WALL") {
            // The sheet opens with the plain rock drawing. The scenery
            // builder rotates or repeats its rows, except at mineral seams
            // and fossils, where the drawing includes separate glyphs.
            let field = strata.get_or_insert(art.as_chunks::<4>().0);
            result[index] = if art.as_chunks::<4>().0.iter().all(|row| field.contains(row)) {
                Surface::Bedrock
            } else {
                Surface::Inlay
            };
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_runtime::CrystalRuntime;

    use super::{Style, Surface, surfaces};

    #[test]
    #[ignore = "requires the Minnesota scenery pack in CRYSTAL_INTERIOR_PACK"]
    fn cave_finishes_cover_the_installed_strata_and_gravel_only() {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("pack path"));
        let root = AssetRoot::new(path.parent().expect("pack directory"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(&path).expect("verified pack"),
        )
        .expect("Minnesota runtime");
        let mut rooms = 0;
        for room in runtime.data().maps.values() {
            let sheet = &room.attributes.tileset_name;
            let Some(style) = Style::room(&room.id, sheet) else {
                continue;
            };
            rooms += 1;
            let bank = surfaces(&runtime, style, sheet);
            assert_eq!(
                bank.iter().filter(|&&s| s == Surface::Bedrock).count(),
                5,
                "{}",
                room.id
            );
            let gravel = if sheet == "ice_path" { 0 } else { 3 };
            assert_eq!(
                bank.iter().filter(|&&s| s == Surface::Floor).count(),
                gravel,
                "{}",
                room.id
            );
            for warp in &room.events.warps {
                let index = usize::from(warp.y / 2) * usize::from(room.attributes.width)
                    + usize::from(warp.x / 2);
                let block = room.blocks[index];
                // R09 also has a passive arrival on ordinary gravel.
                let permission = &runtime.data().tilesets[sheet].collision[&format!("{block:02x}")]
                    [usize::from((warp.y % 2) * 2 + warp.x % 2)];
                if permission != "FLOOR" {
                    assert_eq!(
                        bank[usize::from(block)],
                        Surface::Native,
                        "{} warp",
                        room.id
                    );
                }
            }
            if room.id == "MnR01Cave1F" {
                let count = |surface| {
                    room.blocks
                        .iter()
                        .filter(|&&id| bank[usize::from(id)] == surface)
                        .count()
                };
                assert_eq!(count(Surface::Bedrock), 165);
                assert_eq!(count(Surface::Floor), 57);
                assert_eq!(bank[0x68], Surface::Inlay, "shell");
                assert_eq!(bank[0x5f], Surface::Inlay, "ribs");
            }
        }
        assert_eq!(rooms, 19);
    }
}
