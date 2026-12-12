//! Blend the lighting on intersecting rounded forms before skinning.
//! Vertices, weights and volume remain separate across moving joints.

use std::ops::Range;

use bevy::prelude::{Mat3, Vec3};

use crate::mesh::SurfaceMeshData;

pub(super) struct Oval {
    vertices: Range<usize>,
    center: Vec3,
    to_unit: Mat3,
    pigment: usize,
    radius: f32,
    width: f32,
}

impl Oval {
    pub(super) fn new(vertices: Range<usize>, center: Vec3, axes: Mat3, pigment: usize) -> Self {
        let radii = Vec3::new(
            axes.x_axis.length(),
            axes.y_axis.length(),
            axes.z_axis.length(),
        );
        Self {
            vertices,
            center,
            to_unit: axes.inverse(),
            pigment,
            radius: radii.max_element(),
            width: (radii.min_element() * 0.56).min(8.),
        }
    }

    // Project the sample onto the implicit ellipsoid. The gradient is
    // perpendicular to the actual surface even on a tilted, long muzzle.
    fn contribution(&self, p: Vec3, normal: Vec3, width: f32) -> Vec3 {
        let delta = p - self.center;
        if delta.length_squared() >= (self.radius + width).powi(2) {
            return Vec3::ZERO;
        }
        let q = self.to_unit * delta;
        let residual = q.length_squared() - 1.;
        let gradient = self.to_unit.transpose() * q;
        let slope = gradient.length();
        if residual.abs() >= 2. * width * slope {
            return Vec3::ZERO;
        }
        let other = gradient / slope;
        // Retain the crease between opposing faces (toes, folded ears).
        let alignment = ((normal.dot(other) + 0.42) / 0.66).clamp(0., 1.);
        let proximity = 1. - residual.abs() / (2. * width * slope);
        other * (alignment * proximity * proximity * (3. - 2. * proximity))
    }
}

pub(super) fn blend(mesh: &mut SurfaceMeshData, ovals: &[Oval]) {
    let mut nearby = Vec::new();
    for source in ovals {
        nearby.clear();
        for other in ovals {
            let width = source.width.min(other.width);
            if source.vertices.start != other.vertices.start
                && source.pigment == other.pigment
                && source.center.distance_squared(other.center)
                    < (source.radius + other.radius + width).powi(2)
            {
                nearby.push((other, width));
            }
        }
        if nearby.is_empty() {
            continue;
        }
        for i in source.vertices.clone() {
            let n = Vec3::from_array(mesh.normals[i]);
            let p = Vec3::from_array(mesh.positions[i]);
            let mut sum = n;
            for &(other, width) in &nearby {
                sum += other.contribution(p, n, width);
            }
            mesh.normals[i] = sum.normalize_or(n).to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Mat3, Vec3};

    use super::{Oval, blend};
    use crate::mesh::SurfaceMeshData;

    #[test]
    fn matching_curves_share_a_normal_only_at_the_join() {
        let seam = [3., 4., 0.];
        let mut mesh = SurfaceMeshData {
            positions: vec![seam, [-5., 0., 0.], seam],
            normals: vec![[0.6, 0.8, 0.], [-1., 0., 0.], [-0.6, 0.8, 0.]],
            ..Default::default()
        };
        let basis = Mat3::from_diagonal(Vec3::splat(5.));
        let mut parts = [
            Oval::new(0..2, Vec3::ZERO, basis, 1),
            Oval::new(2..3, Vec3::X * 6., basis, 2),
        ];
        let original = mesh.normals.clone();
        blend(&mut mesh, &parts);
        assert_eq!(mesh.normals, original);
        parts[1].pigment = 1;
        blend(&mut mesh, &parts);
        assert_eq!(mesh.normals[1], original[1]);
        for i in [0, 2] {
            assert!(Vec3::from_array(mesh.normals[i]).abs_diff_eq(Vec3::Y, 1e-5));
        }
    }
}
