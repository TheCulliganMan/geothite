//! St. Paul's public stair between two marble walks. The stair run is
//! read from the map. Only the apron and the bordering planting are fitted.

use std::sync::Arc;

use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::{RIDGE_TREAD, VisualTerraceDatum};

use super::new_bark::{lattice, minnesota_mosaic::Inlay};
use super::terrace_regions::TerraceSourceRegion;
use super::{SurfaceMeshData, append_quad_colors, outdoor_stairs, terrace_datum};
use crate::profile::{JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};
use crate::scenery_finish::{ATLAS_LIGHT_UV, PAVING_GRAIN_BASE};

pub(super) fn fit(regions: &[TerraceSourceRegion], datum: &mut Option<Arc<VisualTerraceDatum>>) {
    let Some(data) = datum else { return };
    let Some(region) = regions.iter().find(|r| r.map == "MnStPaul") else { return };
    let Some(&(origin, _, _)) = region.cells.first() else { return };
    let original = region.cells.iter().filter(|(at, source, _)| {
        let point = *at - origin;
        (72..76).contains(&point.x) && (28..32).contains(&point.y)
            && source.tileset_id.as_ref() == RIDGE_TREAD
    }).count();
    if original != 16 {
        return;
    }
    let sample = |z| terrace_datum::sample(Some(data.as_ref()), origin.as_vec2() + Vec2::new(78., z));
    let (Some(north), Some(south)) = (sample(27.), sample(33.)) else { return };
    // Level both landings all the way across the six lanes. Ease back into
    // the existing grade along the cross streets, away from the portico.
    let rise = (north - south).max(1.25 * SOURCE_TILE_HEIGHT / JUMP_LEDGE_HEIGHT);
    let data = Arc::make_mut(data);
    let levels = Arc::make_mut(&mut data.levels);
    let ease = |t: f32| {
        let t = t.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    for z in 1..40 {
        let depth = ease(z as f32 / 8.) * ease((40 - z) as f32 / 4.);
        let height = south + rise * ((32 - z) as f32 * 0.25).clamp(0., 1.);
        for x in 57..100 {
            let w = depth * ease((x - 56) as f32 / 8.) * ease((100 - x) as f32 / 8.);
            let at = origin + IVec2::new(x, z) - data.origin;
            for (corner, offset) in [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X].into_iter().enumerate() {
                let q = at - offset;
                if q.min_element() >= 0 && q.as_uvec2().cmplt(data.size).all() {
                    let v = &mut levels[q.y as usize * data.size.x as usize + q.x as usize][corner];
                    *v += w * (height - *v);
                }
            }
        }
    }
}

pub(super) fn landing(
    out: &mut SurfaceMeshData,
    bounds: [f32; 4],
    base: f32,
    point: IVec2,
    snow: bool,
) {
    let first = out.positions.len();
    if Inlay::capitol_section(out, bounds, point.to_array()) {
        for position in &mut out.positions[first..] {
            position[1] += base;
        }
        return;
    }
    let [w, e, n, s] = bounds;
    let [x, z] = point.to_array();
    let shade = 0.91 + 0.105 * lattice(x.div_euclid(2), z);
    let stone = if snow { [0.68, 0.752, 0.84] } else { [0.71, 0.659, 0.597] };
    let mut band = |u: f32, v: f32, high: f32, low: f32, dark: f32| {
        let uv = [[u, high], [u, low], [v, low], [v, high]];
        let p = uv.map(|[a, b]| [w + a * (e - w), base, n + b * (s - n)]);
        let tex = uv.map(|[a, b]| [
            PAVING_GRAIN_BASE[0] + x as f32 + a, PAVING_GRAIN_BASE[1] - z as f32 - b,
        ]);
        let [r, g, b] = stone.map(|color| color * shade * dark);
        append_quad_colors(out, p, Vec3::Y.to_array(), tex, [[r, g, b, 1.]; 4]);
    };
    let left = if x % 2 == 0 { 0.035 } else { 0. };
    if left > 0. {
        band(0., left, 0., 1., 0.62);
    }
    band(left, 1., 0., 0.04, 0.65);
    band(left, 1., 0.04, 0.09, 1.14);
    band(left, 1., 0.09, 1., 1.);
}

pub(super) fn tread(
    out: &mut SurfaceMeshData,
    bounds: [f32; 4],
    base: f32,
    height: f32,
    snow: f32,
    column: i32,
    step: usize,
) {
    let [w, e, n, s] = bounds;
    let pixel = (e - w) / 16.;
    let tone = 0.94 + 0.06 * lattice(column, step as i32);
    let limestone = Vec3::new(0.683, 0.619, 0.551);
    let paint = limestone.lerp(Vec3::new(0.78, 0.856, 0.956), snow * 0.82) * tone;
    outdoor_stairs::slab(out, bounds, base, [height; 2], pixel * 0.23, paint.to_array());
    if matches!(column, 73 | 83) {
        let x = if column == 73 { w + pixel * 1.2 } else { e - pixel * 1.85 };
        let y = height + pixel * 0.059;
        outdoor_stairs::slab(
            out, [x, x + pixel * 0.65, n, s - pixel * 0.31],
            height - pixel * 0.12, [y; 2], pixel * 0.02, [0.63, 0.397, 0.096],
        );
    }
}

pub(super) fn bed(
    out: &mut SurfaceMeshData,
    bounds: [f32; 4],
    base: f32,
    point: IVec2,
    snow: bool,
) {
    let [w, e, n, s] = bounds;
    let u = e - w;
    let x = point.x;
    let z = point.y;
    let wall = base + 0.34 * u;
    let edge = matches!(x, 64 | 71 | 84 | 87) || matches!(z, 28 | 31);
    let stone = if snow { [0.72, 0.81, 0.94] } else { [0.57, 0.525, 0.483] };
    outdoor_stairs::slab(out, bounds, base - 0.32 * u, [wall; 2], 0.035 * u,
        if edge { stone } else { [0.096, 0.148, 0.047] });
    if matches!(x, 71 | 84) && matches!(z, 28 | 31) {
        let head = wall + 0.88 * u;
        let inset = |d: f32| [w + d * u, e - d * u, n + d * u, s - d * u];
        outdoor_stairs::slab(out, inset(0.16), wall - 0.2 * u, [head; 2], u * 0.045, stone);
        outdoor_stairs::slab(out, inset(0.1), head - u * 0.12, [head + u * 0.09; 2],
            u * 0.049, [0.293, 0.165, 0.063]);
        let start = out.uvs.len();
        outdoor_stairs::slab(out, inset(0.21), head + 0.08 * u, [head + 0.49 * u; 2],
            u * 0.09, [0.99, 0.68, 0.23]);
        out.uvs[start..].fill([ATLAS_LIGHT_UV[0], 0.53]);
        outdoor_stairs::slab(out, inset(0.14), head + u * 0.45, [head + 0.67 * u; 2],
            u * 0.13, [0.128, 0.182, 0.168]);
    } else if !edge {
        super::new_bark::planter(
            out,
            Vec3::new((w + e) * 0.5, wall, (n + s) * 0.5),
            u,
            [x, z],
            snow,
        );
    }
}

/// The two pavilion peaks carry the mirrored blue flags from the map.
/// Each star shares the cloth's seams, including when the fly bends.
pub(super) fn flags(out: &mut SurfaceMeshData, origin: Vec3, scale: Vec3) {
    let brass = [0.76, 0.455, 0.124];
    for (x, side) in [(2.31, 1.), (13.69, -1.)] {
        let peak = origin + Vec3::new(x, 5.54, -2.4) * scale;
        for (radius, low, high, color) in [
            (0.16, -0.18, 0.22, brass),
            (0.045, 0.2, 2.64, [0.38, 0.259, 0.135]),
            (0.104, 2.55, 2.76, brass),
        ] {
            let lo = peak + scale * Vec3::new(-radius, low, -radius);
            let hi = peak + scale * Vec3::new(radius, high, radius);
            outdoor_stairs::slab(
                out, [lo.x, hi.x, lo.z, hi.z], lo.y, [hi.y; 2], radius * scale.y * 0.48, color,
            );
        }
        // At the hoist, subdivide the navy cloth at the points of the star.
        // The wide, brighter blue end is free to curl.
        let seam = |t: f32, half: f32| {
            let middle = peak + scale * Vec3::new(
                side * t * 1.84, 1.94 - t * t * 0.2, (t * 8.1).sin() * 0.17,
            );
            [0.55, half, -half, -0.55].map(|y| middle + Vec3::Y * y * scale.y)
        };
        let mut left = seam(0., 0.);
        let mut start = 0.;
        for (end, half) in [
            (0.06, 0.), (0.202, 0.095), (0.25, 0.376), (0.298, 0.095),
            (0.44, 0.), (0.5, 0.), (0.67, 0.), (0.83, 0.), (1., 0.),
        ] {
            let right = seam(end, half);
            let wind = |t: f32| [crate::north_light::CROWN_UV, t * t * 0.21];
            for band in 0..3 {
                let color = if band == 1 {
                    if end <= 0.06 || end > 0.44 {
                        continue;
                    }
                    [1., 0.97, 0.87, 1.]
                } else if end <= 0.5 {
                    [0.028, 0.089, 0.224, 1.]
                } else {
                    [0.088, 0.51, 0.79, 1.]
                };
                let p = [left[band], left[band + 1], right[band + 1], right[band]];
                let normal = (right[0] - left[0]).cross(Vec3::Y).normalize();
                let uv = [wind(start), wind(start), wind(end), wind(end)];
                let mut vertices = p.map(|v| v.to_array());
                append_quad_colors(out, vertices, normal.to_array(), uv, [color; 4]);
                vertices.swap(0, 1);
                vertices.swap(2, 3);
                append_quad_colors(out, vertices, (-normal).to_array(), uv, [color; 4]);
            }
            left = right;
            start = end;
        }
    }
}
