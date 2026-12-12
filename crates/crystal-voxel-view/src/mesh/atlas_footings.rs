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
    let lawn = matches!(key, "cottage" | "boathouse");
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
    let ring = |pad: f32, h: f32| {
        let a = (x - half * sx - pad * u).max(west);
        let b = (x + half * sx + pad * u).min(east);
        let n = (z - rear * sz - pad * v).max(north);
        let s = (z + front * sz + pad * v).min(south);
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
            [ground, ground, shade, shade],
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
            let cap = [0.608 * tone, 0.481 * tone, 0.347 * tone, 1.];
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
                [cap, cap, face, face],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
