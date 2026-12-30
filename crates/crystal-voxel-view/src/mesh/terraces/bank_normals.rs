//! Soften the diagonal across two pieces of the same sloping bank.
//! The terrain pass fits height per face, so adjacent face corners
//! often agree in position but use different copies of the normal.

use std::collections::HashMap;

use bevy::math::Vec3;

use crate::mesh::SurfaceMeshData;

#[derive(Default)]
pub(super) struct BankNormals {
    sums: HashMap<[i32; 3], Vec3>,
    corners: Vec<(usize, [i32; 3])>,
}

impl BankNormals {
    pub(super) fn add(&mut self, mesh: &SurfaceMeshData, i: usize, normal: Vec3) {
        // Only the original tops of soil, trail and bank drawings.
        // Keep vertical returns, original creases and rigid objects.
        let [u, v] = mesh.uvs[i];
        if !(65_000.0..69_000.0).contains(&u)
            || !matches!((-v / 10_000.).round() as i32, 6 | 9..=11)
            || mesh.normals[i][1] < 0.99
            || normal.y < 0.15
        {
            return;
        }
        // Include the fitted height to separate both sides of a drop.
        let key = mesh.positions[i].map(|v| (v * 1024.).round() as i32);
        *self.sums.entry(key).or_default() += normal;
        self.corners.push((i, key));
    }

    pub(super) fn finish(self, mesh: &mut SurfaceMeshData) {
        for (i, key) in self.corners {
            let n = Vec3::from_array(mesh.normals[i]);
            let joined = self.sums[&key].normalize();
            // Leave sharp returns where the bank doubles back on itself.
            let blend = ((n.dot(joined) - 0.36) * 2.).clamp(0., 1.);
            mesh.normals[i] = n.lerp(joined, blend).normalize().to_array();
        }
    }
}
