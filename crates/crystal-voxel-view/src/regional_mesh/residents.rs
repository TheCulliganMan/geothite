//! Familiar Pokémon in fixed scenery. Use the active regional sculpts and
//! pigment bank without opening a battle or adding an encounter to the map.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::nursery::Swimmer;
use super::{Gaze, Model, festival, forest, wings};
use crate::mesh::SurfaceMeshData;
use crate::regional_species::{
    CREST, EYE_TRACKS, EYES, HEAD, JAW, LEFT_BROW, RIGHT_BROW, RIGHT_CREST,
};
use crate::scenery_finish;
use crate::species_rig::point_bounds;

include!(concat!(env!("OUT_DIR"), "/residents.rs"));

fn resident(
    cache: &'static OnceLock<Model>,
    (name, palette): (&str, [[u8; 3]; 4]),
    sculpt: fn(&mut Model, &str) -> bool,
) -> &'static Model {
    cache.get_or_init(|| {
        let mut model = Model::new(palette, Gaze::for_species(name));
        assert!(sculpt(&mut model, name), "missing {name} sculpt");
        model.finish();
        model
    })
}

// Fair exhibits sit on solid displays, within the same cutaway and
// foundation as their hall. Fit the carving by its entire silhouette,
// including arms and crown, then lower it until the feet meet the top.
fn exhibit(
    mesh: &mut SurfaceMeshData,
    origin: Vec3,
    unit: Vec3,
    source: &SurfaceMeshData,
    foot: Vec3,
    room: Vec3,
    yaw: f32,
) {
    let turn = Quat::from_rotation_y(yaw);
    let (lo, hi) = point_bounds(source.positions.iter().map(|p| turn * Vec3::from_array(*p)));
    let scale = (room / (hi - lo)).min_element();
    let center = ((lo + hi) * 0.5).with_y(lo.y);
    let start = mesh.positions.len() as u32;
    let finish = scenery_finish::material_uv(0.47, 0.);
    for (&point, &normal) in source.positions.iter().zip(&source.normals) {
        let p = foot + (turn * Vec3::from_array(point) - center) * scale;
        let n = turn * Vec3::from_array(normal);
        mesh.positions.push((origin + p * unit).to_array());
        mesh.normals.push((n / unit).normalize_or_zero().to_array());
        mesh.uvs.push(finish);
    }
    mesh.colors.extend_from_slice(&source.colors);
    mesh.indices.extend(source.indices.iter().map(|i| start + i));
}

/// Place the cold-room display behind the Dairy Exhibition's front rail.
pub(crate) fn dairy_carving(mesh: &mut SurfaceMeshData, origin: Vec3, unit: Vec3) {
    static MODEL: OnceLock<Model> = OnceLock::new();
    let figure = resident(&MODEL, BUTTERMUSE, festival::sculpt);
    exhibit(
        mesh,
        origin,
        unit,
        &figure.mesh,
        Vec3::new(96., 6.33, -12.93),
        Vec3::new(32., 25.8, 18.1),
        -0.19,
    );
}

/// Fit the carved Oatlet to the oak platform above the hay bales.
pub(crate) fn barn_prize(mesh: &mut SurfaceMeshData, origin: Vec3, unit: Vec3) {
    static MODEL: OnceLock<Model> = OnceLock::new();
    let figure = resident(&MODEL, OATLET, forest::sculpt);
    exhibit(
        mesh,
        origin,
        unit,
        &figure.mesh,
        Vec3::new(106., 8.44, -11.737),
        Vec3::new(23.5, 19.61, 16.09),
        -0.31,
    );
}

/// Both landings are inside the exchange's moving scale pan. Bind the toes
/// at the resting height and carry the display crests through the recoil.
pub(crate) fn on_scale(mesh: &mut SurfaceMeshData, origin: Vec3, unit: Vec3) {
    static MODEL: OnceLock<Model> = OnceLock::new();
    let model = resident(&MODEL, PIPBOOM, wings::sculpt);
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

fn loobit() -> &'static Model {
    static MODEL: OnceLock<Model> = OnceLock::new();
    resident(&MODEL, LOOBIT, wings::sculpt)
}

/// Seat Loobit low in the wake with the feet below the waterline.
pub(crate) fn paddling_loobit(out: &mut SurfaceMeshData, center: Vec3, unit: f32) {
    exhibit(
        out,
        center,
        Vec3::splat(unit),
        &loobit().mesh,
        Vec3::new(0., -0.29, 0.),
        Vec3::new(1.64, 1.23, 1.23),
        1.08,
    );
}

/// Fit the nursery's Rillbow inside the splash at the crest of its leap.
pub(crate) fn leaping_rillbow(out: &mut SurfaceMeshData, center: Vec3, unit: f32) {
    exhibit(
        out,
        center,
        Vec3::splat(unit),
        &Swimmer::Rillbow.model().mesh,
        Vec3::new(0., 0.04, 0.),
        Vec3::new(1.37, 0.86, 0.89),
        1.24,
    );
}

/// Let Loobit nod toward the readers at the River Library.
pub(crate) fn at_library(unit: f32) -> SurfaceMeshData {
    perched(loobit(), unit, 10.14, 5.72, false)
}

/// Fit Owletch under the little cross gable and inside the roost shelf.
pub(crate) fn at_roost(unit: f32) -> SurfaceMeshData {
    static MODEL: OnceLock<Model> = OnceLock::new();
    perched(resident(&MODEL, OWLETCH, wings::sculpt), unit, 7.604, 3.05, true)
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
