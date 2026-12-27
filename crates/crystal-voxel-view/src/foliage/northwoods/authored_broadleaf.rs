//! Original Blender broadleaf woodland trees, fitted to the existing blocked tree
//! plot. The near and distant models share the same vertex pool and root,
//! including color, wind and cutaway. No new map object or collision data.
use bevy::prelude::{Quat, Vec3};
use serde::Deserialize;
use std::sync::OnceLock;

use super::{Canopy, CrownDetail, Tree};
use crate::{
    mesh::SurfaceMeshData,
    model_storage::{self, include_model},
};

#[derive(Deserialize)]
struct Model {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    #[serde(rename = "needles")]
    leafs: Vec<bool>,
    indices: Vec<u32>,
    far_vertices: usize,
    far_indices: Vec<u32>,
}

impl Model {
    fn checked(source: model_storage::Source<'_>) -> Option<Self> {
        let model: Self = model_storage::parse(source).ok()?;
        let n = model.positions.len();
        let valid = model.normals.len() == n
            && model.colors.len() == n
            && model.leafs.len() == n
            && n > 100
            && n < 9000
            && model.far_vertices < n
            && model.far_vertices > 100
            && model.far_vertices < 2750
            && model.indices.len() < 8200 * 3
            && model.indices.len().is_multiple_of(3)
            && model.far_indices.len().is_multiple_of(3)
            && model.far_indices.len() * 100 < model.indices.len() * 52
            && model.positions.iter().flatten().all(|v| v.is_finite())
            && model
                .normals
                .iter()
                .all(|&v| Vec3::from_array(v).is_normalized())
            && model
                .colors
                .iter()
                .flatten()
                .all(|v| (0.0..=1.0).contains(v))
            && model.indices.iter().all(|&i| (i as usize) < n)
            && model
                .far_indices
                .iter()
                .all(|&i| (i as usize) < model.far_vertices);
        valid.then_some(model)
    }
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    tree: &Canopy,
    species: Tree,
) -> Option<CrownDetail> {
    static ASPEN: OnceLock<Option<Model>> = OnceLock::new();
    static MAPLE: OnceLock<Option<Model>> = OnceLock::new();
    static OAK: OnceLock<Option<Model>> = OnceLock::new();
    let model = match species {
        Tree::AtlasAspen => ASPEN.get_or_init(|| {
            Model::checked(include_model!("models/northstar_woodlands/aspen.mesh.json"))
        }),
        Tree::AtlasMaple => MAPLE.get_or_init(|| {
            Model::checked(include_model!("models/northstar_woodlands/maple.mesh.json"))
        }),
        Tree::AtlasOak => OAK.get_or_init(|| {
            Model::checked(include_model!("models/northstar_woodlands/oak.mesh.json"))
        }),
        _ => return None,
    }
    .as_ref()?;
    let first = mesh.positions.len() as u32;
    let root_indices = mesh.indices.len();
    let turn = Quat::from_rotation_y(tree.phase);
    let width = tree.width
        * if species == Tree::AtlasAspen {
            0.84
        } else {
            0.73
        };
    let scale = Vec3::new(width, tree.height, width);
    for i in 0..model.positions.len() {
        let local = Vec3::from_array(model.positions[i]);
        let n = (turn * (Vec3::from_array(model.normals[i]) / scale)).normalize();
        let color = model.colors[i];
        mesh.positions
            .push((tree.root + turn * (local * scale)).to_array());
        mesh.normals.push(n.to_array());
        mesh.colors.push(color);
        mesh.uvs.push([0., 0.]);
    }
    mesh.indices
        .extend(model.indices.iter().map(|&i| first + i));
    Some(CrownDetail::AuthoredLod {
        vertices: first as usize + model.far_vertices,
        root_indices,
        offset: first,
        model_indices: &model.far_indices,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_blender_broadleaf_models_have_shared_lod_and_leaf_paint() {
        for src in [
            include_model!("models/northstar_woodlands/aspen.mesh.json"),
            include_model!("models/northstar_woodlands/maple.mesh.json"),
            include_model!("models/northstar_woodlands/oak.mesh.json"),
        ] {
            let m = Model::checked(src).expect("actual exported mesh");
            assert!(m.indices.len() > 12000 && m.indices.len() < 8200 * 3);
            assert!(m.far_indices.len() < 7600);
            assert!(m.leafs.iter().filter(|&&n| n).count() > m.positions.len() / 2);
            for axis in 0..3 {
                let extrema = |points: &[[f32; 3]]| {
                    points
                        .iter()
                        .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), v| {
                            (a.min(v[axis]), b.max(v[axis]))
                        })
                };
                assert_eq!(
                    extrema(&m.positions),
                    extrema(&m.positions[..m.far_vertices])
                );
            }
        }
    }
}
