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
