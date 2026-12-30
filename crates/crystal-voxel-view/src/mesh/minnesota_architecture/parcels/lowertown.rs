//! St. Paul's landing is directly below a six-course block. Its repeated
//! upper windows cannot be used to infer the roof or the street entrance.

use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{Front, GridGeometry, GroundMaterial, Lot};
use crate::model_storage::include_model;

static EXCHANGE: Front = Front::new(
    include_model!("models/northstar_furnishings/lowertown.glb"),
    [160., 192.],
)
.heated(&[[31.73, 136.254, 122.2]]);

const TOWN: &str = "MnStPaul";
// materialize_st_paul_streets restores a lane behind the upper floors.
// Match the remaining 2-block tower and leave the three FLOOR blocks free.
const WINDOWS: &[u16] = &[0x93, 0x94, 0x94, 0x94, 0x95];
const BLOCKS: [&[u16]; 6] = [
    &[0x8c, 0x8d],
    WINDOWS,
    WINDOWS,
    WINDOWS,
    WINDOWS,
    &[0xcc, 0xcd, 0xce, 0xce, 0xcf],
];

fn glyph(block: u16, slot: usize) -> Option<u16> {
    let drawing = match block {
        0x8c => [99, 100, 113, 113, 100, 101, 114, 114, 102, 102, 115, 116, 98, 98, 117, 118],
        0x8d => [113, 113, 113, 113, 113, 113, 113, 113, 115, 116, 98, 98, 117, 118, 98, 98],
        0x93 => [103, 103, 115, 116, 104, 104, 117, 118, 103, 103, 115, 116, 104, 104, 117, 118],
        0x94 => [123, 124, 115, 116, 125, 126, 117, 118, 115, 116, 142, 142, 117, 118, 142, 142],
        0x95 => [115, 116, 103, 103, 117, 118, 104, 104, 115, 116, 103, 103, 117, 118, 104, 104],
        0xcc => [103, 103, 163, 163, 104, 104, 164, 164, 103, 103, 121, 121, 104, 104, 122, 122],
        0xcd => [143, 144, 163, 163, 145, 146, 164, 164, 109, 110, 121, 121, 111, 112, 122, 122],
        0xce => [163, 163, 163, 163, 164, 164, 164, 164, 115, 116, 98, 98, 117, 118, 98, 98],
        0xcf => [163, 163, 103, 103, 164, 164, 104, 104, 121, 121, 103, 103, 122, 122, 104, 104],
        _ => return None,
    };
    drawing.get(slot).copied()
}

impl Lot {
    pub(super) fn exchange(
        frame: &VisualWorldFrame,
        cells: &[&VisualTile],
        grid: &GridGeometry,
        tile: &VisualTile,
    ) -> Option<Self> {
        let p = frame.scenery_grid_origin_at(tile.column, tile.row);
        let (left, top) = (tile.column as usize, tile.row as usize);
        if [p.x + left as i32, p.y + top as i32] != [60, 56]
            || left + 20 > grid.width || top + 24 > grid.height
        {
            return None;
        }
        for y in 0..24 {
            for x in 0..4 * BLOCKS[y / 4].len() {
                let cell = cells[(top + y) * grid.width + left + x];
                let source = &cell.source;
                let block = BLOCKS[y / 4][x / 4];
                if frame.scenery_map_at(cell.column, cell.row) != TOWN
                    || source.tileset_id.as_ref() != "kanto_glacier_rail"
                    || source.metatile_id != block
                    || source.subtile_column as usize != x % 4
                    || source.subtile_row as usize != y % 4
                    || source.tile_index != glyph(block, (y % 4) * 4 + x % 4)?
                {
                    return None;
                }
            }
        }
        let parts = EXCHANGE.parts()?;
        (parts.contains_key("Street") && parts.contains_key("StreetSnow")).then_some(Self {
            town: TOWN,
            door: [32, 39],
            front: &EXCHANGE,
            ground: GroundMaterial::Pavers,
            rect: [left, top + 4, 20, 20],
            annex: Some([left, top, 8, 4]),
            door_column: left + 5,
        })
    }
}
