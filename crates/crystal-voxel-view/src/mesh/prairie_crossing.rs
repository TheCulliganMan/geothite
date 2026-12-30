//! The rail posts at the 0th, 5th, 10th and 15th boards are a useful
//! landmark on Prairie Farm Road. Both faces have three double-braced bays.

use bevy::math::Vec3;
use crystal_core::northstar::trestles;
use crystal_render_api::VisualTileSource;

use super::{SurfaceMeshData, boxy, curved_tube, paint, tint};
use crate::mesh::{GridGeometry, TerrainMeshData, append_quad_colors, outdoor_water};
use crate::profile::CellShape;

pub(in crate::mesh) fn crossing_source(x: i32, y: i32, s: &VisualTileSource) -> bool {
    matches!(s.tileset_id.as_ref(), "mn_prairie_kanto" | "kanto")
        && s.subtile_column == x.rem_euclid(4) as u8
        && s.subtile_row == y.rem_euclid(4) as u8
        && trestles::farm_crossing(x, y, s.metatile_id, s.tile_index)
}

/// Continue the live farm water beneath the planks after the two landings
/// and the water have settled. The beam ends sit on oak piles and the
/// two banks turn the corner into the space below the span.
pub(in crate::mesh) fn farm_channel(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    root: usize,
    donor: usize,
) {
    let (x, z) = (root % grid.width, root / grid.width);
    let (west, _, north, _) = grid.bounds(x, z);
    let (u, v) = (grid.tile_width, grid.tile_height);
    let base = |i: usize| {
        let h = mesh.footing_heights[i];
        if h <= 0. {
            outdoor_water::level(v)
        } else {
            h + CellShape::Water.surface_height(v)
        }
    };
    let a = base(root + 8 - 2 * grid.width);
    let b = base(root + 8 + 14 * grid.width);
    let cross = |offset: f32| north + offset * v;
    let along = |offset: f32| west + offset * u;
    let level = |t: f32| a + (b - a) * t;
    let (l, r, top, bottom) = grid.uv(donor % grid.width, donor / grid.width);
    let run = 12. * v;
    let normal = Vec3::new(0., run, a - b).normalize();
    // Use the neighboring animated sample for phase. The wave field and
    // the shade of the bridge are evaluated in world space.
    for k in 0..4 {
        let near = k as f32 / 4.;
        let far = near + 0.25;
        let bank = |t: f32| [along(4.), level(t), cross(t * 12.)];
        let opposite = |t: f32| [along(12.), level(t), cross(t * 12.)];
        let shade = |t: f32| {
            let light = 1. - 0.54 * (1. - (2. * t - 1.).abs());
            [light, light, light, 1.]
        };
        append_quad_colors(
            &mut mesh.textured,
            [bank(near), bank(far), opposite(far), opposite(near)],
            normal.to_array(),
            [[l, top], [l, bottom], [r, bottom], [r, top]],
            [shade(near), shade(far), shade(far), shade(near)],
        );
    }
    let deck = |column: usize| {
        let i = root + column + 6 * grid.width;
        (mesh.footing_heights[i] + mesh.footing_heights[i - grid.width]) * 0.5
    };
    for (left, right, axis) in [(3., 4.03, 5.5), (11.97, 13., 10.5)] {
        let beam = deck(axis as usize) - v * 0.18;
        let foot = a.min(b) - v * 0.15;
        if beam <= foot {
            continue;
        }
        // Water-darkened planks retain the soil behind the posts.
        for tier in 0..4 {
            let low = foot + (beam - foot) * (tier as f32 * 0.25);
            let high = low + (beam - foot) * 0.25;
            let wood = tint([0.244, 0.101, 0.048, 1.], 0.44 + tier as f32 * 0.12);
            let inset = if tier % 2 == 0 { 0.035 } else { 0. };
            boxy(&mut mesh.solid, [
                along(left + inset), along(right - inset), low, high, north, cross(12.),
            ], wood);
        }
        for d in [1., 11.] {
            let water = level(d / 12.);
            let post = |width: f32, y0: f32, y1: f32| [
                along(axis - width), along(axis + width), y0, y1, cross(d - width), cross(d + width),
            ];
            boxy(&mut mesh.solid, post(0.235, foot, beam), [0.19, 0.069, 0.029, 1.]);
            if beam > water + v * 0.32 {
                boxy(
                    &mut mesh.solid, post(0.27, water + 0.12 * v, water + 0.24 * v),
                    [0.065, 0.057, 0.048, 1.],
                );
            }
        }
    }
}

pub(in crate::mesh) fn timber_crossing(
    mesh: &mut SurfaceMeshData,
    west: f32,
    north: f32,
    u: f32,
    snow: bool,
) {
    let beam = |mesh: &mut SurfaceMeshData, [l, r, lo, hi, a, b]: [f32; 6], color| {
        let bounds = [
            west + l * u, west + r * u, lo * u,
            hi * u, north + a * u, north + b * u,
        ];
        boxy(mesh, bounds, color);
    };
    let wood = [0.36, 0.14, 0.056, 1.];
    let dark = [0.148, 0.057, 0.032, 1.];
    let pin = [0.076, 0.067, 0.064, 1.];
    let honey = [0.74, 0.36, 0.112, 1.];
    let rim = if snow { [0.85, 0.911, 0.966, 1.] } else { honey };
    let oak = if snow { [0.56, 0.63, 0.68, 1.] } else { [0.51, 0.253, 0.113, 1.] };
    let at = |x: f32, y: f32, z: f32| Vec3::new(west + x * u, y * u, north + z * u);

    // The deck continues under the outer rails. Its seams expose a
    // recessed stringer even in a grazing view up the drainage channel.
    beam(mesh, [0., 16., -0.25, -0.044, 0., 12.], dark);
    for i in 0..16 {
        let x = i as f32;
        let shade = 0.993 + 0.1 * (x * 2.7).sin() - 0.048 * (x * 1.71).cos();
        let board = tint(oak, shade);
        beam(mesh, [x + 0.014, x + 0.986, -0.12, -0.04, 0., 12.], tint(board, 0.69));
        // Chamfer the leading edges and wear a light track across the
        // middle, leaving the timber under each rail a little darker.
        let profile = [(0.014, -0.04), (0.064, 0.), (0.94, 0.), (0.986, -0.04)];
        for (j, pair) in profile.windows(2).enumerate() {
            let (l, lo) = pair[0];
            let (r, hi) = pair[1];
            let shade = [0.77, 1., 1.16][j];
            for (a, b, wear) in [(0., 1.55, 0.84), (1.55, 10.45, 1.), (10.45, 12., 0.84)] {
                paint(mesh, [
                    at(x + l, lo, a), at(x + l, lo, b),
                    at(x + r, hi, b), at(x + r, hi, a),
                ], tint(board, shade * wear));
            }
        }
        for j in [0.19, 0.46, 0.76] {
            let start = 1.94 + (x * 0.37 + j).fract() * 5.2;
            let end = start + 1.75 + 0.92 * (x + j).sin();
            let drift = 0.06 * (x * 1.97 + j).sin();
            let a = x + j;
            let b = a + drift;
            paint(mesh, [
                at(a, 0.006, start), at(b, 0.006, end),
                at(b + 0.012, 0.006, end), at(a + 0.042, 0.006, start),
            ], tint(board, if j == 0.46 { 1.18 } else { 0.76 }));
        }
        for z in [2.38, 9.62] {
            beam(mesh, [x + 0.435, x + 0.565, 0., 0.017, z - 0.065, z + 0.065], pin);
        }
    }
    for z in [1., 11.] {
        let point = |x: f32, y: f32| at(x, y, z);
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
            timber(mesh, x - 0.235, x + 0.235, 0.19, 0.31, 0.255, pin);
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
