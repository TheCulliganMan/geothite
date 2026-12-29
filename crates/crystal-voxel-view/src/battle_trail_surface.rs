//! Retained, translucent sculptures for the existing attack paths. Each has
//! the same unit envelope and +Y leading edge. The formation controls all
//! motion, spacing, anisotropic stretch, timing and source visibility.

use std::f32::consts::TAU;

use bevy::prelude::{Mesh, Vec3};

use crate::battle_view::triangle;
use crate::mesh::SurfaceMeshData;

#[derive(Clone, Copy)]
struct Vertex {
    point: Vec3,
    color: [f32; 4],
}

fn face(mesh: &mut SurfaceMeshData, a: Vertex, b: Vertex, c: Vertex) {
    let first = mesh.colors.len();
    triangle(mesh, a.point, b.point, c.point, a.color);
    if first < mesh.colors.len() {
        mesh.colors[first + 1] = b.color;
        mesh.colors[first + 2] = c.color;
    }
}

// Each station specifies height, centreline, two radii, radiance and opacity.
// Keep these profiles closed so reflected camera angles see the same volume.
fn sweep(
    mesh: &mut SurfaceMeshData,
    sides: usize,
    profile: &[[f32; 6]],
    section: impl Fn(f32, f32) -> (f32, f32, f32),
) {
    let vertex = |[y, x, width, depth, light, alpha]: [f32; 6], index: usize| {
        let angle = TAU * (index % sides) as f32 / sides as f32;
        let (u, v, gain) = section(angle, y);
        let level = light * gain;
        Vertex {
            point: Vec3::new(x + width * u, y, depth * v),
            color: [level, level, level, alpha],
        }
    };
    for pair in profile.windows(2) {
        for i in 0..sides {
            let a = vertex(pair[0], i);
            let b = vertex(pair[1], i);
            let c = vertex(pair[0], i + 1);
            let d = vertex(pair[1], i + 1);
            face(mesh, a, b, c);
            face(mesh, b, d, c);
        }
    }
}

fn polished(angle: f32, _: f32) -> (f32, f32, f32) {
    let (z, x) = angle.sin_cos();
    (x, z, 0.72 + 0.48 * (angle - 1.72).cos().max(0.) + 0.21 * x.abs())
}

pub(in crate::battle_view) fn mesh(element: &str) -> Mesh {
    let mut mesh = SurfaceMeshData::default();
    match element {
        "WATER" => sweep(&mut mesh, 12, &[
            [-1., -0.24, 0., 0., 0.8, 0.02],
            [-0.28, 0.04, 0.39, 0.37, 1.4, 0.36],
            [0.21, 0., 0.84, 0.84, 0.76, 0.54],
            [0.53, -0.02, 0.96, 0.94, 1.17, 0.76],
            [0.84, -0.04, 0.64, 0.64, 1.65, 0.87],
            [1., -0.06, 0., 0., 2.1, 0.93],
        ], polished),
        "GRASS" => {
            // Curved blade, folded along its midrib. The vein catches
            // different facets as a formation rolls about its tangent.
            sweep(&mut mesh, 8, &[
                [-1., -0.28, 0., 0., 0.78, 0.16],
                [-0.51, -0.08, 0.48, 0.11, 0.57, 0.87],
                [0.13, 0.04, 0.97, 0.16, 0.94, 1.],
                [0.67, 0.17, 0.57, 0.10, 1.22, 0.98],
                [1., 0.42, 0., 0., 1.62, 0.69],
            ], |a, y| {
                let (s, c) = a.sin_cos();
                let (sin, cos) = (y * 0.82).sin_cos();
                (c * cos - 0.18 * s * sin, s + 1.7 * c * sin + 0.86 * c.abs(),
                    0.84 + 0.72 * s.powi(12))
            });
        }
        "FIRE" => sweep(&mut mesh, 9, &[
            [-1., -0.59, 0., 0., 0.35, 0.03],
            [-0.54, 0.11, 0.28, 0.21, 0.61, 0.29],
            [-0.08, -0.19, 0.54, 0.59, 1.07, 0.56],
            [0.37, 0.02, 0.91, 0.94, 1.66, 0.88],
            [0.75, 0.08, 0.64, 0.69, 2.55, 0.96],
            [1., 0.11, 0., 0., 3.81, 0.83],
        ], |a, y| {
            let (s, c) = (a + 1.1 * y).sin_cos();
            let flicker = 0.83 + 0.17 * (3. * a).cos();
            (c * flicker, s * flicker, 0.8 + 0.34 * s.abs())
        }),
        "ELECTRIC" => sweep(&mut mesh, 4, &[
            [-1., -0.66, 0., 0., 0.49, 0.08],
            [-0.12, 0.49, 0.44, 0.41, 1.24, 0.92],
            [0.03, -0.48, 0.49, 0.52, 1.65, 0.96],
            [0.71, 0.42, 0.57, 0.43, 1.93, 1.],
            [1., 0.76, 0., 0., 2.8, 1.],
        ], polished),
        "ICE" => sweep(&mut mesh, 6, &[
            [-1., 0., 0., 0., 0.53, 0.11],
            [-0.36, -0.07, 0.69, 0.64, 0.64, 0.59],
            [0.64, 0., 0.87, 0.93, 1.32, 0.89],
            [0.81, 0.05, 0.62, 0.60, 0.72, 0.95],
            [1., 0.08, 0., 0., 1.9, 1.],
        ], |a, _| (a.cos(), a.sin(), 0.92 + 0.38 * (a * 3.).cos())),
        "PSYCHIC" => sweep(&mut mesh, 12, &[
            [-1., 0., 0., 0., 0.47, 0.05],
            [-0.13, -0.13, 0.65, 0.65, 0.78, 0.56],
            [0.31, 0., 0.95, 0.91, 1.51, 0.79],
            [0.66, 0.09, 0.58, 0.61, 0.79, 0.7],
            [1., 0., 0., 0., 1.92, 0.99],
        ], |a, y| {
            let (s, c) = (a + 0.86 * y).sin_cos();
            let r = 0.74 + 0.26 * (3. * a).cos();
            (r * c, r * s, r * 1.25)
        }),
        "POISON" => sweep(&mut mesh, 10, &[
            [-1., -0.22, 0., 0., 0.42, 0.09],
            [-0.54, -0.17, 0.48, 0.46, 0.88, 0.53],
            [-0.28, -0.09, 0.32, 0.28, 1.6, 0.63],
            [0.23, 0., 0.97, 0.89, 0.81, 0.68],
            [0.70, 0.07, 0.75, 0.76, 1.46, 0.84],
            [1., 0.11, 0., 0., 2.5, 0.98],
        ], polished),
        "FAIRY" => sweep(&mut mesh, 8, &[
            [-1., 0., 0., 0., 0.9, 0.13],
            [-0.16, 0., 0.33, 0.33, 1.09, 0.73],
            [0.13, 0., 1., 1., 1.68, 0.98],
            [0.38, 0., 0.38, 0.38, 1.16, 0.85],
            [1., 0., 0., 0., 2.1, 0.68],
        ], |a, _| {
            let r = 0.67 + 0.33 * (4. * a).cos();
            (a.cos() * r, a.sin() * r, 1.18 - 0.42 * r)
        }),
        _ => sweep(&mut mesh, 4, &[
            [-1., 0., 0., 0., 1.4, 0.04],
            [0.35, 0., 1., 1., 0.86, 0.86],
            [1., 0., 0., 0., 1.4, 0.94],
        ], polished),
    }
    mesh.into_mesh()
}
