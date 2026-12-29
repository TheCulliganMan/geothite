//! Familiar Pokémon in fixed scenery. Use the active regional sculpts and
//! pigment bank without opening a battle or adding an encounter to the map.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::{Gaze, Model, wings};
use crate::mesh::SurfaceMeshData;
use crate::regional_species::{
    CREST, EYE_TRACKS, EYES, HEAD, JAW, LEFT_BROW, RIGHT_BROW, RIGHT_CREST,
};
use crate::scenery_finish;
use crate::species_rig::point_bounds;

include!(concat!(env!("OUT_DIR"), "/residents.rs"));

fn winged(
    cache: &'static OnceLock<Model>,
    (name, palette): (&str, [[u8; 3]; 4]),
) -> &'static Model {
    cache.get_or_init(|| {
        let mut model = Model::new(palette, Gaze::for_species(name));
        assert!(wings::sculpt(&mut model, name), "missing {name} sculpt");
        model.finish();
        model
    })
}

/// Both landings are inside the exchange's moving scale pan. Bind the toes
/// at the resting height and carry the display crests through the recoil.
pub(crate) fn on_scale(mesh: &mut SurfaceMeshData, origin: Vec3, unit: Vec3) {
    static MODEL: OnceLock<Model> = OnceLock::new();
    let model = winged(&MODEL, PIPBOOM);
    let source = &model.mesh;
    let turn = Quat::from_rotation_y(-0.51);
    let (lo, hi) = point_bounds(source.positions.iter().map(|p| turn * Vec3::from_array(*p)));
    let size = hi - lo;
    let scale = (11.7 / size.x).min(8.45 / size.z).min(9.86 / size.y);
    let center = ((lo + hi) * 0.5).with_y(lo.y);
    let anchor = Vec3::new(134.672, 2.51, -5.314);
    let first = mesh.positions.len() as u32;
    for (i, &owner) in model.owners.iter().enumerate() {
        let p = (turn * Vec3::from_array(source.positions[i]) - center) * scale;
        let n = turn * Vec3::from_array(source.normals[i]);
        let crest = matches!(owner, CREST | RIGHT_CREST);
        let tag = if crest { 86_744.25 } else { 86_744. };
        mesh.positions.push((origin + (anchor + p) * unit).to_array());
        mesh.normals.push((n / unit).normalize_or_zero().to_array());
        mesh.colors.push(source.colors[i]);
        mesh.uvs.push(scenery_finish::rotor(tag, Vec3::new(p.x, 0., p.y)));
    }
    mesh.indices.extend(source.indices.iter().map(|i| first + i));
}

/// Let Loobit nod toward the readers at the River Library.
pub(crate) fn at_library(unit: f32) -> SurfaceMeshData {
    static MODEL: OnceLock<Model> = OnceLock::new();
    perched(winged(&MODEL, LOOBIT), unit, 10.14, 5.72, false)
}

/// Fit Owletch under the little cross gable and inside the roost shelf.
pub(crate) fn at_roost(unit: f32) -> SurfaceMeshData {
    static MODEL: OnceLock<Model> = OnceLock::new();
    perched(winged(&MODEL, OWLETCH), unit, 7.604, 3.05, true)
}

// Size for the entire sweep around the feet. The parent carries the
// body while the bill, brows and pupil tracks follow the neck joint.
fn perched(model: &Model, unit: f32, height: f32, reach: f32, yaw: bool) -> SurfaceMeshData {
    let mut mesh = model.mesh.clone();
    let radius = mesh.positions.iter().map(|p| p[0].hypot(p[2])).fold(0., f32::max);
    let scale = unit * height.min(reach / radius);
    for (i, &owner) in model.owners.iter().enumerate() {
        let p = Vec3::from_array(mesh.positions[i]);
        mesh.positions[i] = (p * scale).to_array();
        let follows = matches!(owner, HEAD | JAW | CREST | RIGHT_CREST | LEFT_BROW | RIGHT_BROW)
            || (owner >= EYES && model.eyes[(owner - EYES) / EYE_TRACKS].parent == HEAD);
        mesh.uvs[i] = if follows {
            let d = (p - model.neck) * scale;
            if yaw {
                [86_755., super::nursery::lever(d.x, d.z)]
            } else {
                [86_752., super::nursery::lever(d.y, d.z)]
            }
        } else {
            scenery_finish::ATLAS_PAINT_UV
        };
    }
    mesh
}
