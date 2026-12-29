//! Original Blender broadleaf woodland trees, fitted to the existing blocked tree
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
    #[serde(rename = "needles")]
    leafs: Vec<bool>,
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
        if !valid {
            return None;
        }
        canopy_light::bake(
            &model.positions,
            &model.indices,
            &model.leafs,
            &mut model.normals,
            &mut model.colors,
        );
        Some(model)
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
    static ELM: OnceLock<Option<Model>> = OnceLock::new();
    static WILLOW: OnceLock<Option<Model>> = OnceLock::new();
    let model = match species {
        Tree::AtlasAspen => ASPEN.get_or_init(|| {
            Model::checked(include_model!("models/northstar_woodlands/aspen.mesh.json"))
        }),
        Tree::AtlasMaple => MAPLE.get_or_init(|| {
            Model::checked(include_model!("models/northstar_woodlands/maple.mesh.json"))
        }),
        Tree::Willow => WILLOW.get_or_init(|| {
            Model::checked(include_model!("models/northstar_woodlands/willow.mesh.json"))
        }),
        Tree::AtlasElm => ELM.get_or_init(|| {
            Model::checked(include_model!("models/northstar_woodlands/elm.mesh.json"))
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
    let growth = canopy_light::growth(tree.phase);
    for i in 0..model.positions.len() {
        let local = Vec3::from_array(model.positions[i]);
        let n = (turn * (Vec3::from_array(model.normals[i]) / scale)).normalize();
        let color = if model.leafs[i] {
            canopy_light::leaf(model.colors[i], local.y, growth)
        } else {
            model.colors[i]
        };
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
    // Far LOD used to inherit nearly horizontal, narrow leaf facets.
    // Keep enough real vertical foliage area for the game camera while
    // preserving original authored bounds and the distant triangle budget.
    fn leaf_area_from_side(model: &Model, indices: &[u32]) -> f32 {
        indices
            .chunks_exact(3)
            .filter_map(|tri| {
                let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                if !ids.iter().all(|&i| model.leafs[i]) {
                    return None;
                }
                let [a, b, c] = ids.map(|i| Vec3::from_array(model.positions[i]));
                let cross = (b - a).cross(c - a).abs();
                Some((cross.x + cross.z) * 0.25)
            })
            .sum()
    }
    #[test]
    fn native_broadleaf_far_keeps_crown_volume_and_reviewed_footprint() {
        for (source, bounds, near_triangles, far_triangles) in [
            (
                include_model!("models/northstar_woodlands/aspen.mesh.json"),
                [
                    [-0.8333645, 0.0, -0.6766798],
                    [0.6317067, 1.1395832, 0.8568498],
                ],
                5737,
                2225,
            ),
            (
                include_model!("models/northstar_woodlands/maple.mesh.json"),
                [
                    [-0.9512325, 0.0, -0.860338],
                    [0.9653035, 1.0933167, 0.8737985],
                ],
                6845,
                2441,
            ),
            (
                include_model!("models/northstar_woodlands/oak.mesh.json"),
                [
                    [-1.1050425, 0.0, -1.0031239],
                    [0.9228944, 0.9966158, 1.0143968],
                ],
                7305,
                2441,
            ),
        ] {
            let m = Model::checked(source).expect("reviewed broadleaf");
            assert_eq!(m.indices.len() / 3, near_triangles);
            assert_eq!(m.far_indices.len() / 3, far_triangles);
            assert!(leaf_area_from_side(&m, &m.indices) > 5.9);
            assert!(leaf_area_from_side(&m, &m.far_indices) > 2.0);
            for axis in 0..3 {
                let extrema = m
                    .positions
                    .iter()
                    .fold([f32::INFINITY, f32::NEG_INFINITY], |a, v| {
                        [a[0].min(v[axis]), a[1].max(v[axis])]
                    });
                assert_eq!(extrema, [bounds[0][axis], bounds[1][axis]]);
            }
        }
    }
    #[test]
    fn riparian_willow_uses_authored_pendulous_crown_with_actual_leaf_lod() {
        let m=Model::checked(include_model!("models/northstar_woodlands/willow.mesh.json")).expect("original evaluated willow");
        assert_eq!((m.positions.len(),m.indices.len()/3,m.far_vertices,m.far_indices.len()/3),(6206,8060,2714,2540));
        let side=leaf_area_from_side(&m,&m.indices);let far=leaf_area_from_side(&m,&m.far_indices);
        assert!(side>3.25 && far>2.29 && far/side>0.69, "the distant crown must retain actual hanging leaf surfaces");
        let bounds=|indices:&[u32]|indices.iter().fold((Vec3::splat(f32::INFINITY),Vec3::splat(f32::NEG_INFINITY)),|(a,b),&i|{let p=Vec3::from_array(m.positions[i as usize]);(a.min(p),b.max(p))});
        assert_eq!(bounds(&m.indices),bounds(&m.far_indices));
        let (lo,hi)=bounds(&m.indices);
        assert_eq!(lo.to_array(),[-0.9171835,0.,-0.8183725]);
        assert_eq!(hi.to_array(),[0.9922333,1.015,0.8958556]);
        assert!(m.positions.iter().all(|p|p[0].hypot(p[2])<1.07));
        assert!(m.colors.iter().zip(&m.leafs).filter(|(_,leaf)|**leaf).all(|(p,_)|p[0]<0.21 && p[1]<0.45 && p[2]<0.13));
        for indices in [&m.indices,&m.far_indices] {
            assert!(indices.chunks_exact(3).all(|tri|{let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|Vec3::from_array(m.positions[i as usize]));(b-a).cross(c-a).length_squared()>0.0}));
        }
        // Selection is the existing riparian enum, not a new map actor or
        // a substitute species. The original canopy fit/wind/root survives.
        let mut mesh=SurfaceMeshData::default();
        let canopy=Canopy{root:Vec3::ZERO,width:2.,height:4.,phase:0.,detail:Default::default()};
        assert!(append(&mut mesh,&canopy,Tree::Willow).is_some());
        assert_eq!(mesh.positions.len(),6206);
    }

    #[test]
    fn native_elm_replaces_neon_atlas_fallback_at_exact_footprint_and_bounded_lod() {
        let m=Model::checked(include_model!("models/northstar_woodlands/elm.mesh.json")).expect("actual exported elm");
        assert_eq!((m.positions.len(),m.indices.len()/3,m.far_vertices,m.far_indices.len()/3),(3656,5917,2276,2053));
        assert!(leaf_area_from_side(&m,&m.indices)>4.8);
        assert!(leaf_area_from_side(&m,&m.far_indices)>2.9);
        let extrema=|points:&[[f32;3]]|points.iter().fold(([f32::INFINITY;3],[f32::NEG_INFINITY;3]),|(mut lo,mut hi),p|{for i in 0..3 {lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}(lo,hi)});
        assert_eq!(extrema(&m.positions),extrema(&m.positions[..m.far_vertices]));
        let (lo,hi)=extrema(&m.positions);
        // Old GLB projected pre-fringe radius: original bounding xyz *
        // .48 / .73, with 0..1 height after the native foot correction.
        assert_eq!(lo,[-1.0497884,0.,-1.1045791]);
        assert_eq!(hi,[1.1029147,1.,1.0422436]);
        assert!(m.colors.iter().zip(&m.leafs).filter(|(_,leaf)|**leaf).all(|(p,_)|p[0]<0.18 && p[1]<0.39 && p[2]<0.10));
        let mut mesh=SurfaceMeshData::default();
        let canopy=Canopy{root:Vec3::ZERO,width:2.,height:4.,phase:0.,detail:Default::default()};
        assert!(append(&mut mesh,&canopy,Tree::AtlasElm).is_some());
        // No lost local atlas fallback: this family actually consumes the
        // new mesh, not just a separately exported offline studio prop.
        assert_eq!(mesh.positions.len(),3656);
    }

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
