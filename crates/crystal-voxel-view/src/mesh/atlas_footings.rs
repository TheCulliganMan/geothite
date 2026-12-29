//! A low course of cut stone with a shaded joint where it meets the ground.
//! The wall line follows the exported building, independent of roof overhang.

use bevy::prelude::Vec3;

use crate::mesh::{SurfaceMeshData, append_quad_colors};
use crate::scenery_finish::ATLAS_PAINT_UV;

pub(super) fn append(
    out: &mut SurfaceMeshData,
    key: &str,
    [x, _, z]: [f32; 3],
    [sx, _, sz]: [f32; 3],
    [west, east, north, south]: [f32; 4],
    [u, v]: [f32; 2],
    snow: bool,
) {
    // The station and inn have full-width projecting timber porches.
    let (half, rear, front) = match key {
        "station" => (2.804, 1.634, 1.509),
        "inn" => (2.065, 1.541, 1.537),
        "cottage" => (1.637, 1.386, 1.231),
        "boathouse" => (1.637, 1.372, 1.366),
        "market" | "bakery" => (2.082, 1.542, 1.051),
        _ => return,
    };
    contact(
        out,
        [x - half * sx, x + half * sx, z - rear * sz, z + front * sz],
        [west, east, north, south],
        [u, v],
        matches!(key, "cottage" | "boathouse"),
        snow,
    );
}

/// Horizontal contact shadow and a dressed stone lip around a wall course.
pub(super) fn contact(
    out: &mut SurfaceMeshData,
    [left, right, back, front]: [f32; 4],
    [west, east, north, south]: [f32; 4],
    [u, v]: [f32; 2],
    lawn: bool,
    snow: bool,
) {
    let ground = if lawn {
        [0.239, 0.308, 0.11, 1.]
    } else {
        [0.523, 0.375, 0.251, 1.]
    };
    let shade = if lawn {
        [0.047, 0.055, 0.021, 1.]
    } else {
        [0.125, 0.076, 0.042, 1.]
    };
    // This contact ring sits above the lot plinth. A snowy plinth alone
    // cannot cover it. Preserve its shadow gradient without summer grass;
    // only truly exposed horizontal surfaces receive the snow finish.
    let ground = if snow { [0.78, 0.86, 0.92, 1.] } else { ground };
    let ground_shadow = if snow { [0.37, 0.48, 0.58, 1.] } else { shade };
    let ring = |pad: f32, h: f32| {
        let a = (left - pad * u).max(west);
        let b = (right + pad * u).min(east);
        let n = (back - pad * v).max(north);
        let s = (front + pad * v).min(south);
        [[a, n], [a, s], [b, s], [b, n]].map(|[a, b]| [a, h * v, b])
    };
    let outer = ring(0.437, 0.074);
    let base = ring(0., 0.074);
    let rim = ring(0., 0.211);
    let wall = ring(-0.237, 0.211);
    let top = [0., 1., 0.];
    let normals = [[-1., 0., 0.], [0., 0., 1.], [1., 0., 0.], [0., 0., -1.]];
    let uv = [ATLAS_PAINT_UV; 4];
    for (i, normal) in normals.into_iter().enumerate() {
        let j = (i + 1) % 4;
        append_quad_colors(
            out,
            [outer[i], outer[j], base[j], base[i]],
            top,
            uv,
            [ground, ground, ground_shadow, ground_shadow],
        );
        // Each stone is two visible faces. No hidden wall, base or end caps.
        let a = Vec3::from_array(base[i]);
        let b = Vec3::from_array(base[j]);
        let count = (a.distance(b) / (1.11 * if i % 2 == 0 { v } else { u }))
            .round()
            .max(1.) as usize;
        let edge = |points: [[f32; 3]; 4], k: usize| {
            Vec3::from_array(points[i])
                .lerp(Vec3::from_array(points[j]), k as f32 / count as f32)
                .to_array()
        };
        for k in 0..count {
            let tone = [0.89, 1.06, 0.96, 0.82, 1.][(k + i) % 5];
            let face = [0.315 * tone, 0.217 * tone, 0.162 * tone, 1.];
            let cap = if snow {
                [0.76 * tone, 0.84 * tone, 0.91 * tone, 1.]
            } else {
                [0.608 * tone, 0.481 * tone, 0.347 * tone, 1.]
            };
            let cap_inner = if snow {
                [0.57 * tone, 0.66 * tone, 0.74 * tone, 1.]
            } else {
                face
            };
            let [lo, hi] = [edge(rim, k), edge(rim, k + 1)];
            append_quad_colors(
                out,
                [edge(base, k), edge(base, k + 1), hi, lo],
                normal,
                uv,
                [shade, shade, face, face],
            );
            append_quad_colors(
                out,
                [lo, hi, edge(wall, k + 1), edge(wall, k)],
                top,
                uv,
                [cap, cap, cap_inner, cap_inner],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_foundation_ring_sheds_green_only_on_exposed_snow_caps() {
        for key in ["cottage", "boathouse", "station", "market"] {
            let mut clear = SurfaceMeshData::default();
            let mut snow = SurfaceMeshData::default();
            for (out, winter) in [(&mut clear, false), (&mut snow, true)] {
                append(out, key, [30., 0., 22.], [8., 8., 8.], [0., 60., 0., 44.], [8., 8.], winter);
            }
            assert_eq!(clear.positions, snow.positions);
            assert_eq!(clear.normals, snow.normals);
            assert_eq!(clear.uvs, snow.uvs);
            assert_eq!(clear.indices, snow.indices);
            let mut count = 0;
            for i in 0..snow.positions.len() {
                if snow.normals[i][1] > 0.99 {
                    count += 1;
                    let [r,g,b,_] = snow.colors[i];
                    assert!(b >= g && g >= r && r >= 0.36, "green or brown exposed cap in {key}");
                } else {
                    assert_eq!(clear.colors[i], snow.colors[i], "existing quarry face in {key}");
                }
            }
            assert!(count >= 16);
            assert!(clear.colors.iter().any(|c| c[1] > c[0] && c[2] < 0.12) || !matches!(key,"cottage"|"boathouse"));
        }
    }

    #[test]
    fn low_courses_face_outward_and_shadows_stop_at_the_lot_boundary() {
        for key in ["station", "inn", "market", "bakery", "boathouse", "cottage"] {
            let mut surface = SurfaceMeshData::default();
            append(
                &mut surface,
                key,
                [3., 0., 2.],
                [1.; 3],
                [0., 6., 0., 4.],
                [1.; 2],
                false,
            );
            assert!((20..48).contains(&(surface.positions.len() / 4)));
            assert!(surface.uvs.iter().all(|&uv| uv == ATLAS_PAINT_UV), "{key}");
            for (points, normals) in surface
                .positions
                .chunks_exact(4)
                .zip(surface.normals.chunks_exact(4))
            {
                for &[x, y, z] in points {
                    assert!((0.0..=6.).contains(&x) && (0.0..=4.).contains(&z));
                    assert!((0.062..0.22).contains(&y));
                }
                let origin = Vec3::from_array(points[0]);
                let edge = Vec3::from_array(points[1]) - origin;
                let next = Vec3::from_array(points[2]) - origin;
                assert!(edge.cross(next).dot(Vec3::from_array(normals[0])) > 0.);
            }
        }
    }
}
