//! The outline is a thin, inside-out sleeve of the original sculpture.
//! It shares the skin, palette upload and draw call. Physical dimensions,
//! footing, emitter roots and gameplay always refer to the unshelled figure.

use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::{Mesh, Vec3};

use crate::species_rig::SpeciesRig;

const NO_INK: u32 = u32::MAX;

impl SpeciesRig {
    /// Finish a newly painted GPU mesh before the renderer takes its buffers.
    pub(crate) fn upload_skin(&self, mesh: &mut Mesh) {
        if crate::is_regional_species(self.species.name()) {
            self.shape_surface(mesh);
        }
        let mut bones = self.joint_indices.clone();
        let mut weights = self.joint_weights.clone();
        self.outline(mesh, &mut bones, &mut weights);
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(bones),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
    }

    fn outline(
        &self,
        mesh: &mut Mesh,
        bones: &mut Vec<[u16; 4]>,
        weights: &mut Vec<[f32; 4]>,
    ) {
        let source = &self.neutral;
        let size = source.positions.len();
        let Some(studio) = &self.studio else { return };
        let mut reverse = vec![NO_INK; size];
        let mut painted = Vec::with_capacity(size);
        for (i, &width) in studio.ink_widths.iter().enumerate() {
            if width == 0 {
                continue;
            }
            let distance = f32::from(width) * 0.000001;
            reverse[i] = (size + painted.len()) as u32;
            painted.push((i, Vec3::from_array(source.normals[i]) * distance));
        }
        if painted.is_empty() {
            return;
        }
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        else {
            return;
        };
        positions.reserve(painted.len());
        bones.reserve(painted.len());
        weights.reserve(painted.len());
        for &(i, offset) in &painted {
            let point = Vec3::from_array(source.positions[i]);
            positions.push((point + offset).to_array());
            bones.push(self.joint_indices[i]);
            weights.push(self.joint_weights[i]);
        }
        if let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
        {
            normals.extend(painted.iter().map(|&(i, _)| source.normals[i].map(|x| -x)));
        }
        if let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        {
            let matte = if studio.spray.is_some() {
                [0., 0.015]
            } else {
                [0.0625, 0.75]
            };
            uvs.resize(size + painted.len(), matte);
        }
        if let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            colors.resize(size + painted.len(), [0.022, 0.011, 0.036, 1.]);
        }
        if let Some(Indices::U32(indices)) = mesh.indices_mut() {
            let end = indices.len();
            indices.reserve(end);
            for i in (0..end).step_by(3) {
                let [a, b, c] = [0, 1, 2].map(|j| reverse[indices[i + j] as usize]);
                if a != NO_INK && b != NO_INK && c != NO_INK {
                    indices.extend([c, b, a]);
                }
            }
        }
    }
}
