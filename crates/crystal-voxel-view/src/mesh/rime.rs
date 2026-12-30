//! Frozen shelves, stairs and freestanding pressure ridges.
use std::sync::OnceLock;

use crystal_render_api::VisualTile;
use crystal_render_api::minnesota_places::superior::{self, Ridge};

use crate::model_storage::{include_model, pieces};

pub(super) fn part(name: &str) -> Option<&'static pieces::Piece> {
    static PARTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    PARTS
        .get_or_init(|| pieces::read(include_model!("models/northstar_geology/rime.glb"), 40_000))
        .as_ref()?
        .get(name)
}

/// Called after the enclosure has authenticated a complete four-by-four
/// record. The same result reserves the floor and keeps wall ornaments
/// from floating above the shorter formation.
pub(super) fn ridge(
    map: &str,
    origin: [i32; 2],
    tile: &VisualTile,
) -> Option<&'static pieces::Piece> {
    let s = &tile.source;
    if s.tileset_id.as_ref() != "ice_path" || s.metatile_id != 0x48 {
        return None;
    }
    let x = origin[0] + tile.column as i32;
    let y = origin[1] + tile.row as i32;
    if x.rem_euclid(4) != i32::from(s.subtile_column)
        || y.rem_euclid(4) != i32::from(s.subtile_row)
    {
        return None;
    }
    part(match superior::ridge(map, [x, y], s.metatile_id, s.tile_index)? {
        Ridge::Rift => "Rift",
        Ridge::Crown => "Crown",
        Ridge::Moraine => "Moraine",
        Ridge::Splinter => "Splinter",
    })
}
