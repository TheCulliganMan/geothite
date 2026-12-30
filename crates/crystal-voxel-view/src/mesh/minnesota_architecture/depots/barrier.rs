//! The blocked timber and steel barrier between the Staples flowerbeds.
//! Keep the trees on the back and east of the same source block.
use bevy::math::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{IRON, OXIDE, SLATE, Structure, TIMBER};
use crate::mesh::{GridGeometry, TerrainMeshData};

const MAP: &str = "MnStaplesRailJunction";
const RAIL: [u16; 6] = [0xc1, 0xc0, 0xbf, 0xbe, 0xbd, 0xbc];

pub(in crate::mesh::minnesota_architecture) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    if frame.map_id.as_ref() != MAP
        && !frame.source_regions.iter().any(|region| region.map_id.as_ref() == MAP)
    {
        return;
    }
    let local = |t: &VisualTile| {
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
    };
    let Some(i) = cells.iter().position(|t| {
        t.source.metatile_id == 0xa0 && t.source.tile_index == RAIL[0]
            && frame.scenery_map_at(t.column, t.row) == MAP && local(t) == IVec2::new(16, 14)
    }) else {
        return;
    };
    let (left, top) = (i % grid.width, i / grid.width);
    if left + 3 > grid.width || top + 2 > grid.height {
        return;
    }
    for (k, &glyph) in RAIL.iter().enumerate() {
        let (dx, dz) = (k % 3, k / 3);
        let t = cells[i + dz * grid.width + dx];
        let s = &t.source;
        if frame.scenery_map_at(t.column, t.row) != MAP
            || local(t) != IVec2::new(16 + dx as i32, 14 + dz as i32)
            || s.tileset_id.as_ref() != "johto_modern"
            || (s.metatile_id, s.tile_index) != (0xa0, glyph)
            || (s.subtile_column, s.subtile_row) != (dx as u8, 2 + dz as u8)
        {
            return;
        }
    }
    let (west, _, _, south) = grid.bounds(left, top + 1);
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [17.5, 15.0]) >= 0.5;
    let start = mesh.solid.positions.len();
    let mut fence = Structure { surface: &mut mesh.solid, grid, west, south };
    let topcoat = if snow { [0.78, 0.86, 0.9] } else { [0.64, 0.33, 0.146] };
    for x in [0.24, 1.5, 2.76] {
        fence.block([x - 0.17, x + 0.17], [0., 0.28], [0.29, 0.84], IRON);
        fence.block([x - 0.12, x + 0.12], [0.25, 1.22], [0.42, 0.68], TIMBER);
        fence.block([x - 0.14, x + 0.14], [1.17, 1.29], [0.4, 0.7], topcoat);
        fence.block([x - 0.055, x + 0.055], [0.87, 0.98], [0.254, 0.34], IRON);
    }
    fence.block([0.03, 2.97], [0.19, 0.46], [0.25, 0.45], SLATE);
    fence.block([0.03, 2.97], [0.43, 0.50], [0.21, 0.47], IRON);
    fence.block([0.05, 2.95], [0.79, 1.04], [0.30, 0.48], OXIDE);
    fence.block([0.04, 2.96], [1.04, 1.11], [0.27, 0.51], topcoat);
    let height = mesh.footing_heights[i + grid.width + 1];
    for p in &mut mesh.solid.positions[start..] {
        p[1] += height;
    }
}
