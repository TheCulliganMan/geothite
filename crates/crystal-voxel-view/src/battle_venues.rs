//! Freestanding indoor and cave encounters. Each Blender scene keeps one
//! indexed draw, with the original normals, material factors and stage axes.

use std::sync::OnceLock;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::math::{Quat, Vec3};
use bevy::prelude::{Assets, Image, StandardMaterial};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_render_api::{VisualBattleEnvironment, VisualFieldhouse};

use super::{GroundCover, SurfaceMeshData, append_transformed};
use crate::model_storage::{Source, geometry, include_model};

#[path = "battle_venues/ice.rs"]
pub(super) mod ice;
#[path = "battle_venues/frontier.rs"]
pub(super) mod frontier;
#[path = "battle_venues/soudan.rs"]
pub(super) mod soudan;

pub(super) fn modeled(environment: VisualBattleEnvironment) -> bool {
    matches!(environment, VisualBattleEnvironment::Interior | VisualBattleEnvironment::Cave)
}

/// Bilinear interpolation between four texel centres reproduces any pair
/// of metallic and roughness values. Unmapped court markings stay matte.
pub(super) fn material(images: &mut Assets<Image>, unlit: bool) -> StandardMaterial {
    let mut image = Image::new(
        Extent3d { width: 2, height: 2, depth_or_array_layers: 1 },
        TextureDimension::D2,
        vec![
            255, 255, 0, 255, 255, 0, 0, 255,
            255, 255, 255, 255, 255, 0, 255, 255,
        ],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::all(),
    );
    image.sampler = ImageSampler::linear();
    StandardMaterial {
        metallic_roughness_texture: Some(images.add(image)),
        metallic: 1.,
        perceptual_roughness: 1.,
        reflectance: 0.35,
        unlit,
        ..Default::default()
    }
}

struct Venue {
    mesh: SurfaceMeshData,
    upholstery: Vec<std::ops::Range<usize>>,
}

fn decode(source: Source<'_>) -> Option<Venue> {
    let mut mesh = SurfaceMeshData::default();
    let mut upholstery = Vec::new();
    let yaw = Quat::from_rotation_y(0.558_f32.atan2(0.830));
    geometry::read(source, 960_000, |part| {
        let base = mesh.positions.len() as u32;
        if part.material.name().is_some_and(|name| {
            name.starts_with("Curved birch seats ") || name.starts_with("Woven wool ")
        }) {
            upholstery.push(base as usize..base as usize + part.positions.len());
        }
        let pbr = part.material.pbr_metallic_roughness();
        let uv = [0.75 - 0.50 * pbr.roughness_factor(), 0.25 + 0.50 * pbr.metallic_factor()];
        let base_color = Vec3::from_slice(&pbr.base_color_factor()[..3]);
        let lamp = Vec3::from_array(part.material.emissive_factor());
        for (point, normal) in part.positions.into_iter().zip(part.normals) {
            let position = Vec3::from_array(point);
            if !position.is_finite() || position.abs().max_element() > 48. {
                return None;
            }
            // The low edge of a tier or fracture lies in the shadow of
            // its neighbours. Leave the playable floor and lit glass alone.
            let radius = position.x.hypot(position.z);
            let bank = (radius - 5.6).clamp(0., 1.);
            let contact = (1. - position.y * 1.4).clamp(0., 1.);
            let pigment = base_color * (1. - 0.37 * bank * contact) + 1.9 * lamp;
            mesh.positions.push((yaw * position).to_array());
            mesh.normals.push((yaw * Vec3::from_array(normal)).to_array());
            mesh.uvs.push(uv);
            mesh.colors.push(pigment.extend(1.).to_array());
        }
        mesh.indices.extend(part.indices.into_iter().map(|i| base + i));
        Some(())
    })?;
    Some(Venue { mesh, upholstery })
}

// Preserve the authored Minneapolis court. Other clubs carry their own
// colors in the stands and pennants, leaving the maple and brass alone.
fn club_colors(court: VisualFieldhouse) -> Option<Vec3> {
    Some(Vec3::from_array(match court {
        VisualFieldhouse::Minneapolis => return None,
        VisualFieldhouse::Rochester => [0.17, 0.73, 0.63],
        VisualFieldhouse::Mankato => [0.95, 0.44, 0.14],
        VisualFieldhouse::StPaul => [0.46, 0.24, 0.74],
        VisualFieldhouse::StCloud => [0.25, 0.62, 0.93],
        VisualFieldhouse::Brainerd => [0.13, 0.47, 0.26],
        VisualFieldhouse::Bemidji => [0.40, 0.71, 0.86],
        VisualFieldhouse::Duluth => [0.11, 0.32, 0.64],
        VisualFieldhouse::LeagueOne => [0.72, 0.22, 0.42],
        VisualFieldhouse::LeagueTwo => [0.13, 0.40, 0.40],
        VisualFieldhouse::LeagueThree => [0.52, 0.62, 0.83],
        VisualFieldhouse::LeagueFour => [0.31, 0.19, 0.46],
        VisualFieldhouse::Champion => [1.00, 0.58, 0.15],
    }))
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    environment: VisualBattleEnvironment,
    cover: GroundCover,
) -> bool {
    static COURT: OnceLock<Option<Venue>> = OnceLock::new();
    static GALLERY: OnceLock<Option<Venue>> = OnceLock::new();
    let venue = match environment {
        VisualBattleEnvironment::Interior => COURT.get_or_init(|| {
            decode(include_model!("models/northstar_stages/fieldhouse.glb"))
        }),
        VisualBattleEnvironment::Cave => GALLERY.get_or_init(|| {
            decode(include_model!("models/northstar_stages/iron-gallery.glb"))
        }),
        _ => return false,
    };
    if let Some(venue) = venue {
        let base = mesh.colors.len();
        append_transformed(mesh, &venue.mesh, Vec3::ZERO, Vec3::ONE, Quat::IDENTITY);
        if let GroundCover::Fieldhouse(court) = cover
            && let Some(ink) = club_colors(court)
        {
            for range in &venue.upholstery {
                for color in &mut mesh.colors[base + range.start..base + range.end] {
                    let pigment = Vec3::from_slice(color);
                    let dyed = pigment.lerp(ink * pigment.max_element(), 0.84);
                    *color = dyed.extend(color[3]).to_array();
                }
            }
        }
        true
    } else {
        false
    }
}
