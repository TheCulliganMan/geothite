//! Original coastal and canoe-country storefronts; each only attaches to
//! the already-recognized native 12x8 lot and door (source x=3/12).
use super::*;
use crate::{interior_models::Model, model_storage::include_model};
use std::sync::OnceLock;
fn asset(harbor: bool, snow: bool) -> &'static Model {
    static HARBOR: OnceLock<Model> = OnceLock::new();
    static HARBOR_SNOW: OnceLock<Model> = OnceLock::new();
    static PORTAGE: OnceLock<Model> = OnceLock::new();
    static PORTAGE_SNOW: OnceLock<Model> = OnceLock::new();
    match (harbor, snow) {
        (true, false) => HARBOR.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/grand_marais_harbor_cooperative.mesh.json"
            ))
            .expect("authored harbor cooperative")
        }),
        (true, true) => HARBOR_SNOW.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/grand_marais_harbor_cooperative_snow.mesh.json"
            ))
            .expect("authored snowy harbor cooperative")
        }),
        (false, false) => PORTAGE.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/ely_portage_workshop.mesh.json"
            ))
            .expect("authored Ely portage workshop")
        }),
        (false, true) => PORTAGE_SNOW.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/ely_portage_workshop_snow.mesh.json"
            ))
            .expect("authored snowy Ely portage workshop")
        }),
    }
}
pub(super) fn append(h: &mut Structure, harbor: bool, snow: bool, w: f32, d: f32) {
    let (u, v) = (h.grid.tile_width, h.grid.tile_height);
    asset(harbor, snow).append_fitted(
        h.surface,
        [
            h.west + 0.06 * u,
            h.west + (w - 0.06) * u,
            h.south - (d - 0.06) * v,
            h.south - 0.06 * v,
        ],
        0.,
        if harbor { 8.0 * v } else { 7.6 * v },
    );
}
#[cfg(test)]
#[test]
fn original_northern_outfitters_fit_native_geometry_in_both_climates() {
    for harbor in [true, false] {
        for snow in [false, true] {
            let mut mesh = crate::mesh::SurfaceMeshData::default();
            asset(harbor, snow).append_fitted(&mut mesh, [0., 12., 0., 8.], 0., 8.);
            assert!(mesh.indices.len() > 20_000);
            assert!(
                mesh.positions
                    .iter()
                    .all(|p| p.iter().all(|v| v.is_finite())
                        && (-0.001..=12.001).contains(&p[0])
                        && (-0.001..=8.001).contains(&p[1])
                        && (-0.001..=8.001).contains(&p[2]))
            );
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.positions.len())
            );
        }
    }
}
