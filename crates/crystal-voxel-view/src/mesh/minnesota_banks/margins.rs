//! Small shoreline groups in a single water square. The local axes point
//! along the bank and out toward open water. A full axis spans one cell.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use crate::mesh::{self, SurfaceMeshData};
use crate::minnesota::habitat::Habitat;

type Paint = [f32; 4];
const GREEN: Paint = [0.026, 0.166, 0.061, 1.];
const LIME: Paint = [0.288, 0.532, 0.119, 1.];

// Connect matching hexagonal rings, keeping each face independently lit.
// The lower edge is under water or buried in the next course.
pub(super) fn course(
    mesh: &mut SurfaceMeshData,
    low: [Vec3; 6],
    high: [Vec3; 6],
    base: Paint,
    top: Paint,
) {
    for i in 0..6 {
        let j = (i + 1) % 6;
        let side = [low[i], high[i], high[j], low[j]];
        let n = (side[1] - side[0]).cross(side[2] - side[0]).normalize();
        mesh::append_quad_colors(
            mesh,
            side.map(|p| p.to_array()),
            n.to_array(),
            [[0.; 2]; 4],
            [base, top, top, base],
        );
    }
}

pub(super) fn cap(mesh: &mut SurfaceMeshData, ring: [Vec3; 6], color: Paint) {
    for face in [[0, 5, 4, 3], [0, 3, 2, 1]] {
        mesh::append_solid_quad(
            mesh,
            face.map(|i| ring[i].to_array()),
            Vec3::Y.to_array(),
            color,
        );
    }
}

/// Low, water-polished stones between banks of taller plants. Their dark
/// wet faces reach below the surface and the exposed tops catch the light.
pub(super) fn shingle(
    mesh: &mut SurfaceMeshData,
    center: Vec3,
    along: Vec3,
    out: Vec3,
    variation: f32,
    area: Habitat,
    winter: bool,
) {
    let wet = [0.032, 0.049, 0.061, 1.];
    let stone = match area {
        Habitat::Superior | Habitat::Granite => [0.18, 0.23, 0.25, 1.],
        Habitat::Iron => [0.33, 0.112, 0.07, 1.],
        _ => [0.32, 0.26, 0.17, 1.],
    };
    let up = Vec3::Y * along.length();
    for (i, (x, z, radius)) in [
        (-0.122, -0.245, 0.355),
        (0.273, -0.108, 0.214),
        (-0.078, 0.108, 0.139),
    ]
    .into_iter()
    .enumerate()
    {
        let seed = (variation + i as f32 * 0.41).fract();
        let lift = radius * (0.42 + seed * 0.32);
        let axis = center + along * x + out * (z + seed * 0.096);
        let ring = |scale: f32, height: f32| {
            std::array::from_fn(|side| {
                let (s, c) = (seed * 1.3 + TAU * side as f32 / 6.).sin_cos();
                axis + (along * c + out * (s * 0.62)) * (scale * radius) + up * height
            })
        };
        let foot = ring(1., -0.06);
        let rim = ring(0.92, lift * 0.37);
        let top = ring(0.69, lift);
        let dry = if winter {
            [0.76, 0.89, 0.94, 1.]
        } else {
            let light = 0.77 + seed * 0.68;
            [stone[0] * light, stone[1] * light, stone[2] * light, 1.]
        };
        course(mesh, foot, rim, wet, wet);
        course(mesh, rim, top, wet, dry);
        cap(mesh, top, dry);
    }
}

/// Fractured basalt, red ironstone or pale granite. Chips follow the
/// adjacent larger column, with a narrow band of lighter exposed mineral.
pub(super) fn outcrop(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    along: Vec3,
    out: Vec3,
    variation: f32,
    area: Habitat,
    winter: bool,
) {
    let (stone, seam, dry) = match area {
        Habitat::Iron => (
            [0.279, 0.082, 0.037, 1.],
            [0.786, 0.408, 0.193, 1.],
            [0.539, 0.232, 0.112, 1.],
        ),
        Habitat::Granite => (
            [0.267, 0.199, 0.216, 1.],
            [0.793, 0.692, 0.636, 1.],
            [0.549, 0.446, 0.424, 1.],
        ),
        _ => (
            [0.067, 0.113, 0.155, 1.],
            [0.253, 0.358, 0.414, 1.],
            [0.204, 0.245, 0.302, 1.],
        ),
    };
    let up = Vec3::Y * along.length();
    let turn = variation * 0.46;
    for (x, z, radius, height) in [
        (-0.117, -0.015, 0.236, 0.294 + variation * 0.197),
        (0.179, 0.046, 0.165, 0.186 + variation * 0.077),
        (0.042, 0.161, 0.109, 0.103),
    ] {
        let center = root + along * x + out * z;
        let ring = |y: f32, scale: f32| {
            std::array::from_fn(|i| {
                let (s, c) = (turn + TAU * i as f32 / 6.).sin_cos();
                center + (along * c + out * (s * 0.72)) * (radius * scale) + up * y
            })
        };
        let foot = ring(-0.068, 1.);
        let shoulder = ring(height * 0.72, 0.96);
        let lip = ring(height * 0.82, 0.94);
        let top = ring(height, 0.81);
        let crown = if winter {
            [0.774, 0.896, 0.973, 1.]
        } else {
            dry
        };
        course(mesh, foot, shoulder, [0.039, 0.049, 0.063, 1.], stone);
        course(mesh, shoulder, lip, stone, seam);
        course(mesh, lip, top, stone, crown);
        cap(mesh, top, crown);
    }
}

fn fan(mesh: &mut SurfaceMeshData, root: Vec3, along: Vec3, out: Vec3, variation: f32) {
    let up = Vec3::Y * along.length();
    for i in 0..8 {
        let side = (i as f32 - 3.5) * 0.105;
        let height = (variation + i as f32 * 0.373).fract();
        let base = root + along * (side * 0.24) + out * (height - 0.5) * 0.175;
        let tip = base + up * (0.448 + 0.243 * height) + along * (side * 0.77);
        super::leaf(mesh, base, tip, (along + out * side) * 0.042, GREEN, LIME);
    }
}

pub(super) fn cattails(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    along: Vec3,
    out: Vec3,
    variation: f32,
) {
    const RUSSET: Paint = [0.275, 0.076, 0.012, 1.];
    const GOLD: Paint = [0.93, 0.548, 0.152, 1.];
    fan(mesh, root, along, out, variation);
    let up = Vec3::Y * along.length();
    for offset in [-0.161, 0.105] {
        let foot = root + along * (offset * 0.54);
        let head = root + along * offset + up * (0.652 + variation * 0.134 + offset * 0.49);
        for side in [along, out] {
            super::leaf(mesh, foot, head + up * 0.110, side * 0.024, GREEN, LIME);
        }
        let ring = |lift: f32| {
            std::array::from_fn(|i| {
                let (s, c) = (TAU * i as f32 / 6.).sin_cos();
                head + up * lift + (along * c + out * s) * 0.061
            })
        };
        let tip = ring(0.229);
        course(mesh, ring(0.), tip, RUSSET, [0.467, 0.173, 0.041, 1.]);
        cap(mesh, tip, GOLD);
    }
}

/// Continuous curved petal ribbons. The apex has a tapered end, the fall
/// curls down, and the upper standard cups inward. Both sides are lit; the
/// narrow yellow native vein does not paint the entire broad blade gold.
fn iris_ribbon(
    mesh: &mut SurfaceMeshData,
    heart: Vec3,
    axis: Vec3,
    width: Vec3,
    up: Vec3,
    rows: &[[f32; 3]; 4],
    inks: [Paint; 4],
) {
    let ring = |i: usize| {
        let [r, h, w] = rows[i];
        let c = heart + axis * r + up * h;
        [c - width * w, c + width * w]
    };
    for i in 0..3 {
        let a = ring(i);
        let b = ring(i + 1);
        let p = [a[0], b[0], b[1], a[1]];
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
        mesh::append_quad_colors(
            mesh,
            p.map(|v| v.to_array()),
            n.to_array(),
            [[0.; 2]; 4],
            [inks[i], inks[i + 1], inks[i + 1], inks[i]],
        );
        mesh::append_quad_colors(
            mesh,
            [p[0], p[3], p[2], p[1]].map(|v| v.to_array()),
            (-n).to_array(),
            [[0.; 2]; 4],
            [inks[i], inks[i], inks[i + 1], inks[i + 1]],
        );
    }
}

pub(super) fn blue_flags(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    along: Vec3,
    out: Vec3,
    variation: f32,
) {
    const GOLD: Paint = [0.89, 0.60, 0.078, 1.];
    const CREAM: Paint = [0.83, 0.72, 0.45, 1.];
    const VEIN: Paint = [0.31, 0.18, 0.46, 1.];
    const VIOLET: Paint = [0.16, 0.095, 0.42, 1.];
    const INDIGO: Paint = [0.205, 0.17, 0.63, 1.];
    const LILAC: Paint = [0.59, 0.46, 0.85, 1.];
    fan(mesh, root, along, out, variation);
    let up = Vec3::Y * along.length();
    for offset in [-0.152, 0.135] {
        let base = root + along * (offset * 0.56);
        let heart = root + along * offset + up * (0.612 + variation * 0.103 - offset * 0.359);
        for side in [along, out] {
            super::leaf(mesh, base, heart + up * 0.025, side * 0.023, GREEN, LIME);
        }
        for i in 0..3 {
            let (s, c) = (TAU * (variation + i as f32 / 3.)).sin_cos();
            let axis = along * c + out * s;
            let width = Vec3::Y.cross(axis);
            // Three drooping violet falls with narrow cream throat and
            // rounded violet edge, not large rectangular purple panels.
            iris_ribbon(
                mesh,
                heart,
                axis,
                width,
                up,
                &[
                    [0.004, 0.004, 0.012],
                    [0.065, 0.026, 0.043],
                    [0.137, 0.006, 0.056],
                    [0.194, -0.056, 0.008],
                ],
                [VEIN, INDIGO, LILAC, VIOLET],
            );
            iris_ribbon(
                mesh,
                heart + up * 0.004,
                axis,
                width,
                up,
                &[
                    [0.006, 0.006, 0.006],
                    [0.037, 0.023, 0.013],
                    [0.071, 0.026, 0.011],
                    [0.109, 0.014, 0.002],
                ],
                [VEIN, GOLD, CREAM, INDIGO],
            );
            // Three narrow upright standards. Preserve maximum height and
            // original flower origin, curling their tips toward the stem.
            iris_ribbon(
                mesh,
                heart,
                -axis,
                width,
                up,
                &[
                    [0.002, 0.005, 0.011],
                    [0.024, 0.063, 0.035],
                    [0.035, 0.133, 0.043],
                    [0.011, 0.178, 0.007],
                ],
                [VIOLET, INDIGO, LILAC, INDIGO],
            );
        }
    }
}
