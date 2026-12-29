//! Premium original Blender conifers, fitted to the existing blocked tree
//! plot. The near and distant models share the same vertex pool and root,
//! including color, wind and cutaway. No new map object or collision data.
use bevy::prelude::{Quat, Vec3};
use serde::Deserialize;
use std::sync::OnceLock;

use super::{Canopy, CrownDetail, Tree, canopy_light};
use crate::{
    mesh::SurfaceMeshData,
    model_storage::{self, include_model},
};

#[derive(Deserialize)]
struct Model {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    needles: Vec<bool>,
    indices: Vec<u32>,
    far_vertices: usize,
    far_indices: Vec<u32>,
}

impl Model {
    fn checked(source: model_storage::Source<'_>) -> Option<Self> {
        let mut model: Self = model_storage::parse(source).ok()?;
        let n = model.positions.len();
        let valid = model.normals.len() == n
            && model.colors.len() == n
            && model.needles.len() == n
            && n > 100
            && n < 9000
            && model.far_vertices < n
            && model.far_vertices > 100
            && model.far_vertices < 2600
            && model.indices.len() < 8200 * 3
            && model.indices.len().is_multiple_of(3)
            && model.far_indices.len().is_multiple_of(3)
            && model.far_indices.len() * 100 < model.indices.len() * 45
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
        if !valid {
            return None;
        }
        canopy_light::bake(
            &model.positions,
            &model.indices,
            &model.needles,
            &mut model.normals,
            &mut model.colors,
        );
        Some(model)
    }
}

// The native spruce export has nine-vertex trunk rings. Its first
// grounded ring reaches 0.308 model units, too wide for the original
// 0.175-plot root allowance after arbitrary instance rotation. Fit only
// the first three authentic trunk rings, not low woody boughs/needles.
fn basal_spruce_fit(species:Tree,index:usize)->f32 {
    if matches!(species.clear_form(),Tree::Spruce|Tree::AtlasSpruce) {
        if index<18 {return 0.74;}
        if index<27 {return 0.86;}
    }
    1.
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    tree: &Canopy,
    species: Tree,
) -> Option<CrownDetail> {
    static PINE: OnceLock<Option<Model>> = OnceLock::new();
    static SPRUCE: OnceLock<Option<Model>> = OnceLock::new();
    let model = match species {
        Tree::WhitePine | Tree::SnowPine => PINE.get_or_init(|| {
            Model::checked(include_model!(
                "models/northstar_woodlands/white_pine.mesh.json"
            ))
        }),
        Tree::Spruce | Tree::SnowSpruce | Tree::AtlasSpruce | Tree::SnowAtlasSpruce => SPRUCE.get_or_init(|| {
            Model::checked(include_model!(
                "models/northstar_woodlands/spruce.mesh.json"
            ))
        }),
        _ => return None,
    }
    .as_ref()?;
    let first = mesh.positions.len() as u32;
    let root_indices = mesh.indices.len();
    let turn = Quat::from_rotation_y(tree.phase);
    let scale = Vec3::new(tree.width * 0.71, tree.height, tree.width * 0.71);
    let winter = species.is_winter();
    let growth = canopy_light::growth(tree.phase);
    for i in 0..model.positions.len() {
        let local = Vec3::from_array(model.positions[i]);
        let basal = basal_spruce_fit(species, i);
        let fitted = scale * Vec3::new(basal, 1., basal);
        let n = (turn * (Vec3::from_array(model.normals[i]) / fitted)).normalize();
        let mut color = if model.needles[i] {
            canopy_light::leaf(model.colors[i], local.y, growth)
        } else {
            model.colors[i]
        };
        // Accumulation varies by local branch and actual slope. A winter
        // pine retains its green undersides and wood, even in heavy snow.
        if winter && model.needles[i] && n.y > 0.22 {
            let weather = 0.73
                + 0.26
                    * (local.x * 14. + local.z * 9. + local.y * 22. + tree.phase)
                        .sin()
                        .powi(2);
            let frost = ((n.y - 0.22) * 4.5).clamp(0., 1.) * weather;
            for (channel, pale) in color[..3].iter_mut().zip([0.83, 0.92, 1.0]) {
                *channel = *channel * (1. - frost) + pale * frost;
            }
        }
        mesh.positions
            .push((tree.root + turn * (local * fitted)).to_array());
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
    // Side-on projected leaf area is a proxy for native gameplay silhouette:
    // previous flat feather cards had <1.8 at both LODs, becoming stick trees
    // when crossing whorls were seen along the camera's horizon.
    fn lateral_leaf_area(m: &Model, indices: &[u32]) -> f32 {
        indices
            .chunks_exact(3)
            .filter_map(|tri| {
                let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                if !ids.iter().all(|&i| m.needles[i]) {
                    return None;
                }
                let [a, b, c] = ids.map(|i| Vec3::from_array(m.positions[i]));
                let cross = (b - a).cross(c - a).abs();
                Some((cross.x + cross.z) * 0.25)
            })
            .sum()
    }
    #[test]
    fn authored_spruce_ground_ring_is_fitted_without_shrinking_its_crown() {
        let model=Model::checked(include_model!("models/northstar_woodlands/spruce.mesh.json")).unwrap();
        assert!(model.positions[..9].iter().all(|p|p[1]==0.));
        assert!(model.positions[9..18].iter().all(|p|(0.03..0.05).contains(&p[1])));
        assert!(model.positions[18..27].iter().all(|p|(0.11..0.13).contains(&p[1])));
        assert!(model.needles[..27].iter().all(|v|!*v));
        for t in [Tree::Spruce,Tree::SnowSpruce,Tree::AtlasSpruce,Tree::SnowAtlasSpruce] {
            assert!(model.positions[..9].iter().enumerate().all(|(i,p)|p[0].hypot(p[2])*0.71*basal_spruce_fit(t,i)<0.175));
            assert!((27..model.positions.len()).all(|i|basal_spruce_fit(t,i)==1.));
        }
        assert!((0..model.positions.len()).all(|i|basal_spruce_fit(Tree::WhitePine,i)==1.));
    }
    #[test]
    fn foliage_has_real_side_on_volume_in_both_lods() {
        for source in [
            include_model!("models/northstar_woodlands/white_pine.mesh.json"),
            include_model!("models/northstar_woodlands/spruce.mesh.json"),
        ] {
            let m = Model::checked(source).expect("bounded authored asset");
            assert!(lateral_leaf_area(&m, &m.indices) > 3.3);
            assert!(lateral_leaf_area(&m, &m.far_indices) > 2.3);
        }
    }
    #[test]
    fn layered_tuft_models_preserve_the_live_envelope_and_near_budget() {
        for (src, near_triangles, max_far_triangles, max_vertices, bounds, near_area, far_area) in [
            (
                include_model!("models/northstar_woodlands/white_pine.mesh.json"),
                6473,
                2220,
                6100,
                [
                    [-1.2428261, 1.2682854],
                    [0., 1.005],
                    [-1.2660393, 1.4242432],
                ],
                3.50,
                2.35,
            ),
            (
                include_model!("models/northstar_woodlands/spruce.mesh.json"),
                7667,
                2579,
                7200,
                [
                    [-1.4768814, 1.2229844],
                    [0., 1.0147278],
                    [-1.2170061, 1.2420328],
                ],
                4.20,
                2.80,
            ),
        ] {
            let m = Model::checked(src).expect("layered authored asset");
            assert_eq!(m.indices.len() / 3, near_triangles);
            assert!(m.far_indices.len() / 3 <= max_far_triangles);
            assert!(m.positions.len() <= max_vertices);
            for (axis, [low, high]) in bounds.into_iter().enumerate() {
                for vertices in [&m.positions[..], &m.positions[..m.far_vertices]] {
                    let (actual_low, actual_high) = vertices
                        .iter()
                        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                            (lo.min(p[axis]), hi.max(p[axis]))
                        });
                    assert_eq!([actual_low, actual_high], [low, high]);
                }
            }
            assert!(lateral_leaf_area(&m, &m.indices) > near_area);
            assert!(lateral_leaf_area(&m, &m.far_indices) > far_area);
        }
    }
    #[test]
    fn exact_blender_models_have_bounded_indexed_lod_and_actual_needle_paint() {
        for src in [
            include_model!("models/northstar_woodlands/white_pine.mesh.json"),
            include_model!("models/northstar_woodlands/spruce.mesh.json"),
        ] {
            let m = Model::checked(src).expect("actual exported mesh");
            assert!(m.indices.len() > 18000 && m.indices.len() < 8200 * 3);
            assert!(m.far_indices.len() < 8000);
            assert!(m.needles.iter().filter(|&&n| n).count() > m.positions.len() / 2);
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
