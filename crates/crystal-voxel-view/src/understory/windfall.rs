//! Larger accents share the same cleared circle, yaw and source location
//! as the plant they replace. A season changes the snow load on that piece.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::{GroveFamily, NATIVE_SWAY_TAG, Plant, Plot, SurfaceMeshData, Tree, seed};
use crate::model_storage::{include_model, pieces};

const MODELS: [[&str; 2]; 4] = [
    ["PaperBirch", "PaperBirchSnow"],
    ["Coppice", "CoppiceSnow"],
    ["WhiteSpruce", "WhiteSpruceSnow"],
    ["ForestCap", "ForestCapSnow"],
];
const TIMBER: usize = MODELS.len() * 2;
pub(super) const COUNT: usize = TIMBER + super::saplings::COUNT;

pub(super) fn select(
    plant: &Plant,
    plot: Plot,
    [x, z]: [i32; 2],
    family: GroveFamily,
    winter: bool,
) -> Option<usize> {
    let GroveFamily::Minnesota { tree, .. } = family else { return None };
    let [w, d] = plot.cell();
    let p = plant.transform.translation;
    let ix = ((p.x - plot.bounds[0]) / w).floor() as i32;
    let iz = ((p.z - plot.bounds[2]) / d).floor() as i32;
    let (x, z) = (x + ix, z + iz);
    let radius = plant.transform.scale.x / w.min(d);
    // Keep the trunk clear even on an isolated 2x2 patch. The exposed
    // corners take a few low accents. The larger pieces need real depth.
    let dx = p.x - (plot.bounds[0] + plot.bounds[1]) * 0.5;
    let dz = p.z - (plot.bounds[2] + plot.bounds[3]) * 0.5;
    let room = dx.hypot(dz) / w.min(d);
    if room < radius * 0.70 + 0.22 || radius < 0.33 {
        return None;
    }
    let edges = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let open = edges.iter().any(|&(u, v)| !plot.contains(ix + u, iz + v));
    let sample = seed(x, z, 197);
    // A young shoot can establish in a bright gap between trunks.
    // Use the same site every season, including before the first snow.
    if (0.32..0.52).contains(&sample)
        && radius >= 0.38
        && (open || sample < 0.385)
        && let Some(variant) = super::saplings::variant(tree)
    {
        return Some(TIMBER + variant);
    }
    if sample > if open { 0.32 } else { 0.14 } {
        return None;
    }
    let conifer = matches!(
        tree.clear_form(),
        Tree::Spruce | Tree::WhitePine
            | Tree::AtlasSpruce | Tree::AtlasCedar | Tree::Tamarack | Tree::ScreenSpruce
            | Tree::ScreenCedar
    );
    let variant = if radius < 0.44 {
        3
    } else {
        let choice = seed(x, z, 217);
        if conifer && choice < 0.52 {
            2
        } else if choice > 0.78 {
            1
        } else if radius > 0.54 {
            0
        } else {
            3
        }
    };
    Some(variant * 2 + usize::from(winter))
}

pub(super) fn prototype(index: usize) -> Option<SurfaceMeshData> {
    if let Some(sapling) = index.checked_sub(TIMBER) {
        return super::saplings::prototype(sapling);
    }
    static LIBRARY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let family = index / 2;
    let snow = index % 2;
    let model = LIBRARY
        .get_or_init(|| {
            pieces::read(include_model!("models/northstar_woodlands/windfall.glb"), 80_000)
        })
        .as_ref()?
        .get(MODELS.get(family)?[snow])?;
    let mut mesh = SurfaceMeshData::default();
    let radius = 0.955 / model.radius();
    // A young tree can move at its tips. Fallen timber and fungal shelves
    // stay fixed even in the same wind that moves the adjoining needles.
    let height = [0.66_f32, 0.84, 0.81, 0.88][family];
    let scale = Vec3::new(radius, height.min(radius), radius);
    model.append(&mut mesh, Vec3::ZERO, scale, Quat::IDENTITY, |point, _, rgb, _| {
        let h = point.y.max(0.);
        let light = 0.65 + 0.40 * (h * 4.4).min(1.);
        let bend = if family == 2 {
            h * h * if snow == 1 { 0.043 } else { 0.083 }
        } else {
            0.
        };
        (rgb * light, [NATIVE_SWAY_TAG, bend])
    });
    // Only the bottom of the contact mound is buried in the studio. The
    // game has bounded, exposed sides right below the source top surface.
    for point in &mut mesh.positions {
        point[1] = point[1].max(0.);
    }
    Some(mesh)
}
