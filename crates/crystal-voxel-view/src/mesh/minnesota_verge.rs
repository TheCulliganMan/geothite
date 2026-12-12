//! Flush dressed stone around the lawn. Each chamfer belongs to the path
//! cell, with the same support and contact shadows as the walking surface.

use super::super::append_quad_colors;
use super::{Color, SurfaceMeshData, mix};

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    y: f32,
    [w, e, n, s]: [f32; 4],
    sides: [bool; 4],
    lawn: Color,
    path: Color,
) -> [f32; 4] {
    let unit = (e - w).min(s - n);
    let width = 0.245 * unit;
    let [west, east, north, south] = sides.map(|side| if side { width } else { 0. });
    let stone = mix(path, [0.89, 0.793, 0.571], 0.43);
    let joint = mix(lawn, path, 0.68).map(|c| c * 0.55);
    let lip = stone.map(|c| c * 1.09);
    let shade = stone.map(|c| c * 0.73);
    let courses = [
        (0., 0.21, mix(lawn, path, 0.47), joint),
        (0.21, 0.34, shade, lip),
        (0.34, 0.82, lip, stone),
        (0.82, 0.93, stone, shade),
        (0.93, 1., joint, joint),
    ];
    // Follow the perimeter in face order. Miter adjacent courses by sharing
    // their diagonal endpoints, easing the outer corners into the turf.
    let corners = [[w, n], [w, s], [e, s], [e, n]];
    let edges = [west, south, east, north];
    for i in 0..4 {
        if edges[i] == 0. {
            continue;
        }
        let [x, z] = corners[i];
        let [x1, z1] = corners[(i + 1) % 4];
        let length = (x1 - x).abs() + (z1 - z).abs();
        let (dx, dz) = ((x1 - x) / length, (z1 - z) / length);
        let start = edges[(i + 3) % 4] > 0.;
        let end = edges[(i + 1) % 4] > 0.;
        let shoulder = 0.39 * unit;
        let point = |along: f32, t: f32| {
            let inset = width * t;
            let round = width * (t + t * (1. - t) * 0.93);
            let (u, v) = if along == 0. && start {
                (round, round)
            } else if along == length && end {
                (length - round, round)
            } else {
                (along, inset)
            };
            [x + dx * u + dz * v, y, z + dz * u - dx * v]
        };
        let a = if start { shoulder } else { 0. };
        let b = if end { length - shoulder } else { length };
        for (left, right) in [(0., a), (a, b), (b, length)] {
            if right <= left {
                continue;
            }
            for (lo, hi, outer, inner) in courses {
                let points = [
                    point(left, lo),
                    point(right, lo),
                    point(right, hi),
                    point(left, hi),
                ];
                let colors = [outer, outer, inner, inner].map(|[r, g, b]| [r, g, b, 1.]);
                append_quad_colors(mesh, points, [0., 1., 0.], [[0.; 2]; 4], colors);
            }
        }
    }
    [w + west, e - east, n + north, s - south]
}
