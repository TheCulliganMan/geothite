//! Young trees share the species, leaf calendar and root clearance of
//! the grove above. Cache one mesh per species and seasonal form.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::{NATIVE_SWAY_TAG, SurfaceMeshData, Tree};
use crate::foliage::calendar::Leaf;
use crate::model_storage::{include_model, pieces};

const FORMS: usize = 3;
pub(super) const COUNT: usize = Leaf::ALL.len() * FORMS;

pub(super) fn variant(tree: Tree) -> Option<usize> {
    let species = tree.clear_form().leaf()?;
    let form = if tree.is_winter() {
        2
    } else if tree.leaf().is_none() {
        1
    } else {
        0
    };
    Some(species as usize * FORMS + form)
}

pub(super) fn prototype(index: usize) -> Option<SurfaceMeshData> {
    static LIBRARY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let species = *Leaf::ALL.get(index / FORMS)?;
    let form = index % FORMS;
    let art = LIBRARY
        .get_or_init(|| {
            let mut parts = pieces::read(
                include_model!("models/northstar_woodlands/saplings.glb"),
                40_000,
            )?;
            // Keep the forks crisp. A clump of young leaves or the snow
            // resting on it catches one broad highlight across its facets.
            for (name, part) in &mut parts {
                if name.ends_with("Leaves") || name.ends_with("Snow") {
                    part.soften_creases();
                }
            }
            Some(parts)
        })
        .as_ref()?;
    let name = match species {
        Leaf::Birch => "Birch",
        Leaf::Maple => "Maple",
        Leaf::Oak => "Oak",
        Leaf::Aspen => "Aspen",
        Leaf::Elm => "Elm",
        Leaf::Crabapple => "Crabapple",
        Leaf::Willow => "Willow",
        Leaf::Tamarack => "Tamarack",
    };
    let stem = art.get(&format!("{name}Wood"))?;
    let foliage = art.get(&format!("{name}Leaves"))?;
    let frost = art.get(&format!("{name}Snow"))?;
    // Fit all three layers together once. The trunk keeps exactly the
    // same width and height when the last leaves drop or snow gathers.
    let radius = stem.radius().max(foliage.radius()).max(frost.radius());
    let scale = Vec3::splat((0.918 / radius).min(1.09));
    let mut mesh = SurfaceMeshData::default();
    let cover = match form {
        0 => Some((foliage, true)),
        2 => Some((frost, false)),
        _ => None,
    };
    for (part, leaves) in [(stem, false)].into_iter().chain(cover) {
        part.append(&mut mesh, Vec3::ZERO, scale, Quat::IDENTITY, |p, _, rgb, _| {
            let h = p.y.max(0.);
            let light = 0.63 + 0.39 * (h * 1.33).min(1.);
            let bend = h * h * if form == 2 { 0.014 } else { 0.031 };
            let tag = if leaves { species.tag(0.) } else { NATIVE_SWAY_TAG };
            (rgb * light, [tag, bend])
        });
    }
    for p in &mut mesh.positions {
        p[1] = p[1].max(0.);
    }
    Some(mesh)
}
