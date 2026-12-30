//! Seven St. Cloud addresses installed by the neighborhood overlay. Its
//! single door block borrows surrounding solid trees or granite for the
//! rest of the house. No part of the pavement or river is in a lot.

use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, Lot};
use crate::mesh::minnesota_architecture::street_model::Front;
use crate::mesh::new_bark::GroundMaterial;
use crate::model_storage::include_model;

const TOWN: &str = "MnStCloud";
const PINE: u16 = 0x05;
const GRANITE: u16 = 0x0a;
const SILL: u16 = 0x1a;

struct Address {
    door: [i32; 2],
    // Two rows of native 32 pixel blocks, north to south.
    drawing: &'static [u16],
    front: Front,
}

const HOUSE: &[u16] = &[PINE, PINE, SILL, PINE];
static LOTS: [Address; 7] = [
    Address {
        door: [7, 3],
        drawing: &[PINE, PINE, PINE, PINE, SILL, PINE],
        front: Front::new(include_model!("models/northstar_furnishings/stacks.glb"), [96., 64.])
            .heated(&[[19.3, 34.44, 70.24]]),
    },
    Address {
        door: [13, 3],
        drawing: HOUSE,
        front: Front::new(include_model!("models/northstar_furnishings/studyloft.glb"), [64., 64.])
            .heated(&[[9.921, 41.91, 62.34]]),
    },
    Address {
        door: [19, 5],
        drawing: &[GRANITE, GRANITE, GRANITE, SILL, GRANITE, GRANITE],
        front: Front::new(include_model!("models/northstar_furnishings/splitstone.glb"), [96., 64.]),
    },
    Address {
        door: [29, 11],
        drawing: HOUSE,
        front: Front::new(include_model!("models/northstar_furnishings/cardamom.glb"), [64., 64.])
            .kitchen(&[[52.7, 44.8, 55.29]]),
    },
    Address {
        door: [45, 11],
        drawing: HOUSE,
        front: Front::new(include_model!("models/northstar_furnishings/porters.glb"), [64., 64.])
            .heated(&[[17., 49.273, 66.285]]),
    },
    Address {
        door: [3, 27],
        drawing: &[PINE, GRANITE, SILL, PINE],
        front: Front::new(include_model!("models/northstar_furnishings/letterstone.glb"), [64., 64.])
            .heated(&[[51., 36.391, 50.384]]),
    },
    Address {
        door: [17, 27],
        drawing: HOUSE,
        front: Front::new(include_model!("models/northstar_furnishings/bridgewatch.glb"), [64., 64.]),
    },
];

fn glyph(block: u16, index: usize) -> Option<u16> {
    let drawing = match block {
        PINE => [30, 31, 30, 31, 19, 21, 19, 21, 19, 21, 19, 21, 62, 63, 62, 63],
        GRANITE => [43, 44, 44, 45, 59, 60, 60, 61, 59, 60, 60, 61, 75, 76, 76, 77],
        SILL => [26, 7, 7, 7, 26, 7, 7, 7, 26, 7, 55, 56, 1, 2, 57, 58],
        _ => return None,
    };
    drawing.get(index).copied()
}

impl Lot {
    pub(super) fn st_cloud(
        frame: &VisualWorldFrame,
        cells: &[&VisualTile],
        grid: &GridGeometry,
        tile: &VisualTile,
    ) -> Option<Self> {
        let p = frame.scenery_grid_origin_at(tile.column, tile.row);
        let door = [(p.x + tile.column as i32) / 2 + 1, (p.y + tile.row as i32) / 2 + 1];
        let address = LOTS.iter().find(|lot| lot.door == door)?;
        let blocks = address.drawing.len() / 2;
        let offset = address.drawing[blocks..].iter().position(|&b| b == SILL)? * 4;
        let left = (tile.column as usize).checked_sub(offset)?;
        let top = (tile.row as usize).checked_sub(4)?;
        let width = blocks * 4;
        if left + width > grid.width || top + 8 > grid.height {
            return None;
        }
        for y in 0..8 {
            for x in 0..width {
                let cell = cells[(top + y) * grid.width + left + x];
                let source = &cell.source;
                let block = address.drawing[(y / 4) * blocks + x / 4];
                if frame.scenery_map_at(cell.column, cell.row) != TOWN
                    || !matches!(source.tileset_id.as_ref(), "johto_modern" | "mn_outdoor_modern_stairs_glacier_rail")
                    || source.metatile_id != block
                    || source.subtile_column as usize != x % 4
                    || source.subtile_row as usize != y % 4
                    || source.tile_index != glyph(block, (y % 4) * 4 + x % 4)?
                {
                    return None;
                }
            }
        }
        let parts = address.front.parts()?;
        (parts.contains_key("Street") && parts.contains_key("StreetSnow")).then_some(Self {
            town: TOWN,
            door: address.door,
            front: &address.front,
            ground: GroundMaterial::Path,
            rect: [left, top, width, 8],
            annex: None,
            door_column: tile.column as usize + 3,
        })
    }
}
