//! Shared canoe paint, hand-carved paddle and water effects.
mod hull;
mod water;

use bevy::prelude::Vec3;

use crate::bicycle::{self, PaddleStroke};
use crate::mesh::SurfaceMeshData;

pub(super) use hull::hull;
pub(super) use water::{eddy, wake};

type Paint = [f32; 4];

const RUBY: Paint = [0.77, 0.029, 0.023, 1.];
const OXBLOOD: Paint = [0.28, 0.012, 0.018, 1.];
const ASH: Paint = [0.91, 0.565, 0.244, 1.];
const CEDAR: Paint = [0.48, 0.192, 0.056, 1.];
const WALNUT: Paint = [0.133, 0.039, 0.021, 1.];
const CREAM: Paint = [1., 0.869, 0.556, 1.];
const BRASS: Paint = [1., 0.534, 0.106, 1.];
const INK: Paint = [0.018, 0.047, 0.104, 1.];

fn triangle(mesh: &mut SurfaceMeshData, [a, b, c]: [Vec3; 3], paint: Paint) {
    let normal = (b - a).cross(c - a).normalize();
    let base = mesh.positions.len() as u32;
    for vertex in [a, b, c] {
        mesh.positions.push(vertex.to_array());
        mesh.normals.push(normal.to_array());
        mesh.uvs.push([0., 0.]);
        mesh.colors.push(paint);
    }
    mesh.indices.extend([base, base + 1, base + 2]);
}

fn quad(mesh: &mut SurfaceMeshData, [a, b, c, d]: [Vec3; 4], paint: Paint) {
    let normal = (c - a).cross(d - b).normalize();
    let base = mesh.positions.len() as u32;
    for vertex in [a, b, c, d] {
        mesh.positions.push(vertex.to_array());
        mesh.normals.push(normal.to_array());
        mesh.uvs.push([0., 0.]);
        mesh.colors.push(paint);
    }
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub(super) fn paddle() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    bicycle::tube(&mut mesh, Vec3::NEG_X * 0.048, Vec3::X * 0.048, 0.019, WALNUT);
    for side in [-1., 1.] {
        let end = Vec3::X * side;
        bicycle::tube(&mut mesh, end * 0.044, end * 0.0485, 0.0194, BRASS);
        bicycle::tube(&mut mesh, end * 0.048, end * 0.054, 0.0165, CEDAR);
    }
    let mut shaft = |top, bottom, radius, paint| {
        bicycle::tube(&mut mesh, Vec3::NEG_Y * top, Vec3::NEG_Y * bottom, radius, paint);
    };
    shaft(0., 0.644, 0.0135, ASH);
    shaft(0.013, 0.043, 0.015, WALNUT);
    shaft(0.042, 0.05, 0.0145, BRASS);
    shaft(0.585, 0.637, 0.0145, WALNUT);
    shaft(0.598, 0.609, 0.015, BRASS);
    // A ridged centre spine, laminated shoulders and a rounded, thin
    // beavertail. Paint wraps around the blade at the waterline.
    let rings = [
        (0.62, 0.014, 0.014),
        (0.655, 0.024, 0.016),
        (0.695, 0.047, 0.015),
        (0.75, 0.067, 0.013),
        (0.79, 0.076, 0.012),
        (0.80, 0.078, 0.012),
        (0.839, 0.084, 0.011),
        (0.849, 0.085, 0.011),
        (0.882, 0.085, 0.010),
        (0.916, 0.080, 0.009),
        (0.94, 0.062, 0.008),
        (0.954, 0.037, 0.006),
        (PaddleStroke::LENGTH, 0.009, 0.003),
    ];
    for (i, span) in rings.windows(2).enumerate() {
        let colors = match i {
            4 | 6 => [CREAM; 3],
            5 => [RUBY; 3],
            11 => [WALNUT; 3],
            _ => [CEDAR, ASH, WALNUT],
        };
        for face in [-1., 1.] {
            for side in [-1., 1.] {
                let edge = |(depth, w, h): (f32, f32, f32)| {
                    [(0., 1.), (0.18, 0.82), (0.87, 0.36), (1., 0.)]
                        .map(|(x, z)| Vec3::new(w * x * side, -depth, h * z * face))
                };
                let (a, b) = (edge(span[0]), edge(span[1]));
                for (j, paint) in colors.into_iter().enumerate() {
                    let mut corners = [a[j], b[j], b[j + 1], a[j + 1]];
                    if side != face {
                        corners.reverse();
                    }
                    quad(&mut mesh, corners, paint);
                }
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec3;

    #[test]
    fn canoe_meshes_have_finite_outward_faces_and_a_waterline() {
        let hull = super::hull();
        assert!(hull.positions.iter().any(|p| p[1] < 0.));
        assert!(hull.positions.iter().any(|p| p[1] > 0.4));
        let wake = super::wake();
        assert!(wake.normals.iter().all(|n| n[1] > 0.99));
        for mesh in [hull, wake, super::eddy(), super::paddle()] {
            for triangle in mesh.indices.chunks_exact(3) {
                let point = |i: usize| Vec3::from_array(mesh.positions[triangle[i] as usize]);
                let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
                let cross = (point(1) - point(0)).cross(point(2) - point(0));
                assert!(cross.dot(normal) > 0., "degenerate or inverted canoe face");
            }
        }
    }
}
