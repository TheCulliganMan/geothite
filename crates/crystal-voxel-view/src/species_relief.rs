//! Short-range self-shadowing for skinned creatures. Build a field of
//! oriented surface patches once in bind space. A fold occludes its own
//! lining, while two patches on the same convex cheek see no obstruction.
//! The result follows the skin and is independent of camera and palette.

use std::f32::consts::PI;
use std::sync::OnceLock;

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::{Mesh, UVec3, Vec3};

use super::SpeciesRig;

#[derive(Clone, Debug, Default)]
pub(super) struct Relief(OnceLock<Box<[Shade]>>);

#[derive(Clone, Copy, Debug)]
struct Shade {
    bend: [i8; 3],
    shade: u8,
}

#[derive(Clone, Copy, Default)]
struct Patch {
    center: Vec3,
    normal: Vec3,
    area: f32,
}

struct Field {
    low: Vec3,
    scale: f32,
    size: UVec3,
    cells: Vec<Patch>,
}

impl Field {
    fn point(&self, position: [f32; 3]) -> Vec3 {
        let p = (Vec3::from_array(position) - self.low) * self.scale;
        p.clamp(Vec3::ZERO, self.size.as_vec3() - Vec3::splat(5.)) + Vec3::splat(2.)
    }

    fn index(&self, p: UVec3) -> usize {
        ((p.z * self.size.y + p.y) * self.size.x + p.x) as usize
    }

    fn new(rig: &SpeciesRig) -> Self {
        let (low, high) = rig.neutral_bounds;
        let span = high - low;
        // Work in cells. Cap the longest dimension for wings and long
        // swimmers. The padding lets even the nose sample a full kernel.
        let scale = (15. / span.y).min(38. / span.max_element());
        let size = (span * scale).ceil().as_uvec3() + UVec3::splat(5);
        let mut field = Self {
            low,
            scale,
            size,
            cells: vec![Patch::default(); (size.x * size.y * size.z) as usize],
        };
        let mesh = &rig.neutral;
        for face in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|i| field.point(mesh.positions[i as usize]));
            let middle = (a + b + c) / 3.;
            let mut normal = (b - a).cross(c - a) * 0.5;
            // Some two-sided membranes have reversed winding. Use the
            // actual surface orientation when accumulating projected area.
            if normal.dot(Vec3::from_array(mesh.normals[face[0] as usize])) < 0. {
                normal = -normal;
            }
            let area = normal.length();
            let index = field.index(middle.as_uvec3());
            let patch = &mut field.cells[index];
            patch.center += middle * area;
            patch.normal += normal;
            patch.area += area;
        }
        for patch in &mut field.cells {
            if patch.area > 0. {
                patch.center /= patch.area;
                // Opposing faces that occupy the same cell cancel rather
                // than leaving a dark line through a thin wing.
                patch.area = patch.normal.length();
                patch.normal = patch.normal.normalize_or_zero();
            }
        }
        field
    }

    fn sample(&self, position: [f32; 3], normal: [f32; 3]) -> Shade {
        let point = self.point(position);
        let normal = Vec3::from_array(normal);
        let corner = point.as_uvec3() - UVec3::splat(2);
        let mut occlusion = 0.;
        let mut blocked = Vec3::ZERO;
        for z in 0..5 {
            for y in 0..5 {
                let first = self.index(corner + UVec3::new(0, y, z));
                for patch in &self.cells[first..first + 5] {
                    if patch.area == 0. {
                        continue;
                    }
                    let delta = patch.center - point;
                    let distance = delta.length_squared();
                    if distance >= 4. {
                        continue;
                    }
                    // A patch subtends a finite angle. Count the part that
                    // is visible just over a rounded shoulder or feather.
                    let radius = distance.sqrt();
                    let facing = delta.dot(normal) + 0.30 * radius;
                    let back = -delta.dot(patch.normal) + 0.10 * radius;
                    if facing <= 0. || back <= 0. {
                        continue;
                    }
                    // Project a disc onto the receiving hemisphere. Soften
                    // contact at sub-cell distances and fade out before
                    // reaching the edge of the neighbourhood.
                    let falloff = 1. - distance * 0.25;
                    let solid_angle = patch.area / (PI * distance + patch.area);
                    let amount = facing * back * solid_angle * falloff / (distance + 0.04);
                    occlusion += amount;
                    blocked += delta * (amount / (distance + 0.04).sqrt());
                }
            }
        }
        let strength = 1. / (0.30 + occlusion);
        let tangent = normal * blocked.dot(normal) - blocked;
        let bend = tangent * (0.30 * strength);
        Shade {
            bend: bend.to_array().map(|d| (d * 384.).round() as i8),
            shade: (0.63 * occlusion * strength * 255.).round() as u8,
        }
    }
}

impl SpeciesRig {
    fn surface_shading(&self) -> &[Shade] {
        self.relief.0.get_or_init(|| {
            let field = Field::new(self);
            self.neutral
                .positions
                .iter()
                .zip(&self.neutral.normals)
                .map(|(&p, &n)| field.sample(p, n))
                .collect()
        })
    }

    /// Bake contact shading alongside the other immutable rig data during
    /// field lookahead, before an actor needs to appear on screen.
    pub(crate) fn prepare_surface(&self) {
        let _ = self.surface_shading();
    }

    /// Shade a new GPU upload, after palette transfer and before outlines.
    /// The original colors and normals remain available for measurement
    /// and future palette changes.
    pub(super) fn shape_surface(&self, mesh: &mut Mesh) {
        let shades = self.surface_shading();
        if let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
        {
            for (n, shade) in normals.iter_mut().zip(shades.iter()) {
                if shade.bend != [0; 3] {
                    let bend = Vec3::from_array(shade.bend.map(f32::from)) / 384.;
                    *n = (Vec3::from_array(*n) + bend).normalize_or_zero().to_array();
                }
            }
        }
        if let Some(VertexAttributeValues::Float32x4(colors)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            for (color, shade) in colors.iter_mut().zip(shades.iter()) {
                // The palest eye glints and teeth still catch the key light.
                let white = color[0].min(color[1]).min(color[2]).clamp(0., 1.);
                let dim = f32::from(shade.shade) / 255. * (1. - 0.80 * white.powi(4));
                color[0] *= 1. - dim;
                color[1] *= 1. - dim * 0.96;
                color[2] *= 1. - dim * 0.86;
            }
        }
    }
}
