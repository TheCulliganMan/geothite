//! The rail posts at the 0th, 5th, 10th and 15th boards are a useful
//! landmark on Prairie Farm Road. Both faces have three double-braced bays.

use bevy::math::Vec3;
use crystal_core::northstar::trestles;
use crystal_render_api::VisualTileSource;

use super::{SurfaceMeshData, boxy, curved_tube, flat, tint};

pub(in crate::mesh) fn crossing_source(x: i32, y: i32, s: &VisualTileSource) -> bool {
    matches!(s.tileset_id.as_ref(), "mn_prairie_kanto" | "kanto")
        && s.subtile_column == x.rem_euclid(4) as u8
        && s.subtile_row == y.rem_euclid(4) as u8
        && trestles::farm_crossing(x, y, s.metatile_id, s.tile_index)
}

pub(in crate::mesh) fn timber_crossing(
    mesh: &mut SurfaceMeshData,
    west: f32,
    north: f32,
    base: f32,
    u: f32,
    snow: bool,
) {
    let beam = |mesh: &mut SurfaceMeshData, [l, r, lo, hi, a, b]: [f32; 6], color| {
        let bounds = [
            west + l * u, west + r * u, base + lo * u,
            base + hi * u, north + a * u, north + b * u,
        ];
        boxy(mesh, bounds, color);
    };
    let wood = [0.36, 0.14, 0.056, 1.];
    let dark = [0.148, 0.057, 0.032, 1.];
    let pin = [0.076, 0.067, 0.064, 1.];
    let honey = [0.74, 0.36, 0.112, 1.];
    let rim = if snow { [0.85, 0.911, 0.966, 1.] } else { honey };
    let oak = if snow { [0.56, 0.63, 0.68, 1.] } else { [0.61, 0.315, 0.129, 1.] };

    // The deck continues under the outer rails. Its seams expose a
    // recessed stringer even in a grazing view up the drainage channel.
    beam(mesh, [0., 16., -0.25, -0.044, 0., 12.], dark);
    for i in 0..16 {
        let x = i as f32;
        let shade = [0.98, 1.105, 0.881, 1.035][(i + i / 5) % 4];
        let board = tint(oak, shade);
        beam(mesh, [x + 0.014, x + 0.986, -0.11, 0., 0., 12.], board);
        for j in [0.21, 0.68] {
            let offset = (x * 0.37 + j).fract() * 4.6;
            let x0 = west + (x + j) * u;
            let z0 = north + (2.33 + offset) * u;
            let length = (1.6 + 0.69 * (x + j).sin()) * u;
            flat(mesh, [x0, x0 + 0.042 * u, z0, z0 + length], base + 0.004 * u,
                tint(board, if j < 0.5 { 1.19 } else { 0.78 }));
        }
        for z in [2.38, 9.62] {
            beam(mesh, [x + 0.435, x + 0.565, 0., 0.017, z - 0.065, z + 0.065], pin);
        }
    }
    for z in [1., 11.] {
        let point = |x: f32, y: f32| Vec3::new(west + x * u, base + y * u, north + z * u);
        let timber = |mesh: &mut SurfaceMeshData, x, end, low, high, r: f32, ink| {
            beam(mesh, [x, end, low, high, z - r, z + r], ink);
        };
        timber(mesh, 0., 16., -0.46, 0.12, 0.64, wood);
        timber(mesh, 0., 16., 0.12, 0.18, 0.61, rim);
        timber(mesh, 0.5, 15.5, 0.32, 0.47, 0.12, dark);
        timber(mesh, 0.5, 15.5, 1.18, 1.39, 0.14, wood);
        timber(mesh, 0.5, 15.5, 1.39, 1.455, 0.18, rim);
        for x in [0.5, 5.5, 10.5, 15.5] {
            timber(mesh, x - 0.21, x + 0.21, -0.97, 1.56, 0.23, wood);
            timber(mesh, x - 0.23, x + 0.23, 1.36, 1.44, 0.25, dark);
            timber(mesh, x - 0.28, x + 0.28, 1.56, 1.68, 0.28, rim);
            timber(mesh, x - 0.07, x + 0.07, 1., 1.14, 0.248, pin);
        }
        for bay in [0.5, 5.5, 10.5] {
            for j in 0..4 {
                let x = bay + j as f32 * 1.25;
                let (a, b) = if j % 2 == 0 { (1.22, 0.41) } else { (0.41, 1.22) };
                let brace = [point(x, a), point(x + 1.25, b)];
                curved_tube(mesh, &brace, 0.094 * u, 0.089 * u, tint(honey, 0.72));
            }
        }
    }
}
