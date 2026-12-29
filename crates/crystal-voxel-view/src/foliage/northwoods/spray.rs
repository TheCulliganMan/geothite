//! Folded clusters of needles and leaves. A closed blade keeps its dark
//! underside and its bright, curled ridge visible from either side of a trail.

use bevy::prelude::Vec3;

use super::winter::{self, Snow};
use crate::mesh::SurfaceMeshData;

pub(super) struct Spray {
    pub(super) width: f32,
    pub(super) depth: f32,
    pub(super) pigment: Vec3,
    pub(super) snow: Option<Snow>,
}

impl Spray {
    pub(super) fn append(&self, mesh: &mut SurfaceMeshData, base: Vec3, tip: Vec3) {
        if self.snow.is_some() {
            return self.fold(mesh, base, tip, winter::SPRAY);
        }
        self.fold(
            mesh,
            base,
            tip,
            &[
                (0., 0., 0.),
                (0.31, -1.02, -0.29),
                (0.48, -0.65, 0.18),
                (0.69, -1.06, -0.26),
                (0.62, -0.42, 0.15),
                (0.91, -0.53, -0.19),
                (0.73, -0.15, 0.04),
                (1., 0.08, 0.),
                (0.67, 0.32, 0.21),
                (0.83, 0.92, -0.36),
                (0.49, 0.62, 0.17),
                (0.43, 1.12, -0.28),
            ],
        );
    }

    /// Short lateral branches need only three terminal points. The leader
    /// above each pair hides most of the shoulder from the field camera.
    pub(super) fn lateral(&self, mesh: &mut SurfaceMeshData, base: Vec3, tip: Vec3) {
        if self.snow.is_some() {
            return self.fold(mesh, base, tip, winter::LATERAL);
        }
        self.fold(
            mesh,
            base,
            tip,
            &[
                (0., 0., 0.),
                (0.45, -1.09, -0.27),
                (0.8, -0.89, -0.21),
                (0.69, -0.24, 0.16),
                (1., 0., 0.),
                (0.68, 0.38, 0.22),
                (0.74, 0.96, -0.31),
                (0.38, 1.02, -0.19),
            ],
        );
    }

    fn fold(&self, mesh: &mut SurfaceMeshData, base: Vec3, tip: Vec3, outline: &[(f32, f32, f32)]) {
        let axis = (tip - base).normalize();
        let side = Vec3::Y.cross(axis).normalize_or(Vec3::X);
        let up = axis.cross(side);
        // Two fans share a folded rim. This keeps a closed underside even
        // when looking into a branch from below. The notches lie on either
        // side of the midrib so their triangles never fold back across it.
        let (lift, width) = if self.snow.is_some() {
            (up * (self.depth * 0.49), self.width * 1.22)
        } else {
            (up * self.depth, self.width)
        };
        let rib = base.lerp(tip, 0.44);
        let pitch = side.x * 0.21 + side.z * 0.16;
        let shadow = self.pigment * Vec3::new(0.43, 0.51, 0.61);
        let first = mesh.positions.len() as u32;
        super::vertex(mesh, rib - lift * 0.71, -up, shadow);
        for &(t, x, y) in outline {
            let p = base.lerp(tip, t) + side * (x * width) + lift * (y + pitch * x);
            let normal = (side * x + up * (0.23 + y) + axis * ((t - 0.44) * 2.)).normalize();
            let mut color = self.pigment * (0.64 + 0.42 * t + y * 0.26);
            if let Some(snow) = self.snow {
                color = snow.paint(color, normal, (y + 0.12) * 1.25);
            }
            super::vertex(mesh, p, normal, color);
        }
        let crest = if let Some(snow) = self.snow {
            snow.paint(self.pigment * 1.12, up, 1.)
        } else {
            self.pigment * 1.16 + Vec3::new(0.035, 0.028, 0.009)
        };
        let last = mesh.positions.len() as u32;
        super::vertex(mesh, rib + lift, up, crest);
        super::caps(mesh, first, last, outline.len() as u32);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec3;

    use super::{Snow, Spray, SurfaceMeshData};

    #[test]
    fn serrated_and_snowy_sprays_keep_all_faces_wound_outward() {
        for snow in [None, Some(Snow::new(0.3))] {
            let spray = Spray {
                width: 0.3,
                depth: 0.24,
                pigment: Vec3::splat(0.21),
                snow,
            };
            for build in [Spray::append, Spray::lateral] {
                for tip in [Vec3::Z, Vec3::Y, Vec3::new(-0.35, -0.85, 0.28)] {
                    let mut mesh = SurfaceMeshData::default();
                    build(&spray, &mut mesh, Vec3::ZERO, tip);
                    for tri in mesh.indices.as_chunks::<3>().0 {
                        let [a, b, c] = tri.map(|i| Vec3::from_array(mesh.positions[i as usize]));
                        let pole = Vec3::from_array(mesh.normals[tri[0] as usize]);
                        assert!((b - a).cross(c - a).dot(pole) > 0.);
                    }
                }
            }
        }
    }
}
