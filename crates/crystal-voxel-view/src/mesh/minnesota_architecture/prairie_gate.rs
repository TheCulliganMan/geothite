//! The north entrance of the Detroit Lakes passage, at the bottom of Route 19.
//! Both southbound carpet squares meet the glass doors of the staffed crossing.

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::dwellings;
use super::street_model::Front;
use crate::mesh::{GridGeometry, TerrainMeshData, housewares, mark_authored_rect};
use crate::model_storage::include_model;

const MAP: &str = "MnR19C00R01";
const CORNER: IVec2 = IVec2::new(48, 18);
const WIDTH: usize = 8;
const HEIGHT: usize = 6;
static FIELD_GATE: Front = Front::new(
    include_model!("models/northstar_furnishings/southbound.glb"),
    [64., 48.],
);

fn site(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) -> Option<[usize; 2]> {
    if frame.map_id.as_ref() != MAP
        && !frame.source_regions.iter().any(|r| r.map_id.as_ref() == MAP)
    {
        return None;
    }
    let position = |t: &VisualTile| {
        frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32)
    };
    let t = cells.iter().find(|t| {
        frame.scenery_map_at(t.column, t.row) == MAP && position(t) == CORNER
    })?;
    let (left, top) = (t.column as usize, t.row as usize);
    if left + WIDTH > grid.width || top + HEIGHT > grid.height {
        return None;
    }
    // One fence end beside each carpet. The remaining four courses are
    // solid wall, including the old north-facing roof over the passage.
    const GLYPHS: [[u16; WIDTH]; HEIGHT] = [
        [0x5a, 0x5a, 0x40, 0x40, 0x40, 0x40, 0x5a, 0x5a],
        [0x59, 0x59, 0x40, 0x40, 0x40, 0x40, 0x59, 0x59],
        [0x31, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0x34],
        [0x41, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x44],
        [0x41, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x44],
        [0x51, 0x52, 0x52, 0x52, 0x52, 0x52, 0x52, 0x54],
    ];
    for (y, row) in GLYPHS.iter().enumerate() {
        for (x, &glyph) in row.iter().enumerate() {
            let t = cells[(top + y) * grid.width + left + x];
            let s = &t.source;
            let block = if y < 2 { 0x0c } else { 0x08 } + (x / 4) as u16;
            if frame.scenery_map_at(t.column, t.row) != MAP
                || position(t) != CORNER + IVec2::new(x as i32, y as i32)
                || s.tileset_id.as_ref() != "johto"
                || s.metatile_id != block
                || s.tile_index != glyph
                || s.subtile_column != (x % 4) as u8
                || s.subtile_row != ((y + 2) % 4) as u8
            {
                return None;
            }
        }
    }
    Some([left, top])
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    reserved: &mut [bool],
) {
    let Some([left, top]) = site(frame, cells, grid) else { return };
    for y in top..top + HEIGHT {
        let first = y * grid.width + left;
        reserved[first..first + WIDTH].fill(true);
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    let Some([left, top]) = site(frame, cells, grid) else { return };
    for y in top..top + HEIGHT {
        let first = y * grid.width + left;
        if claimed[first..first + WIDTH].contains(&true)
            || mesh.authored_cells[first..first + WIDTH].iter().any(Option::is_some)
        {
            return;
        }
    }
    let (west, _, _, south) = grid.bounds(left, top + HEIGHT - 1);
    let base = mesh.footing_heights[top * grid.width + left + 2];
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [52., 21.]) >= 0.5;
    let anchor = Vec3::new(west, base, south);
    let unit = housewares::unit(grid);
    let Some(landing) = FIELD_GATE.parts().and_then(|parts| parts.get("Landing")) else {
        return;
    };
    let start = mesh.solid.positions.len();
    if !dwellings::install(&mut mesh.solid, &FIELD_GATE, anchor, unit, snow) {
        return;
    }
    mesh.solid.cutaway_ranges.push(start..mesh.solid.positions.len());
    // The canopy can hide the player. The paved landing and both trail
    // arrows must remain opaque as the upper storey fades.
    housewares::place(&mut mesh.solid, landing, anchor, unit, Quat::IDENTITY, false);
    mark_authored_rect(mesh, grid, [left, top, WIDTH, HEIGHT], "northstar/prairie-gate");
    for y in top..top + HEIGHT {
        let first = y * grid.width + left;
        claimed[first..first + WIDTH].fill(true);
    }
}
