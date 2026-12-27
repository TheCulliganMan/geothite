//! Bare southern hardwoods in winter: distinct pale forked birch and broad
//! oak silhouettes. Branches occupy the original tree plot only; the open
//! crowns never introduce collision or change a native tree interaction.
use super::{Canopy, branch, radial};
use crate::mesh::SurfaceMeshData;
use bevy::prelude::Vec3;
use std::f32::consts::TAU;

fn frosted(mesh: &mut SurfaceMeshData, a: Vec3, b: Vec3, radius: f32, bark: Vec3) {
    let first = mesh.positions.len();
    branch(mesh, a, b, radius, bark);
    let frost = Vec3::new(0.83, 0.92, 1.);
    // Only upper branch facets bear snow, not entire stems or dangling twigs.
    for i in first..mesh.positions.len() {
        let amount = (mesh.normals[i][1] - 0.20).max(0.) * 0.93;
        let c = &mut mesh.colors[i];
        let rgb = Vec3::new(c[0], c[1], c[2]).lerp(frost, amount.min(0.76));
        c[0] = rgb.x;
        c[1] = rgb.y;
        c[2] = rgb.z;
    }
}

impl Canopy {
    pub(super) fn winter_hardwood(&self, mesh: &mut SurfaceMeshData, spacing: f32, birch: bool) {
        let bark = if birch {
            Vec3::new(0.69, 0.65, 0.57)
        } else {
            Vec3::new(0.30, 0.22, 0.17)
        };
        let root = self.root;
        let h = self.height;
        let w = self.width;
        if birch {
            self.birch_trunk(mesh, spacing);
        } else {
            branch(mesh, root, root + Vec3::Y * h * 0.69, spacing * 0.106, bark);
        }
        // The lowest limbs are shorter; adult crown spreads unevenly and
        // forks into upward twigs, rather than a spokes-and-cones silhouette.
        for i in 0..9 {
            let a = self.phase + i as f32 * TAU * 0.381966;
            let tier = (i as f32) / 8.;
            let sweep = radial(a);
            let spread = (0.88 + 0.12 * (a * 3.).sin()) * if birch { 0.61 } else { 0.79 };
            let at = root + Vec3::Y * h * (0.36 + 0.32 * tier);
            let elbow =
                at + sweep * w * spread * 0.49 + Vec3::Y * h * (0.11 + 0.04 * (a * 2.).cos());
            let tip = at + sweep * w * spread + Vec3::Y * h * (0.23 - 0.055 * tier);
            let r = spacing * (0.042 - 0.019 * tier);
            frosted(mesh, at, elbow, r, bark);
            frosted(mesh, elbow, tip, r * 0.67, bark);
            for (dir, sz) in [(-1., 0.92), (1., 1.0)] {
                let twig_start = elbow.lerp(tip, 0.29 + 0.12 * dir);
                let twig = twig_start
                    + radial(a + dir * 0.66) * w * 0.28 * sz
                    + Vec3::Y * h * (0.13 + 0.021 * dir);
                frosted(mesh, twig_start, twig, r * 0.34, bark);
                let fork = twig + radial(a + dir * 1.10) * w * 0.12 + Vec3::Y * h * 0.06;
                frosted(mesh, twig, fork, r * 0.16, bark);
            }
        }
        // Irregular, two-leader top. Birch trunks taper to pale paper bark.
        let upper = root + Vec3::Y * h * 0.64;
        let crown = root + Vec3::Y * h * 0.98 + radial(self.phase + 0.6) * w * 0.23;
        frosted(mesh, upper, crown, spacing * 0.031, bark);
        frosted(
            mesh,
            upper + Vec3::Y * h * 0.07,
            root + Vec3::Y * h * 0.92 + radial(self.phase + 2.7) * w * 0.31,
            spacing * 0.023,
            bark,
        );
    }
}
