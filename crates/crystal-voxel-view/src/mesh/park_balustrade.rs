//! The rail facing each reflecting pool sits on its blocked edging.
//! Keep the outer landings clear of both the railing and the end piers.

use super::{GridGeometry, PARK, TerrainMeshData, VisualTile, VisualWorldFrame};
use super::{blocked_coping, cherry_rail, local, owner, snow};
use crate::mesh::modeled_exteriors::bridge_craft_block;
use bevy::prelude::{IVec2, Vec3};

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    level: f32,
) {
    if mesh.authored_cells.len() != cells.len() {
        return;
    }
    let start = IVec2::new(52, 36);
    let Some(first) = cells.iter().enumerate().find_map(|(i, t)| {
        (mesh.authored_cells[i] == Some("northstar/park-boardwalk") && local(frame, t) == start)
            .then_some(i)
    }) else {
        return;
    };
    let (x, z) = (first % grid.width, first / grid.width);
    if x + 12 > grid.width || z < 2 || z + 6 > grid.height {
        return;
    }
    let u = grid.tile_width.min(grid.tile_height);
    let (w, _, n, _) = grid.bounds(x, z);
    let winter = snow(frame, PARK, start);
    for (row, block, offset) in [(z - 2, 0x46, -0.33), (z + 4, 0x47, 4.33)] {
        // The north pool has stone paving, the south pool a grass berm.
        // Both use a complete two-row course of the same ornamental posts.
        if !(0..12).all(|dx| {
            let col = x + dx;
            let deck = (z..z + 4).all(|r| {
                let idx = r * grid.width + col;
                mesh.authored_cells[idx] == Some("northstar/park-boardwalk")
                    && owner(frame, cells[idx]) == PARK
            });
            deck && [row, row + 1].into_iter().all(|r| {
                let tile = cells[r * grid.width + col];
                tile.source.metatile_id == block && blocked_coping(frame, tile)
            })
        }) {
            continue;
        }
        let center = n + offset * grid.tile_height;
        let a = Vec3::new(w + 0.29 * u, level, center);
        let b = Vec3::new(w + grid.tile_width * 12. - 0.29 * u, level, center);
        cherry_rail(&mut mesh.solid, a, b, u, winter, true);
        for end in [a, b] {
            let mut pier = |r: f32, lo: f32, hi: f32, color| {
                let d = u * r;
                bridge_craft_block(
                    &mut mesh.solid,
                    [end.x - d, end.x + d, level + lo * u, level + hi * u, center - d, center + d],
                    0.034 * u,
                    color,
                    0.,
                    u,
                );
            };
            let cap = if winter { [0.80, 0.88, 0.94] } else { [0.66, 0.46, 0.21] };
            pier(0.26, -0.32, 0.21, [0.32, 0.289, 0.24]);
            pier(0.20, 0.19, 0.86, [0.61, 0.54, 0.42]);
            pier(0.24, 0.82, 0.92, [0.12, 0.24, 0.21]);
            pier(0.17, 0.92, 1.02, cap);
        }
    }
}
