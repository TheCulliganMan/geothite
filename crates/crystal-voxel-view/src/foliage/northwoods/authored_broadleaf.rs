//! Minnesota's deciduous trees have one perennial skeleton. A second
//! layer grows the leaves or adds dormant twigs. Settled snow is independent.
//! Both views reuse the same trunk, ground contacts and wind weights.

use std::sync::OnceLock;

use bevy::prelude::Vec3;
use serde::Deserialize;

use super::canopy_light::CanopyLight;
use super::habit::Habit;
use super::{Canopy, CrownDetail, Tree};
use crate::foliage::calendar::Leaf;
use crate::mesh::SurfaceMeshData;
use crate::model_storage::{self, include_model};
use crate::north_light::CROWN_UV;

#[derive(Deserialize)]
struct Layer {
    // Position, smooth normal, pigment and flexibility at the petiole.
    vertices: Vec<[f32; 10]>,
    indices: Vec<u32>,
    // Each pair terminates a complete independent piece. The entire first
    // piece is the artist's permanent silhouette, with the rest added nearby.
    cuts: Vec<[usize; 2]>,
}

impl Layer {
    fn valid(&self) -> bool {
        if self.cuts.last() != Some(&[self.vertices.len(), self.indices.len()]) {
            return false;
        }
        let mut start = [0, 0];
        for &[v, i] in &self.cuts {
            if v <= start[0]
                || v > self.vertices.len()
                || i <= start[1]
                || i > self.indices.len()
                || !i.is_multiple_of(3)
                || !self.indices[start[1]..i]
                    .iter()
                    .all(|&id| (start[0]..v).contains(&(id as usize)))
            {
                return false;
            }
            start = [v, i];
        }
        self.vertices.iter().all(|p| {
            Vec3::new(p[0], p[1], p[2]).is_finite()
                && p[1] >= 0.
                && Vec3::new(p[3], p[4], p[5]).is_normalized()
                && p[6..9].iter().all(|v| (0.0..=1.0).contains(v))
                && (-1.0..=1.1).contains(&p[9])
        })
    }
}

#[derive(Deserialize)]
struct Orchard {
    flowers: Layer,
    fruit: Layer,
}

#[derive(Deserialize)]
struct Model {
    height: f32,
    stem: Layer,
    leaves: Layer,
    winter: Layer,
    snow: Layer,
    orchard: Option<Orchard>,
}

impl Model {
    fn decode(source: model_storage::Source<'_>) -> Self {
        let mut model: Model = model_storage::parse(source).expect("embedded seasonal tree artwork");
        assert!(
            (3.5..8.).contains(&model.height)
                && model.stem.valid()
                && model.leaves.valid()
                && model.winter.valid()
                && model.snow.valid()
                && model.orchard.as_ref().is_none_or(|crop| crop.flowers.valid() && crop.fruit.valid()),
            "invalid branch or seasonal tree layer"
        );
        // Broadleaf layers use the artist's full height and half-width
        // scales. The large lobes already have painted light at their tips.
        // Add the softer shade of overlapping lobes only to seasonal leaves.
        let height = model.height;
        let point = |v: &[f32; 10]| Vec3::new(v[0] * 0.5, v[1] / height, v[2] * 0.5);
        let leaves = &mut model.leaves;
        let light = CanopyLight::new(&leaves.indices, |i| {
            let v = &leaves.vertices[i];
            (v[9] >= 0.).then(|| point(v))
        });
        for v in &mut leaves.vertices {
            if v[9] < 0. {
                continue;
            }
            let (normal, color) = light.shade(
                point(v),
                Vec3::new(v[3], v[4], v[5]),
                Vec3::new(v[6], v[7], v[8]),
                0.50,
            );
            v[3..6].copy_from_slice(&normal.to_array());
            v[6..9].copy_from_slice(&color.to_array());
        }
        model
    }
}

fn artwork(species: Tree) -> Option<(&'static Model, Leaf)> {
    static BIRCH: OnceLock<Model> = OnceLock::new();
    static MAPLE: OnceLock<Model> = OnceLock::new();
    static OAK: OnceLock<Model> = OnceLock::new();
    static ASPEN: OnceLock<Model> = OnceLock::new();
    static ELM: OnceLock<Model> = OnceLock::new();
    static CRABAPPLE: OnceLock<Model> = OnceLock::new();
    static WILLOW: OnceLock<Model> = OnceLock::new();
    static TAMARACK: OnceLock<Model> = OnceLock::new();
    let leaf = species.clear_form().leaf()?;
    let (slot, source) = match leaf {
        Leaf::Birch => (&BIRCH, include_model!("models/northstar_woodlands/birch.mesh.json")),
        Leaf::Maple => (&MAPLE, include_model!("models/northstar_woodlands/maple.mesh.json")),
        Leaf::Oak => (&OAK, include_model!("models/northstar_woodlands/oak.mesh.json")),
        Leaf::Aspen => (&ASPEN, include_model!("models/northstar_woodlands/aspen.mesh.json")),
        Leaf::Elm => (&ELM, include_model!("models/northstar_woodlands/elm.mesh.json")),
        Leaf::Crabapple => (&CRABAPPLE, include_model!("models/northstar_woodlands/crabapple.mesh.json")),
        Leaf::Willow => (&WILLOW, include_model!("models/northstar_woodlands/willow.mesh.json")),
        Leaf::Tamarack => (&TAMARACK, include_model!("models/northstar_woodlands/tamarack.mesh.json")),
    };
    Some((slot.get_or_init(|| Model::decode(source)), leaf))
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    tree: &Canopy,
    species: Tree,
) -> Option<CrownDetail> {
    let (model, leaf) = artwork(species)?;
    let snow = species.is_winter();
    let green = species.leaf().is_some();
    let accent = match (species, model.orchard.as_ref()) {
        (Tree::Crabapple, Some(orchard)) => Some(&orchard.flowers),
        (Tree::FruitingCrabapple, Some(orchard)) => Some(&orchard.fruit),
        _ if snow => Some(&model.snow),
        _ => None,
    };
    let outer = if green { &model.leaves } else { &model.winter };
    let habit = Habit::new(tree, model.height);
    let tint = (tree.phase * 2.48).cos();
    let first = [mesh.positions.len(), mesh.indices.len()];
    let layers = [(&model.stem, false), (outer, green)];
    for (layer, foliage) in layers.into_iter().chain(accent.map(|layer| (layer, false))) {
        let base = mesh.positions.len() as u32;
        mesh.positions.reserve(layer.vertices.len());
        mesh.normals.reserve(layer.vertices.len());
        mesh.colors.reserve(layer.vertices.len());
        mesh.uvs.reserve(layer.vertices.len());
        for &[x, y, z, nx, ny, nz, r, g, b, flex] in &layer.vertices {
            let (p, normal) = habit.shape(Vec3::new(x, y, z), Vec3::new(nx, ny, nz));
            let mut color = Vec3::new(r, g, b);
            let mut tag = CROWN_UV;
            if foliage && flex >= 0. {
                tag = leaf.tag(flex);
                color *= Vec3::ONE + Vec3::new(0.29, 0.092, -0.17) * tint * (y / model.height);
            }
            mesh.positions.push((tree.root + p).to_array());
            mesh.normals.push(normal.to_array());
            mesh.colors.push(color.min(Vec3::ONE).extend(1.).to_array());
            mesh.uvs.push([tag, 0.]);
        }
        mesh.indices.extend(layer.indices.iter().map(|&i| base + i));
    }
    Some(CrownDetail::Seasonal {
        first,
        layers: [
            &model.stem.cuts,
            &outer.cuts,
            accent.map_or(&[][..], |layer| layer.cuts.as_slice()),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::{Canopy, Tree, Vec3, append, artwork};
    use crate::mesh::SurfaceMeshData;
    use crate::north_light::CROWN_UV;

    #[test]
    fn dormant_crowns_share_the_full_summer_skeleton() {
        for species in Tree::ALL {
            if species.clear_form() != species || !species.is_deciduous() {
                continue;
            }
            let (art, _) = artwork(species).expect("native seasonal crown");
            let count = art.stem.vertices.len();
            let tree = Canopy {
                root: Vec3::ZERO,
                width: 2.,
                height: 5.,
                phase: 0.37,
                detail: Default::default(),
            };
            let mut summer = SurfaceMeshData::default();
            let mut winter = SurfaceMeshData::default();
            append(&mut summer, &tree, species).expect("summer crown");
            append(&mut winter, &tree, species.winter_form()).expect("winter crown");
            let mut dry = SurfaceMeshData::default();
            append(&mut dry, &tree, species.at_stage(crystal_render_api::CanopyStage::Bare)).expect("dry winter crown");
            assert_eq!(dry.positions, winter.positions[..dry.positions.len()]);
            assert!(dry.positions.len() < winter.positions.len());
            assert_eq!(summer.positions[..count], winter.positions[..count]);
            assert_eq!(summer.normals[..count], winter.normals[..count]);
            assert_eq!(summer.colors[..count], winter.colors[..count]);
            assert!(summer.uvs[count..].iter().any(|uv| uv[0] > CROWN_UV));
            assert!(winter.uvs.iter().all(|uv| uv[0] == CROWN_UV));
            assert!(summer.indices.len() < 8200 * 3 && winter.indices.len() < 8200 * 3);
            assert!(winter.colors.iter().any(|p| p[2] > 0.82 && p[1] > 0.72));
        }
    }
}
