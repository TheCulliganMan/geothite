//! The purple and gold split geode below Mankato Campus Hall.
//! Every facet replaces its part of the ground. The inlay is flush even
//! when the visible grid includes only one edge of the courtyard.

use bevy::math::{Vec2, Vec3};
use crystal_render_api::mankato::GEODE_CENTER;

use super::compass::Cell;
use super::{SurfaceMeshData, append_quad_colors};

// Split each source cell only at its two outer bevels. The joints
// line up with the 16-pixel flags in the classic court, stopping at
// the unbroken square that holds the star.
fn limestone(
    out: &mut SurfaceMeshData,
    [w, e, n, s]: [f32; 4],
    [x, z]: [i32; 2],
    ivory: Vec3,
    joint: Vec3,
) {
    let step = |axis: i32| {
        if axis.rem_euclid(2) == 0 {
            ([0., 0.90, 1.], 2)
        } else {
            ([0., 0.10, 1.], 0)
        }
    };
    let (u, edge_u) = step(x);
    let (v, edge_v) = step(z);
    let slab = (x + 1).div_euclid(2) * 3 + (z + 1).div_euclid(2) * 5;
    let stone = ivory * (0.912 + slab.rem_euclid(7) as f32 * 0.012);
    let color = |i: usize, j: usize| {
        let c = if i == edge_u || j == edge_v { joint } else { stone };
        c.extend(1.).to_array()
    };
    for j in 0..2 {
        for i in 0..2 {
            let corners = [[i, j], [i, j + 1], [i + 1, j + 1], [i + 1, j]];
            let vertices = corners.map(|[a, b]| [w + (e - w) * u[a], 0., n + (s - n) * v[b]]);
            let colors = corners.map(|[a, b]| color(a, b));
            append_quad_colors(out, vertices, [0., 1., 0.], [[0.; 2]; 4], colors);
        }
    }
}

pub(in crate::mesh) fn append(
    out: &mut SurfaceMeshData,
    bounds: [f32; 4],
    point: [i32; 2],
    snow: f32,
) {
    let [x, z] = point;
    let dx = x - GEODE_CENTER[0] / 8;
    let dz = z - GEODE_CENTER[1] / 8;
    let frost = snow.clamp(0., 1.);
    let ivory = Vec3::new(0.941, 0.798, 0.541).lerp(Vec3::new(0.805, 0.883, 0.944), frost);
    let joint = Vec3::new(0.514, 0.389, 0.269).lerp(Vec3::new(0.476, 0.598, 0.695), frost);
    if !(-3..3).contains(&dx) || !(-3..3).contains(&dz) {
        limestone(out, bounds, [dx, dz], ivory, joint);
        return;
    }

    let cell = Cell::new(bounds, [dx, dz], 3.);
    let amethyst = Vec3::new(0.142, 0.055, 0.255).lerp(Vec3::new(0.094, 0.092, 0.235), frost);
    let gold = Vec3::new(0.905, 0.433, 0.055).lerp(Vec3::new(0.625, 0.404, 0.137), frost);
    let bevel = gold.lerp(ivory, 0.52);
    let p = |x, z| Vec2::new(x, z) / 24.;
    // The two halves meet along a narrow pale stone fissure. The four
    // triangular faces reverse their light and dark cuts across it.
    let face = if (dx < 0) == (dz < 0) { amethyst } else { gold };
    let a = p(1.5, 0.);
    let b = p(1.5, 10.25);
    let c = p(11.75, 0.);
    cell.facet(out, [a, b, c, a], [face * 0.88, face * 1.22, face, face]);
    cell.facet(
        out,
        [b, p(1.5, 13.25), p(14.75, 0.), c],
        [amethyst * 1.55, amethyst, amethyst * 0.77, amethyst],
    );
    cell.facet(out, [Vec2::ZERO, p(0., 14.75), p(1.5, 13.25), a], [ivory; 4]);

    // The native outline uses max(x,y) + min(x,y)/2. On a diagonal the
    // radius lands at 2/3 of its distance along an axis.
    for side in 0..2 {
        let endpoints = |r, diagonal| {
            let path = [p(r, 0.), p(diagonal, diagonal), p(0., r)];
            [path[side], path[side + 1]]
        };
        let mut inside = endpoints(14.75, 7.375);
        let mut band = |outside: [Vec2; 2], inner: Vec3, outer: Vec3| {
            cell.facet(
                out,
                [inside[0], inside[1], outside[1], outside[0]],
                [inner, inner, outer, outer],
            );
            inside = outside;
        };
        for (r, inner, outer) in [
            (15.55, ivory, ivory * 0.84),
            (17.55, amethyst * 0.80, amethyst * 1.32),
            (17.93, bevel, gold),
            (19.55, gold, gold * 0.84),
            (21.55, amethyst * 1.32, amethyst * 0.74),
            (21.91, joint, ivory * 0.91),
        ] {
            band(endpoints(r, r * (2. / 3.)), inner, outer);
        }
        band(endpoints(23.64, 23.64), ivory * 0.96, ivory);
        band(endpoints(24., 24.), ivory * 0.94, joint);
    }
}
