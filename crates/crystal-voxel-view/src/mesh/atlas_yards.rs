//! Lawn below the fitted wall ring of a street house.
//!
//! The drawing owns this patch even while the building fades. Sample the
//! same ground as the street at its exterior vertices and fade the light
//! toward the sill. Nothing here reads from the camera or a screen grid.

use super::{GridGeometry, TerrainMeshData};
use crate::mesh::{append_quad_colors, new_bark};

pub(super) fn river_bank(town: &str, address: [i32; 2]) -> bool {
    town == "MnR11C00R00" && address == [23, 21]
}

pub(super) fn lawn(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    [left, top, width, depth]: [usize; 4],
    (town, address, entrance): (&str, [i32; 2], usize),
    snow: bool,
) {
    // The wall ring sits just above the turf. Ease its bed down to the
    // surrounding lawn at the lot line, leaving only enough clearance for
    // the street foundation under the cutaway. A raised box here exposed a
    // hard brown edge all the way across the doorway.
    let upper_lawn = river_bank(town, address);
    let height = |x: usize, z: usize| {
        // The retaining courses replace the plinth at Baptism River.
        // Match the trail vertices exactly at the exposed front edge,
        // including between the chair, the doorstep and the woodpile.
        if upper_lawn && z == depth {
            return 0.;
        }
        let border = x == 0 || z == 0 || x == width || z == depth;
        grid.tile_height * if border { 0.004 } else { 0.062 }
    };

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
                [
                    [w, height(col, row), n],
                    [w, height(col, row + 1), s],
                    [e, height(col + 1, row + 1), s],
                    [e, height(col + 1, row), n],
                ],
                [0., 1., 0.],
                local.map(|[u, v]| [66_000. + u, -90_000. + v]),
                colors,
            );
            if upper_lawn && row + 1 == depth {
                // Tuck a short return of turf into the trail. At an
                // oblique angle a subpixel difference between the rigid
                // lot and the graded ground reveals the dark stone below.
                let tuck = grid.tile_height * 0.24;
                let edge = |i: usize, t: f32| {
                    let [u, v] = local[i];
                    [66_000. + u, -90_000. + v + t]
                };
                append_quad_colors(
                    &mut mesh.solid,
                    [
                        [w, 0., s],
                        [w, -tuck * 0.42, s + tuck],
                        [e, -tuck * 0.42, s + tuck],
                        [e, 0., s],
                    ],
                    [0., 1., 0.],
                    [edge(1, 0.), edge(1, 0.24), edge(2, 0.24), edge(2, 0.)],
                    [colors[1], colors[1], colors[2], colors[2]],
                );
            }
        }
    }
    if let Some(building) = mesh.rigid_buildings.last_mut() {
        building.vertices.end = mesh.solid.positions.len();
    }
}
