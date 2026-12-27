//! Original Blender-authored municipal institutions with a native course fit.
//! The parent owns the complete source-lot and live door identity.
use super::*;
use crate::{interior_models::Model, model_storage::include_model};
use std::sync::OnceLock;
fn asset(weather: bool, snow: bool) -> &'static Model {
    static WEATHER: OnceLock<Model> = OnceLock::new();
    static WEATHER_SNOW: OnceLock<Model> = OnceLock::new();
    static LOCK: OnceLock<Model> = OnceLock::new();
    static LOCK_SNOW: OnceLock<Model> = OnceLock::new();
    match (weather, snow) {
        (true, false) => WEATHER.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/international_falls_weather_station.mesh.json"
            ))
            .expect("original weather station")
        }),
        (true, true) => WEATHER_SNOW.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/international_falls_weather_station_snow.mesh.json"
            ))
            .expect("original weather station snow")
        }),
        (false, false) => LOCK.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/brainerd_lockworks.mesh.json"
            ))
            .expect("original lockworks")
        }),
        (false, true) => LOCK_SNOW.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/brainerd_lockworks_snow.mesh.json"
            ))
            .expect("original lockworks snow")
        }),
    }
}
pub(super) fn append(h: &mut Structure, weather: bool, snow: bool, w: f32, d: f32) {
    let (u, v) = (h.grid.tile_width, h.grid.tile_height);
    // weather entry x=7/12, lockworks x=3/12. Preserve the exact native
    // entry alignment in the full footprint, not a centered generic house.
    asset(weather, snow).append_fitted(
        h.surface,
        [
            h.west + 0.06 * u,
            h.west + (w - 0.06) * u,
            h.south - (d - 0.06) * v,
            h.south - 0.06 * v,
        ],
        0.,
        if weather { 9.0 * v } else { 7.8 * v },
    );
}
pub(super) fn weather_motion(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    west: f32,
    south: f32,
    w: f32,
    d: f32,
    snow: bool,
) {
    use crate::hatchery_swimmers::{self, Mode};
    static RADAR: OnceLock<Model> = OnceLock::new();
    static CUPS: OnceLock<Model> = OnceLock::new();
    let radar = RADAR.get_or_init(|| {
        Model::parse(include_model!(
            "models/northstar_landmarks/international_falls_weather_radar.mesh.json"
        ))
        .expect("authored radar rotor")
    });
    let cups = CUPS.get_or_init(|| {
        Model::parse(include_model!(
            "models/northstar_landmarks/international_falls_weather_cups.mesh.json"
        ))
        .expect("authored anemometer rotor")
    });
    let (u, v) = (g.tile_width, g.tile_height);
    let bounds = [
        west + 0.06 * u,
        west + (w - 0.06) * u,
        south - (d - 0.06) * v,
        south - 0.06 * v,
    ];
    let station = asset(true, snow);
    // These pivots are the original Blender retained pedestal and mast
    // sockets. They match the mesh export's source coordinates exactly.
    hatchery_swimmers::append_authored_rotor(
        mesh,
        station,
        radar,
        bounds,
        0.,
        9.0 * v,
        [1.72, 3.21, -1.06],
        [west + 7. * u, south - 0.5 * v],
        Mode::Radar,
        0.40,
        0.6,
    );
    hatchery_swimmers::append_authored_rotor(
        mesh,
        station,
        cups,
        bounds,
        0.,
        9.0 * v,
        [-0.84, 4.98, -0.75],
        [west + 7. * u, south - 0.5 * v],
        Mode::WindCups,
        1.40,
        1.1,
    );
}
#[cfg(test)]
#[test]
fn original_institution_models_have_finite_collision_owned_native_fit() {
    for weather in [true, false] {
        for snow in [false, true] {
            let d = if weather { 12. } else { 8. };
            let mut mesh = crate::mesh::SurfaceMeshData::default();
            asset(weather, snow).append_fitted(&mut mesh, [0., 12., 0., d], 0., 9.);
            assert!(mesh.indices.len() > 20_000);
            assert!(
                mesh.positions
                    .iter()
                    .all(|p| p.iter().all(|v| v.is_finite())
                        && (-0.001..=12.001).contains(&p[0])
                        && (-0.001..=9.001).contains(&p[1])
                        && (-0.001..=d + 0.001).contains(&p[2]))
            );
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.positions.len())
            );
        }
    }
}

#[cfg(test)]
#[test]
fn weather_rotors_retain_exact_original_roof_socket_in_both_climates() {
    let grid = GridGeometry {
        width: 12,
        height: 12,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    for snow in [false, true] {
        let mut mesh = TerrainMeshData::default();
        weather_motion(&mut mesh, &grid, 0., 96., 12., 12., snow);
        assert_eq!(mesh.hatchery_swimmers.len(), 2);
        for part in &mesh.hatchery_swimmers {
            let center = part.swim.center;
            let radius = part
                .mesh
                .positions
                .iter()
                .map(|p| p[0].hypot(p[2]))
                .fold(0., f32::max);
            assert!(center[0] - radius >= 0. && center[0] + radius <= 96.5);
            assert!(center[2] - radius >= 0. && center[2] + radius <= 96.5);
            assert!(center[1] > 32.);
            assert_eq!(part.support, Some([56., 92.]));
            assert!(
                part.mesh
                    .positions
                    .iter()
                    .all(|p| p.iter().all(|v| v.is_finite()))
            );
        }
    }
}
