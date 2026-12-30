//! Tulips rooted inside the modeled lot. The house owns their terrace
//! placement and cutaway, including the little bouquets under the signs.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use super::{House, Pigment};
use crate::mesh::{SurfaceMeshData, append_quad_colors};
use crate::scenery_finish::ATLAS_PAINT_UV;

const CREAM: Pigment = [1., 0.894, 0.58];
const GOLD: Pigment = [1., 0.526, 0.018];
const SCARLET: Pigment = [0.97, 0.045, 0.024];
const SALMON: Pigment = [1., 0.248, 0.186];
const LEAF: Pigment = [0.13, 0.408, 0.046];
const STEM: Pigment = [0.039, 0.221, 0.053];

fn face(out: &mut SurfaceMeshData, p: [Vec3; 4], ink: Pigment, light: [f32; 4]) {
    let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
    let pigment = Vec3::from(ink);
    append_quad_colors(
        out,
        p.map(|p| p.to_array()),
        normal.to_array(),
        [ATLAS_PAINT_UV; 4],
        light.map(|f| (pigment * f).min(Vec3::ONE).extend(1.).to_array()),
    );
}

fn direction(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(c, 0., s)
}

// The stalk ends inside the cup. Paired triangles share a curved shoulder
// and a rolled rim, keeping the planting inside its original quad budget.
fn tulip<const N: usize>(
    out: &mut SurfaceMeshData,
    root: Vec3,
    scale: Vec3,
    angle: f32,
    pigment: Pigment,
) {
    let axis = direction(angle);
    let cup = Vec3::Y * 0.58 + axis * 0.057;
    let place = |p| root + scale * p;
    let mut draw = |points: [Vec3; 4], paint, light| {
        face(out, points.map(place), paint, light);
    };
    let stem = [0., TAU / 3., 2. * TAU / 3.].map(|a| direction(angle + a) * 0.036);
    for i in 0..3 {
        let a = stem[i];
        let b = stem[(i + 1) % 3];
        draw([a, a + cup, b + cup, b], STEM, [0.58, 1.2, 1.2, 0.58]);
    }
    for (turn, height, color) in [(0.34, 0.46, LEAF), (3.1, 0.621, STEM)] {
        let outward = direction(angle + turn);
        let blade = Vec3::Y.cross(outward) * 0.098;
        let middle = outward * 0.118 + Vec3::Y * height * 0.43;
        let tip = outward * 0.287 + Vec3::Y * height;
        for side in [blade, -blade] {
            draw(
                [Vec3::ZERO, middle + side, tip, middle - side],
                color,
                [0.44, 0.86, 1.62, 1.12],
            );
        }
    }
    let radial: [Vec3; N] = std::array::from_fn(|i| direction(angle + i as f32 * TAU / N as f32));
    let shoulder = radial.map(|r| cup + r * 0.218 + Vec3::Y * 0.176);
    let rim: [Vec3; N] = std::array::from_fn(|i| {
        // Three shallow clefts divide the broad, overlapping petals. Tilt
        // the upper part in the direction the stem is already growing.
        let cleft = if N == 4 { i % 2 == 1 } else { matches!(i, 2 | 5 | 7) };
        let (radius, lift) = if cleft { (0.151, 0.342) } else { (0.185, 0.408) };
        cup + radial[i] * radius + axis * 0.021 + Vec3::Y * lift
    });
    let mut petal = |points: [Vec3; 4], normals: [Vec3; 4], values: [f32; 4]| {
        let first = out.normals.len();
        // Window boxes and beds have different width and depth scales.
        // Transform normals by the reciprocal scale before normalizing.
        let normals = normals.map(|n| (n / scale).normalize().to_array());
        append_quad_colors(
            out,
            points.map(|p| place(p).to_array()),
            normals[0],
            [ATLAS_PAINT_UV; 4],
            values.map(|t| (Vec3::from(pigment) * t).min(Vec3::ONE).extend(1.).to_array()),
        );
        out.normals[first..].copy_from_slice(&normals);
    };
    let side = radial.map(|r| r - Vec3::Y * 0.17);
    let lip = radial.map(|r| r * 0.72 + Vec3::Y * 0.69);
    let inside = radial.map(|r| Vec3::Y - r * 0.64);
    let heart = cup + Vec3::Y * 0.238;
    for i in 0..N {
        let j = (i + 1) % N;
        petal(
            [shoulder[i], rim[i], rim[j], shoulder[j]],
            [side[i], lip[i], lip[j], side[j]],
            [0.88, 1.26, 1.26, 0.88],
        );
        if i.is_multiple_of(2) {
            let k = (i + 2) % N;
            petal(
                [cup, shoulder[i], shoulder[j], shoulder[k]],
                [Vec3::NEG_Y, side[i], side[j], side[k]],
                [0.42, 0.88, 0.88, 0.88],
            );
            petal(
                [heart, rim[k], rim[j], rim[i]],
                [Vec3::Y, inside[k], inside[j], inside[i]],
                [0.36, 1.07, 1.07, 1.07],
            );
        }
    }
}

pub(super) fn trough(
    out: &mut SurfaceMeshData,
    [x, z]: [f32; 2],
    [u, v]: [f32; 2],
    accent: Pigment,
) {
    let palette = [accent, CREAM, SCARLET, GOLD, accent];
    for (i, height) in [0.47, 0.64, 0.56, 0.49, 0.61].into_iter().enumerate() {
        let dx = (i as f32 - 2.) * 0.337;
        let dz = if i % 2 == 0 { 0.12 } else { -0.114 };
        tulip::<4>(
            out,
            Vec3::new(x + dx * u, 0.419 * v, z + dz * v),
            Vec3::new(0.617 * u, height * v, 0.617 * v),
            0.47 + i as f32 * 2.38,
            palette[i],
        );
    }
}

/// Plant only the verge inside an already blocked tree square. The caller
/// supplies the outward axis of the side that faces the pavement.
pub(in crate::mesh) fn tree_border(
    out: &mut SurfaceMeshData,
    center: Vec3,
    outward: Vec3,
    unit: f32,
    turn: f32,
    accent: Pigment,
) {
    let along = Vec3::Y.cross(outward);
    for (i, (dx, dz, h, color)) in [
        (-0.589, 0.037, 0.62, GOLD),
        (-0.199, -0.139, 0.89, accent),
        (0.137, 0.113, 0.72, CREAM),
        (0.495, -0.071, 0.819, SALMON),
    ]
    .into_iter()
    .enumerate()
    {
        tulip::<8>(
            out,
            center + (along * dx + outward * dz) * unit,
            Vec3::new(0.66, h, 0.66) * unit,
            turn + i as f32 * 2.4,
            color,
        );
    }
}

/// Fit two beds between the lowest projecting sill and the pavement.
/// Keep the full two-cell approach and every part of the step unobstructed.
pub(super) fn beds(
    out: &mut SurfaceMeshData,
    model: House,
    [door, south]: [f32; 2],
    [sx, _, sz]: [f32; 3],
    [u, v]: [f32; 2],
    accent: Pigment,
) {
    // Front limits of the exported porches and window boxes in model units.
    let (front, step) = match model.key {
        "station" => (1.509, 0.73),
        "cottage" => (1.393, 0.565),
        _ => return,
    };
    let depth = (0.04 * v + (model.depth * 0.5 - front) * sz).min(0.56 * v);
    let inner = (step * sx).max(u) + 0.101 * u;
    let outer = model.width * 0.5 * sx - 0.046 * u;
    if depth < 0.29 * v || outer - inner < 0.85 * u {
        return;
    }
    let count = ((outer - inner) / (0.306 * u)).round().min(8.) as usize;
    let pitch = (outer - inner) / count as f32;
    let palette = [SCARLET, GOLD, accent, CREAM, SALMON, GOLD, SCARLET, CREAM];
    for (side, phase) in [(-1., 0), (1., 3)] {
        let edge = |dx, dz| Vec3::new(door + side * dx, 0.094 * v, south - dz * depth);
        let mut top = [
            edge(inner, 0.93),
            edge(inner, 0.07),
            edge(outer, 0.07),
            edge(outer, 0.93),
        ];
        if side < 0. {
            top.reverse();
        }
        let center = (top[0] + top[2]) * 0.5;
        let base = top.map(|p| {
            p + (p - center).signum() * Vec3::new(0.023 * u, 0., 0.036 * depth)
                - Vec3::Y * (0.055 * v)
        });
        for i in 0..4 {
            let j = (i + 1) % 4;
            face(
                out,
                [base[i], base[j], top[j], top[i]],
                STEM,
                [0.24, 0.24, 0.86, 0.86],
            );
        }
        face(out, top, [0.043, 0.114, 0.025], [1.; 4]);
        for i in 0..count {
            let k = (i + phase) % palette.len();
            let h = [0.53, 0.718, 0.591, 0.428, 0.699, 0.58, 0.46, 0.63][k];
            let root = edge(
                inner + pitch * (i as f32 + 0.5),
                if k.is_multiple_of(2) { 0.37 } else { 0.63 },
            );
            tulip::<8>(
                out,
                root,
                Vec3::new(pitch * 1.47, h * v, depth * 1.15),
                0.82 + k as f32 * 2.4,
                palette[k],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ATLAS_PAINT_UV, GOLD, SurfaceMeshData, Vec3, beds};
    use crate::mesh::atlas_houses::{COTTAGE, STATION};

    #[test]
    fn beds_stay_under_the_sills_and_clear_the_whole_approach() {
        for house in [COTTAGE, STATION] {
            for (width, depth) in [(8., 8.), (8., 6.), (12., 6.)] {
                let sx = ((width * 0.5 - 1.04) / (house.width * 0.5)).min(house.rise * 1.24);
                let sz = (house.depth * sx * 1.35).min(depth - 0.08) / house.depth;
                let mut out = SurfaceMeshData::default();
                beds(
                    &mut out,
                    house,
                    [0., 0.],
                    [sx, house.rise, sz],
                    [1., 1.],
                    GOLD,
                );
                assert!((100..=410).contains(&(out.positions.len() / 4)));
                assert_eq!(out.indices.len() / 6, out.positions.len() / 4);
                assert!(out.uvs.iter().all(|&uv| uv == ATLAS_PAINT_UV));
                assert!(out.normals.iter().all(|&n| Vec3::from(n).is_normalized()));
                let mut sides = [false; 2];
                for &[x, y, z] in &out.positions {
                    assert!((1.0..width * 0.5 - 1.).contains(&x.abs()), "{x}");
                    assert!((0.03..0.83).contains(&y) && (-0.57..0.).contains(&z));
                    if y > 0.6 {
                        sides[usize::from(x > 0.)] = true;
                    }
                }
                assert_eq!(sides, [true; 2]);
            }
        }
    }
}
