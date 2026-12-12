//! Bake soft contact near adjoining parts once in the neutral pose.
//! The live renderer still supplies directional light and cast shadows.

#[path = "shading/relief.rs"]
mod relief;

use bevy::prelude::Vec3;

use crate::mesh::SurfaceMeshData;
use crate::pokemon_appearance;
use crate::regional_species::EYES;
use crate::species_rig::{self, Anatomy};

struct Occluder {
    center: Vec3,
    radius: f32,
    part: usize,
}

/// Evaluate the same painted folds, markings and contact shadows under
/// either pack palette. No nearest-color lookup or resculpt is needed.
pub(crate) fn apply_palette(paint: &[[u8; 3]], palette: [[u8; 3]; 4], colors: &mut [[f32; 4]]) {
    assert_eq!(paint.len(), colors.len(), "one pigment mix per vertex");
    let [white, light, dark, ink] =
        palette.map(|rgb| Vec3::from_array(rgb.map(pokemon_appearance::linear)));
    for (&mix, color) in paint.iter().zip(colors) {
        let [w, l, d] = mix.map(f32::from);
        let rgb = (white * w + light * l + dark * d + ink * (255. - w - l - d)) / 255.;
        *color = rgb.extend(1.).to_array();
    }
}

// Round cumulative coverage so a bright blend never exceeds 255 total.
// Three bytes suffice even for a mix of all four portrait pigments.
fn coverage([white, light, dark, _]: [f32; 4]) -> [u8; 3] {
    debug_assert!(white.min(light).min(dark) >= -0.00001);
    debug_assert!(white + light + dark <= 1.00001);
    let byte = |v: f32| (255. * v).round() as u8;
    let w = byte(white);
    let wl = byte(white + light);
    [w, wl - w, byte(white + light + dark) - wl]
}

pub(super) fn bake(
    mesh: &mut SurfaceMeshData,
    parts: &[Anatomy],
    owners: &[usize],
) -> Vec<[u8; 3]> {
    let mut volumes = Vec::new();
    let mut bounds = Vec::with_capacity(parts.len());
    for (part, surface) in parts.iter().enumerate() {
        let (lo, hi) = species_rig::point_bounds(
            mesh.positions[surface.vertices.clone()]
                .iter()
                .copied()
                .map(Vec3::from_array),
        );
        bounds.push((lo, hi));
        let half = (hi - lo) * 0.5;
        // Ignore thin markings and glints. Use the middle extent for a
        // long limb so the far end cannot shade the entire opposite side.
        let middle = half.element_sum() - half.max_element() - half.min_element();
        let radius = (middle * half.min_element()).sqrt();
        if radius >= 0.083 && owners[surface.vertices.start] < EYES {
            volumes.push(Occluder {
                center: (lo + hi) * 0.5,
                radius,
                part,
            });
        }
    }
    // Skip entire pairs of separated parts before traversing the vertices.
    // Use the same cutoff as the inner loop and retain summation order so
    // switching to a cached alternate palette never changes the result.
    let mut nearby = Vec::with_capacity(volumes.len());
    for (part, surface) in parts.iter().enumerate() {
        if owners[surface.vertices.start] >= EYES {
            continue;
        }
        let (lo, hi) = bounds[part];
        nearby.clear();
        for volume in &volumes {
            let nearest = volume.center.clamp(lo, hi);
            if volume.part != part
                && volume.center.distance_squared(nearest) < 9. * volume.radius * volume.radius
            {
                nearby.push((volume.center, volume.radius));
            }
        }
        let finish = relief::Relief::new(&surface.name, surface.vertices.len());
        for i in surface.vertices.clone() {
            let point = Vec3::from_array(mesh.positions[i]);
            let normal = Vec3::from_array(mesh.normals[i]);
            let mut contact = 0.;
            for &(center, radius) in &nearby {
                let delta = center - point;
                let d2 = delta.length_squared();
                let facing = normal.dot(delta) + 0.23 * radius;
                if facing > 0. && d2 < 9. * radius * radius {
                    let distance = d2.sqrt().max(radius);
                    let reach = (1.5 * radius / distance - 0.5).max(0.);
                    contact += reach * reach * (facing / distance).min(1.);
                }
            }
            let floor = (1. - point.y / 0.14).max(0.);
            let shade = (0.26 * contact + 0.19 * floor * floor).min(0.33);
            finish.paint(&mut mesh.colors[i], normal, shade);
        }
    }
    mesh.colors.iter().copied().map(coverage).collect()
}

#[cfg(test)]
mod tests {
    use super::{apply_palette, coverage};

    #[test]
    fn shadows_and_blends_retain_pigment_identity_even_for_identical_normal_colors() {
        let paint = [[0., 0.75, 0., 1.], [0., 0., 0.75, 1.], [0.2, 0.3, 0.5, 1.]].map(coverage);
        let mut colors = [[0.; 4]; 3];
        apply_palette(&paint, [[255; 3], [62; 3], [62; 3], [0; 3]], &mut colors);
        assert_eq!(colors[0], colors[1]);
        apply_palette(
            &paint,
            [[255; 3], [255, 0, 0], [0, 255, 0], [0; 3]],
            &mut colors,
        );
        assert_eq!(colors[0], [191. / 255., 0., 0., 1.]);
        assert_eq!(colors[1], [0., 191. / 255., 0., 1.]);
        let [red, green, blue, alpha] = colors[2];
        assert!((red - 0.5).abs() < 0.005 && (green - 0.7).abs() < 0.005);
        assert_eq!([blue, alpha], [0.2, 1.]);
    }
}
