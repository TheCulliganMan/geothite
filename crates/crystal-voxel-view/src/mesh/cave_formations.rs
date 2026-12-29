//! Solid wall details. Units are eight-pixel source cells, before the
//! active view's scale. The back of each fitting intersects the wall.
use bevy::math::{Quat, Vec3};

mod mount;
pub(super) use mount::{Kit, Mount};

use super::cave_landmarks::Feature;
use super::SurfaceMeshData;

pub(super) fn face(out: &mut SurfaceMeshData, points: [Vec3; 3], color: Vec3) {
    let [a, b, c] = points;
    let normal = (b - a).cross(c - a).normalize();
    let shade = 0.80 + 0.24 * normal.y + 0.16 * normal.z - 0.22 * normal.x;
    let first = out.positions.len() as u32;
    out.positions.extend(points.map(|p| p.to_array()));
    out.normals.extend([normal.to_array(); 3]);
    out.colors
        .extend([(shade * color).extend(1.).to_array(); 3]);
    out.uvs.extend([[0.; 2]; 3]);
    out.indices.extend([first, first + 1, first + 2]);
}

pub(super) fn append(
    out: &mut SurfaceMeshData,
    anchor: Vec3,
    unit: f32,
    map: &str,
    feature: Feature,
    light: Vec3,
    seed: f32,
) -> Option<Vec3> {
    match feature {
        Feature::Calcite => {
            let name = match map {
                "MnR12Cave1F" => "ColdSpar",
                "MnInnerBasin" if seed < 0.65 => "Rimstone",
                "MnInnerBasin" => "ColdSpar",
                "MnR17CaveB1F" | "MnR20Cave1F" => "VioletSpar",
                "MnR05RockCut" if seed < 0.65 => "SatinSpar",
                _ if seed < 0.26 => "SatinSpar",
                _ => "Dogtooth",
            };
            let height = 0.79 + seed * 0.32;
            let wall = Mount {
                root: (anchor + Vec3::Y * 0.052) * unit,
                scale: Vec3::new(0.77 + 0.18 * seed, height, 0.89) * unit,
                turn: Quat::IDENTITY,
                light,
            };
            wall.place(out, Kit::Karst, name)
                .then_some(anchor + Vec3::new(0., 1.79 * height, 0.55))
        }
        Feature::Ice => {
            let (curtain, growth) = super::glacier::chamber(map)?.formations();
            let cluster = seed < 0.45;
            let wall = Mount {
                root: anchor * unit,
                scale: Vec3::new(0.87 + 0.061 * seed, 0.987, 0.88) * unit,
                turn: Quat::IDENTITY,
                light,
            };
            let name = if cluster { growth } else { curtain };
            let center = if cluster {
                Vec3::new(0., 1.64, 0.57)
            } else {
                Vec3::new(0., 3.26, 0.69)
            };
            wall.place(out, Kit::Glacier, name).then_some(anchor + center)
        }
        Feature::Fungus => {
            let name = match map {
                "MnR03Cave1F" if seed < 0.20 => "RustClump",
                "MnR13Cave1F" => "Chartreuse",
                "MnR17Cave1F" => "GhostGills",
                _ => "Kingdom",
            };
            let height = 0.86 + seed * 0.18;
            let wall = Mount {
                root: anchor * unit,
                scale: Vec3::new(0.87 + seed * 0.105, height, 0.92) * unit,
                turn: Quat::IDENTITY,
                light,
            };
            wall.place(out, Kit::Seeps, name)
                .then_some(anchor + Vec3::new(0., 2.28 * height, 0.59))
        }
        Feature::Lantern => {
            let name = match map {
                "MnDriftlessLampGallery" => "OilLight",
                "MnIronSump" => "PumpLight",
                "MnIronVentilation" => "ArcLight",
                "MnIronDrillCore" => "Alarm",
                _ => "Carbide",
            };
            let wall = Mount {
                root: anchor * unit,
                scale: Vec3::splat(unit),
                turn: Quat::IDENTITY,
                light,
            };
            wall.place(out, Kit::Ironworks, name)
                .then_some(anchor + Vec3::new(0., 2.54, 0.56))
        }
    }
}
