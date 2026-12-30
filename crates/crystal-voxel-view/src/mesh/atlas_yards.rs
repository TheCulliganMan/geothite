//! Lawn below the fitted wall ring of a street house.
//!
//! The drawing owns this patch even while the building fades. Sample the
//! same ground as the street at its exterior vertices and fade the light
//! toward the sill. Nothing here reads from the camera or a screen grid.

use super::{GridGeometry, TerrainMeshData, modeled_interiors};
use crate::mesh::{append_quad_colors, new_bark};

pub(super) fn lawn(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    [left, top, width, depth]: [usize; 4],
    (town, address, entrance): (&str, [i32; 2], usize),
    snow: bool,
) {
    let (west, _, north, _) = grid.bounds(left, top);
    let (_, east, _, south) = grid.bounds(left + width - 1, top + depth - 1);
    let base = if snow { [0.74, 0.82, 0.885] } else { [0.18, 0.244, 0.094] };
    let height = 0.062 * grid.tile_height;
    modeled_interiors::architecture_box(
        &mut mesh.solid, [west, east, 0., height * 0.90, north, south], base,
    );

    // The entrance is the second visual cell of the native doorway.
    let origin_x = address[0] * 2 + 1 - entrance as i32;
    let origin_z = address[1] * 2 + 2 - depth as i32;
    for row in 0..depth {
        for col in 0..width {
            let (w, e, n, s) = grid.bounds(left + col, top + row);
            let points = [[col, row], [col, row + 1], [col + 1, row + 1], [col + 1, row]];
            let local = points.map(|[x, z]| {
                [(origin_x + x as i32) as f32, (origin_z + z as i32) as f32]
            });
            let colors = std::array::from_fn(|i| {
                let [x, z] = points[i];
                let inset = x.min(width - x).min(z).min(depth - z) as f32;
                let [u, v] = local[i];
                if snow {
                    let light = 0.04 * new_bark::meadow_noise(u, v) - 0.043 * inset.min(1.);
                    return [0.776 + light, 0.86 + light, 0.921 + light, 1.];
                }
                let [r, g, b, _] = new_bark::regional_lawn_vertex(town, Some(false), [u, v]);
                let light = 1. - 0.15 * inset.min(2.);
                [r * light, g * light, b * light, 1.]
            });
            append_quad_colors(
                &mut mesh.solid,
                [[w, height, n], [w, height, s], [e, height, s], [e, height, n]],
                [0., 1., 0.],
                local.map(|[u, v]| [66_000. + u, -90_000. + v]),
                colors,
            );
        }
    }
    if let Some(building) = mesh.rigid_buildings.last_mut() {
        building.vertices.end = mesh.solid.positions.len();
    }
}
