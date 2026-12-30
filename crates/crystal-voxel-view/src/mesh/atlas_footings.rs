//! A low course of cut stone with a shaded joint where it meets the ground.
//! The wall line follows the exported building, independent of roof overhang.

use bevy::prelude::Vec3;

use crate::mesh::modeled_dungeons::cave_stones;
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
    // Turf falls away from the sill. Let the cast shade sink into the
    // grass before the border, while stone forecourts stay level.
    let outer = ring(0.437, if lawn { 0.012 } else { 0.074 });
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

/// Leave the floor of a home on the terrain when its roof fades. The
/// perimeter stones own the first quarter course. Slip the joist bed just
/// under that lip, then orient the woven runner toward the actual doorway.
pub(super) fn pine_floor(
    out: &mut SurfaceMeshData,
    [west, east, back, front]: [f32; 4],
    [u, v]: [f32; 2],
    (town, address, entrance): (&str, [i32; 2], usize),
) {
    let (x0, x1) = (west + 0.225 * u, east - 0.225 * u);
    let (z0, z1) = (back + 0.225 * v, front - 0.225 * v);
    let mut surface = |a, b, n, s, h, [r, g, b0]: [f32; 3]| {
        let y = h * v;
        append_quad_colors(
            out,
            [[a, y, n], [a, y, s], [b, y, s], [b, y, n]],
            [0., 1., 0.],
            [ATLAS_PAINT_UV; 4],
            [0.77, 0.96, 1., 0.88].map(|light| [r * light, g * light, b0 * light, 1.]),
        );
    };
    surface(x0, x1, z0, z1, 0.105, [0.095, 0.047, 0.028]);
    let course = ((z1 - z0) / (0.48 * v)).round().max(1.) as usize;
    let pitch = (z1 - z0) / course as f32;
    let seed = (address[0] + 7 * address[1]).rem_euclid(23) as usize;
    let pine = [
        [0.48, 0.258, 0.123],
        [0.392, 0.196, 0.089],
        [0.535, 0.303, 0.153],
        [0.455, 0.226, 0.103],
        [0.422, 0.229, 0.122],
    ];
    for row in 0..course {
        let z = z0 + row as f32 * pitch;
        let shift = [0., 1.55, 0.72, 2.02][(seed + row) % 4];
        let mut x = x0 - shift * u;
        let mut piece = seed + row * 3;
        while x < x1 {
            let start = x.max(x0);
            let end = (x + 2.83 * u).min(x1);
            let shade = if row == 0 || row + 1 == course { 0.64 } else { 1. };
            let plank = pine[piece % pine.len()].map(|c| c * shade);
            if end > start + 0.03 * u {
                surface(start, end - 0.016 * u, z, z + 0.961 * pitch, 0.138, plank);
                if end - start > 1.2 * u && piece % 3 != 1 {
                    let h = z + pitch * if piece % 2 == 0 { 0.23 } else { 0.64 };
                    surface(start + 0.31 * u, end - 0.4 * u, h, h + 0.045 * v, 0.147,
                        plank.map(|c| c * 0.79));
                }
            }
            piece += 1;
            x += 2.83 * u;
        }
    }

    // Blue wool at the riverside, spruce in the snow belt and russet in
    // the south. Each rug has an undyed selvage and two rows of fringe.
    let wool = match town {
        "MnR01C00R00" | "MnDuluth" | "MnGrandMarais" => [0.039, 0.151, 0.218],
        "MnR12C00R00" | "MnR17C00R00" | "MnRainyRiverIcefields" => [0.036, 0.139, 0.105],
        _ => [0.354, 0.066, 0.043],
    };
    let cream = [0.825, 0.607, 0.324];
    let width = (x1 - x0).min(2.44 * u) * 0.5;
    let x = (west + (entrance as f32 - 0.30) * u).clamp(x0 + width, x1 - width);
    let end = z1 - 0.37 * v;
    let begin = (end - 3.12 * v).max(z0 + 0.4 * v);
    if begin + v > end {
        return;
    }
    surface(x - width, x + width, begin, end, 0.16, wool);
    for side in [-1., 1.] {
        let selvage = x + width * side * 0.883;
        surface(selvage - 0.036 * u, selvage + 0.036 * u, begin, end, 0.171, cream);
        let edge = if side < 0. { begin } else { end };
        let hem = edge - side * 0.245 * v;
        surface(x - width, x + width, hem - 0.052 * v, hem + 0.052 * v, 0.173, cream);
        for i in -5..=5 {
            let thread = x + i as f32 * 0.175 * width;
            let tip = edge + side * (0.149 + 0.019 * (i % 2) as f32) * v;
            surface(thread - 0.052 * u, thread + 0.052 * u, edge.min(tip), edge.max(tip),
                0.165, cream);
        }
    }
    let cz = (begin + end) * 0.5;
    let knot = (end - begin) / 15.;
    for row in -3_i32..=3 {
        let span = (3 - row.abs()) as f32 * 0.159 * width;
        let z = cz + row as f32 * knot;
        for tip in [x - span, x + span] {
            surface(tip - 0.118 * u, tip + 0.118 * u, z - 0.5 * knot, z + 0.5 * knot,
                0.177, cream);
            if span == 0. {
                break;
            }
        }
    }
}

/// The exposed bed is sheltered by the shop, even in winter. Set warm
/// stone alternating with blue-gray, with a brass strip at the actual door.
pub(super) fn terrazzo(
    out: &mut SurfaceMeshData,
    [west, east, back, front]: [f32; 4],
    door: f32,
    [u, v]: [f32; 2],
) {
    let (x0, x1) = (west + 0.224 * u, east - 0.224 * u);
    let (z0, z1) = (back + 0.224 * v, front - 0.224 * v);
    let mut slab = |a, b, n, s, height, [r, g, b0]: [f32; 3]| {
        let y = height * v;
        append_quad_colors(
            out,
            [[a, y, n], [a, y, s], [b, y, s], [b, y, n]],
            [0., 1., 0.],
            [ATLAS_PAINT_UV; 4],
            [[r * 0.87, g * 0.87, b0 * 0.87, 1.], [r, g, b0, 1.],
             [r, g, b0, 1.], [r * 0.94, g * 0.94, b0 * 0.94, 1.]],
        );
    };
    slab(x0, x1, z0, z1, 0.11, [0.13, 0.11, 0.12]);
    let (a, b) = (x0 + 0.22 * u, x1 - 0.22 * u);
    let (n, s) = (z0 + 0.22 * v, z1 - 0.22 * v);
    let columns = ((b - a) / u * 1.31).round().max(2.) as usize;
    let rows = ((s - n) / v * 1.31).round().max(2.) as usize;
    let dx = (b - a) / columns as f32;
    let dz = (s - n) / rows as f32;
    for j in 0..rows {
        for i in 0..columns {
            let x = a + dx * i as f32;
            let z = n + dz * j as f32;
            let color = match (i + j) % 2 {
                0 => [0.46, 0.36, 0.24],
                _ => [0.225, 0.245, 0.225],
            };
            slab(x, x + dx * 0.982, z, z + dz * 0.982, 0.143, color);
        }
    }
    let brass = [0.77, 0.48, 0.17];
    for x in [x0 + 0.079 * u, x1 - 0.146 * u] {
        slab(x, x + 0.067 * u, z0, z1, 0.146, brass);
    }
    for z in [z0 + 0.079 * v, z1 - 0.146 * v] {
        slab(x0 + 0.146 * u, x1 - 0.146 * u, z, z + 0.067 * v, 0.146, brass);
    }
    let x = door.clamp(x0 + 0.92 * u, x1 - 0.92 * u);
    slab(x - 0.88 * u, x + 0.88 * u, z1 - 0.89 * v, z1, 0.16, [0.035, 0.115, 0.116]);
    for j in -3..=3 {
        let t = x + j as f32 * u * 0.21;
        slab(t - 0.026 * u, t + 0.026 * u, z1 - 0.81 * v, z1 - 0.13 * v, 0.18, brass);
    }
}

/// Close the exposed underside of a lawn cut into the river bank. The
/// downhill courses widen at the toe, with broken joints under the sod.
pub(super) fn retaining_courses(
    out: &mut SurfaceMeshData,
    [west, east, north, south]: [f32; 4],
    [u, v]: [f32; 2],
    snow: bool,
) {
    let ring = |drop: f32| {
        let inset = 0.075 * drop;
        let (x, z) = (inset * u, inset * v);
        // The level path meets the southern border at grade. Stop the
        // masonry there, under the thin cover of turf or snow.
        let y = -drop * v;
        [
            Vec3::new(west - x, y, north - z),
            Vec3::new(west - x, y, south - 0.018 * v),
            Vec3::new(east + x, y, south - 0.018 * v),
            Vec3::new(east + x, y, north - z),
        ]
    };
    let mut top = ring(0.);
    for (row, drop) in [0.11, 0.53, 1.03, 1.46, 1.99, 2.45].into_iter().enumerate() {
        let bottom = ring(drop);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let edge = top[j] - top[i];
            let normal = edge.cross(top[i] - bottom[i]).normalize().to_array();
            let count = (edge.length() / (1.08 * if i % 2 == 0 { v } else { u })).round();
            let mut a = 0.;
            let mut k = 0;
            while a < 1. {
                let tone = [0.95, 0.79, 1.11, 0.87, 1.][(k + 3 * row + i) % 5];
                let next = if k == 0 && row % 2 == 0 { 0.5 } else { tone };
                let b = if a + (next + 0.31) / count >= 1. { 1. } else { a + next / count };
                let light = tone * (1. - 0.19 * drop);
                let face = if row == 0 {
                    [0.097, 0.073, 0.043, 1.]
                } else {
                    [0.215 * light, 0.20 * light, 0.184 * light, 1.]
                };
                let [r, g, b_stone, _] = face;
                let shade = [0.65 * r, 0.65 * g, 0.67 * b_stone, 1.];
                append_quad_colors(
                    out,
                    [
                        bottom[i].lerp(bottom[j], a).to_array(),
                        bottom[i].lerp(bottom[j], b).to_array(),
                        top[i].lerp(top[j], b).to_array(),
                        top[i].lerp(top[j], a).to_array(),
                    ],
                    normal,
                    [ATLAS_PAINT_UV; 4],
                    [shade, shade, face, face],
                );
                a = b;
                k += 1;
            }
        }
        top = bottom;
    }

    // Low fieldstones where the spray channel cuts under the west
    // planter. Taper them out at the first lawn cell, clear of the door.
    for (seed, x, z, radius, base, h) in [
        (43, -0.06, -0.03, 0.49, -0.26, 0.64),
        (44, 0.37, 0.09, 0.42, -0.14, 0.53),
        (45, 0.76, 0.04, 0.25, -0.07, 0.33),
    ] {
        let x = west + u * x;
        let z = south + v * z;
        let (dx, dz) = (u * radius, v * radius * 0.82);
        cave_stones::append(
            out,
            [x - dx, x + dx, z - dz, z + dz],
            base * v,
            h * v,
            snow,
            true,
            [seed, 44],
        );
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
