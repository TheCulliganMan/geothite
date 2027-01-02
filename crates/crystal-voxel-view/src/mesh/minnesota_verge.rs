//! Flush dressed stone around the lawn. Each chamfer belongs to the path
//! cell, with the same support and contact shadows as the walking surface.

use super::super::append_quad_colors;
use super::super::new_bark::lattice;
use super::{Color, SurfaceMeshData, mix};

/// A little soil collects on the paving against the curb. Shade the existing
/// clipped stones, fading to their clean colour towards the walking line.
pub(super) fn patina(
    [x, _, z]: [f32; 3],
    [w, e, n, s]: [f32; 4],
    sides: [bool; 4],
    unit: f32,
) -> f32 {
    let mut distance = unit;
    for (enabled, gap) in sides.into_iter().zip([x - w, e - x, z - n, s - z]) {
        if enabled {
            distance = distance.min(gap);
        }
    }
    (1. - distance / (unit * 0.48)).clamp(0., 1.).powi(2)
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    y: f32,
    [w, e, n, s]: [f32; 4],
    sides: [bool; 4],
    local: [i32; 2],
    lawn: Color,
    path: Color,
) -> [f32; 4] {
    let unit = (e - w).min(s - n);
    let width = 0.245 * unit;
    let [west, east, north, south] = sides.map(|side| if side { width } else { 0. });
    let joint = mix(lawn, path, 0.68).map(|c| c * 0.55);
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
        // Two tiles per length of coping. Put the joint on the low-coordinate
        // end even where the perimeter runs backwards. Leave miters whole.
        let along = local[1 - i % 2];
        let row = local[i % 2];
        let block = (along + row.rem_euclid(2)).div_euclid(2);
        let grain = lattice(block, row + 71);
        let stone = mix(path, [0.89, 0.793, 0.571], 0.28 + 0.22 * grain)
            .map(|c| c * (0.87 + 0.18 * grain));
        let lip = stone.map(|c| c * 1.12);
        let shade = stone.map(|c| c * 0.67);
        let courses = [
            (0., 0.21, mix(lawn, path, 0.47), joint),
            (0.21, 0.34, shade, lip),
            (0.34, 0.82, lip, stone),
            (0.82, 0.93, stone, shade),
            (0.93, 1., joint, joint),
        ];
        let seam = (along + row).rem_euclid(2) == 0;
        let gap = unit * 0.042;
        let lead = seam && i < 2 && !start;
        let trail = seam && i >= 2 && !end;
        let a = if start { shoulder } else if lead { gap } else { 0. };
        let b = length - if end { shoulder } else if trail { gap } else { 0. };
        for (left, right, mortar) in [(0., a, lead), (a, b, false), (b, length, trail)] {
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
                let paint = if mortar && lo >= 0.21 && hi <= 0.93 {
                    [joint; 4]
                } else {
                    [outer, outer, inner, inner]
                };
                let colors = paint.map(|[r, g, b]| [r, g, b, 1.]);
                append_quad_colors(mesh, points, [0., 1., 0.], [[0.; 2]; 4], colors);
            }
        }
    }
    [w + west, e - east, n + north, s - south]
}
