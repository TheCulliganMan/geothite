//! Finish the existing post at its planted position. The authored rings
//! retain their silhouette, narrow gaps and original supporting plane.

use bevy::math::Vec3;

use super::SurfaceMeshData;
use super::new_bark::lattice;
use crate::scenery_finish::town_timber_coordinates;

pub(super) fn weather(
    mesh: &mut SurfaceMeshData,
    first: usize,
    root: Vec3,
    unit: f32,
    [x, z]: [i32; 2],
) {
    let age = lattice(x, z);
    let grain = lattice(z, x.wrapping_add(79));
    let damp = 0.26 + 0.13 * grain;
    for i in first..mesh.positions.len() {
        let p = (Vec3::from_array(mesh.positions[i]) - root) / unit;
        let n = Vec3::from_array(mesh.normals[i]);
        let radial = Vec3::new(p.x, 0., p.z).normalize_or_zero();
        // Leave the cut face flat and keep the slope on the cap bevel.
        // Only round light across the upright facets of the shaft.
        if n.dot(radial) > 0.70 && n.y.abs() < 0.52 {
            let edge = Vec3::new(radial.x, n.y, radial.z).normalize();
            mesh.normals[i] = n.lerp(edge, 0.41).normalize().to_array();
        }

        let t = (1. - p.y / damp).clamp(0., 1.);
        let soil = t * t * (3. - 2. * t);
        let shaft = ((1.42 - p.y) / 0.20).clamp(0., 1.);
        let light = 0.945 + 0.096 * age;
        let patina = (age - 0.5) * shaft;
        let gain = Vec3::splat(light)
            + Vec3::new(0.08, 0.012, -0.076) * patina
            - Vec3::new(0.24, 0.19, 0.15) * soil;
        for (channel, g) in mesh.colors[i][..3].iter_mut().zip(gain.to_array()) {
            *channel = (*channel * g).clamp(0., 1.);
        }
        if town_timber_coordinates(mesh.uvs[i]).is_some() {
            // The chart starts a fresh grain sample on each timber. Preserve
            // the vertical coordinate and the source palette at every hour.
            mesh.uvs[i][0] += 3.6 * grain;
        }
    }
}
