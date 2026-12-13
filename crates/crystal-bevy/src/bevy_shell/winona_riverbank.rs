//! Fit the classic Winona river to its open northern channel and stone banks.
//! All replacement drawings come from the current time of day's own sheet.

use bevy::asset::Handle;
use bevy::image::Image;
use crystal_runtime::RuntimeTilesetCatalogSnapshot;

use super::{ResolvedRenderSource, TilesetArt};

const WEST_BANK: u16 = 0x58;
const EAST_BANK: u16 = 0x59;

// Older sheets can reuse a drawing address for a different kind of terrain.
fn compatible(tileset: &RuntimeTilesetCatalogSnapshot, original: u16, donor: u16) -> bool {
    let role = match donor {
        WEST_BANK | EAST_BANK => "WATER",
        _ => "WALL",
    };
    [original, donor].into_iter().all(|id| {
        super::tileset_collision_tokens(tileset, id)
            .is_some_and(|row| row.len() == 4 && row.iter().all(|token| token == role))
    })
}

// Coordinates are map-local 8px tiles. The same north cap at the foot of
// the wooded spit is still a real shoreline. Only open the one directly
// below the two river blocks connecting Winona to the Mississippi.
fn donor(blocks: &[u16], x: usize, y: usize) -> Option<u16> {
    if blocks.len() != 16 * 14 || !(52..=60).contains(&x) || y >= 52 {
        return None;
    }
    let index = y / 4 * 16 + x / 4;
    match (x, y, blocks[index]) {
        (52..=59, 4, 0x54 | 0x55)
            if blocks[13..15] == [WEST_BANK, EAST_BANK] && blocks[29..31] == [0x54, 0x55] =>
        {
            Some(blocks[index - 16])
        }
        // The inlet drawings step a full tile onto the dry limestone.
        // Keep the stones on the river side and restore the missing first
        // column from the matching intact brow, bedding and talus.
        (59, 8..=27 | 32..=51, 0xa6 | 0xb7 | 0xc1 | 0xce) => Some(EAST_BANK),
        (59, 12..=23 | 36..=47, 0x35) if matches!(blocks[index + 1], 0xa9 | 0xae | 0xb4) => {
            Some(EAST_BANK)
        }
        (60, 12..=23 | 36..=47, 0xa9) => Some(0xa4),
        (60, 12..=23 | 36..=47, 0xae) => Some(0xb5),
        (60, 12..=23 | 36..=47, 0xb4) => Some(0xcc),
        (52, 40..=51, 0xc7 | 0xca | 0xcd) => Some(WEST_BANK),
        _ => None,
    }
}

/// Resolve both the LCD texture and its battle-transition glyph. Leave
/// the shared map, collision and 3D source addresses untouched.
pub(super) fn tile(
    source: &ResolvedRenderSource<'_>,
    art: &TilesetArt,
    x: i32,
    y: i32,
    frame: u64,
) -> Option<(u8, Handle<Image>)> {
    if source.map.map_name != "MnWinona"
        || source.tileset.tileset_id != "johto_glacier_rail"
        || source.map.attributes.width != 16
    {
        return None;
    }
    let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
    let block = donor(&source.map.blocks, x, y)?;
    if !compatible(source.tileset, source.map.blocks[y / 4 * 16 + x / 4], block) {
        return None;
    }
    let glyph = *art
        .metatile_layout
        .get(usize::from(block) * 16 + y % 4 * 4 + x % 4)?;
    let texture = art.tile_handle_at_frame(block, x % 4, y % 4, frame, false)?;
    Some((glyph, texture))
}

#[cfg(test)]
mod tests {
    use super::{EAST_BANK, RuntimeTilesetCatalogSnapshot, WEST_BANK, compatible, donor};

    #[test]
    fn different_or_missing_terrain_keeps_its_original_drawing() {
        let mut tileset = RuntimeTilesetCatalogSnapshot {
            tileset_id: "johto_glacier_rail".into(),
            palette_map: vec![],
            collision: ["59", "a6"]
                .map(|key| (key.into(), vec!["WATER".into(); 4]))
                .into(),
        };
        assert!(compatible(&tileset, 0xa6, EAST_BANK));
        assert!(!compatible(&tileset, 0xa6, WEST_BANK));
        tileset.collision.get_mut("a6").expect("inlet")[2] = "WALL".into();
        assert!(!compatible(&tileset, 0xa6, EAST_BANK));
    }

    #[test]
    fn open_only_the_cap_below_the_connected_river() {
        let mut blocks = [0; 16 * 14];
        blocks[13..15].copy_from_slice(&[WEST_BANK, EAST_BANK]);
        blocks[29..31].copy_from_slice(&[0x54, 0x55]);
        blocks[9 * 16 + 13] = 0x54;
        for x in 52..60 {
            assert_eq!(donor(&blocks, x, 4), Some(blocks[x / 4]));
            assert_eq!(donor(&blocks, x, 36), None, "wooded spit");
            assert_eq!(donor(&blocks, x, 5), None);
        }
        blocks[13] = 5;
        assert_eq!(donor(&blocks, 54, 4), None, "closed bank");
    }

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK with Winona riverfront art"]
    fn winona_inlets_follow_the_river_and_restore_the_complete_bluffs() -> anyhow::Result<()> {
        let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("Winona pack");
        let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
        let blocks = &pack.data().maps["MnWinona"].blocks;
        let sheet = "johto_glacier_rail";
        let tileset = RuntimeTilesetCatalogSnapshot {
            tileset_id: sheet.into(),
            collision: pack.data().tilesets[sheet].collision.clone(),
            palette_map: vec![],
        };
        let layout = &pack.runtime_files()["data/tilesets/johto_glacier_rail_metatiles.bin"];
        let glyph = |x: usize, y: usize| {
            let original = blocks[y / 4 * 16 + x / 4];
            let block = donor(blocks, x, y)
                .filter(|&block| compatible(&tileset, original, block))
                .unwrap_or(original);
            layout[usize::from(block) * 16 + y % 4 * 4 + x % 4]
        };
        for x in 53..59 {
            assert_eq!(glyph(x, 4), 0x14, "flowing water at {x}");
        }
        for y in 0..52 {
            assert_eq!(glyph(59, y), 0x3b, "east stones at row {y}");
        }
        for y in 40..52 {
            assert_eq!(glyph(52, y), 0x3d, "west stones at row {y}");
        }
        for top in [12, 36] {
            for y in top..top + 12 {
                let block = donor(blocks, 60, y).expect("complete cliff course");
                let row = usize::from(block) * 16 + y % 4 * 4;
                for dx in 0..4 {
                    assert_eq!(glyph(60 + dx, y), layout[row + dx], "cliff at {dx},{y}");
                }
            }
        }
        Ok(())
    }
}
