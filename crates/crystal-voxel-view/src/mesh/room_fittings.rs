//! Raised tops in the Winona home. Preserve the footprint and native
//! support under the overhanging breakfast cloth and desk fittings.

use bevy::math::{Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::housewares::{self, Suite};
use crate::mesh::{GridGeometry, SurfaceMeshData};
use crate::profile::CellShape;

pub(super) fn append(
    out: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    authored_cells: &[Option<&'static str>],
    grid: &GridGeometry,
) {
    // Origins and sizes are in the source drawing's 8px cells. A room
    // outside this list never incurs a grid walk.
    let (sheet, x, y, width, depth, level) = match frame.map_id.as_ref() {
        "MnWinonaHome1F" => ("mn_echo_kitchen", 10, 6, 4, 4, 6.),
        "MnWinonaHome2F" => ("mn_echo_loft", 8, 8, 4, 2, 7.5),
        _ => return,
    };
    if grid.width * grid.height != cells.len() || cells.len() != shapes.len() || cells.len() != authored_cells.len() {
        return;
    }
    let place = |out: &mut SurfaceMeshData, x: i32, y: i32, w: usize, d: usize, h: f32| {
        let (Ok(c), Ok(r)) = (
            usize::try_from(x - frame.grid_origin.x),
            usize::try_from(y - frame.grid_origin.y),
        ) else {
            return;
        };
        if c + w > grid.width || r + d > grid.height {
            return;
        }
        for j in 0..d {
            for i in 0..w {
                let k = (r + j) * grid.width + c + i;
                let s = &cells[k].source;
                // A complete source-authenticated room relief owns its physical prop.
                // Do not double-stack the legacy generic fitting on top of it.
                if authored_cells[k] == Some("northstar/room-relief")
                    || s.tileset_id.as_ref() != sheet
                    || usize::from(s.subtile_column) != (x as usize + i) % 4
                    || usize::from(s.subtile_row) != (y as usize + j) % 4
                    || !matches!(shapes[k], CellShape::RaisedTop { height, .. } if height == h)
                {
                    return;
                }
            }
        }
        let (left, _, north, _) = grid.bounds(c, r);
        let (suite, node) = match (sheet, w) {
            ("mn_echo_loft", _) => (Suite::Loft, "DraftingDesk"),
            ("mn_echo_kitchen", 2) => (Suite::Kitchen, "ButcherBlock"),
            ("mn_echo_kitchen", _) => (Suite::Kitchen, "Pancakes"),
            _ => return,
        };
        let center = Vec3::new(
            left + w as f32 * 0.5 * grid.tile_width,
            0.,
            north + d as f32 * 0.5 * grid.tile_height,
        );
        let start = out.positions.len();
        if suite.attach(out, node, center, housewares::unit(grid), Quat::IDENTITY) {
            out.cutaway_ranges.push(start..out.positions.len());
        }
    };
    place(out, x, y, width, depth, level);
    if sheet == "mn_echo_kitchen" {
        place(out, 6, 4, 2, 4, 7.5);
    }
}
