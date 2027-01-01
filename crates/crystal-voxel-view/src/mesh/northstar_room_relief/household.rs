//! The household textile lies flat on the room mesh. Never reserve a floor
//! square, change actor height or add an occluder for a runner.
use crystal_render_api::{VisualWorldFrame, household};

use super::{GridGeometry, TerrainMeshData, marked_decks};

pub(in super::super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
) {
    let Some(size) = frame.source_map_size_core_tiles else {
        return;
    };
    let Some(room) = household::find(&frame.map_id, [size.x as usize, size.y as usize]) else {
        return;
    };
    let [left, top, w, h] = room.area;
    let colors = room.palette();
    let dyes = room.linear_palette();
    let point = |x: usize, z: usize| {
        let col = usize::try_from(x as i32 - frame.grid_origin.x).ok()?;
        let row = usize::try_from(z as i32 - frame.grid_origin.y).ok()?;
        (col < grid.width && row < grid.height).then_some((col, row))
    };
    // Retain raised platforms, landings and steps on alternative editions.
    for z in top * 2..(top + h) * 2 {
        for x in left * 2..(left + w) * 2 {
            if let Some((col, row)) = point(x, z)
                && mesh
                    .footing_heights
                    .get(row * grid.width + col)
                    .is_some_and(|v| v.abs() > 0.09 * grid.tile_height)
            {
                return;
            }
        }
    }
    let height = 0.52 * grid.tile_height / 8.;
    room.weave(|x, y, len, rgb| {
        let Some(index) = colors.iter().position(|&c| c == rgb) else {
            return;
        };
        let paint = dyes[index].map(|v| if y % 2 == 0 { v * 0.95 } else { v });
        let z = y / 8;
        for u in x / 8..=(x + len - 1) / 8 {
            let Some((col, row)) = point(u, z) else {
                continue;
            };
            let bounds = [x as f32, (x + len) as f32, y as f32, (y + 1) as f32];
            marked_decks::rect(mesh, grid, col, row, u, z, bounds, height, paint);
        }
    });
}
