//! Runtime fit for the original Blender-authored static furnishing library.
//! Complete native drawings and collision ownership are admitted by the
//! parent room plan first. These higher-detail models never acquire a new
//! collision square, trigger, interaction or dynamic doorway.
use super::*;
use crate::interior_models::Model;

#[derive(Clone, Copy)]
enum Asset {
    Organ,
    Clock,
    Cabinet,
    Sofa,
    Healing,
    Service,
    Trade,
    Battle,
    Archive,
    ChampionElevation,
    Forge,
    Switchgear,
    OperationsDesk,
    OperationsRelay,
    OperationsIsolator,
    ArtGlass,
    Fireplace,
    StairUp,
    StairDown,
    Dining,
    Ecg,
    Cot,
    TestBench,
    Fabrication,
    Logging,
    Mill,
    RiverArchive,
    Exchanger,
    IntakePipe,
    Condenser,
    RotaryDistributor,
}
fn asset(a: Asset) -> &'static Model {
    static ORGAN: OnceLock<Model> = OnceLock::new();
    static CLOCK: OnceLock<Model> = OnceLock::new();
    static CABINET: OnceLock<Model> = OnceLock::new();
    static SOFA: OnceLock<Model> = OnceLock::new();
    static HEALING: OnceLock<Model> = OnceLock::new();
    static SERVICE: OnceLock<Model> = OnceLock::new();
    static TRADE: OnceLock<Model> = OnceLock::new();
    static BATTLE: OnceLock<Model> = OnceLock::new();
    static ARCHIVE: OnceLock<Model> = OnceLock::new();
    static CHAMPION: OnceLock<Model> = OnceLock::new();
    static FORGE: OnceLock<Model> = OnceLock::new();
    static SWITCHGEAR: OnceLock<Model> = OnceLock::new();
    static OPERATIONS_DESK: OnceLock<Model> = OnceLock::new();
    static OPERATIONS_RELAY: OnceLock<Model> = OnceLock::new();
    static OPERATIONS_ISOLATOR: OnceLock<Model> = OnceLock::new();
    static ARTGLASS: OnceLock<Model> = OnceLock::new();
    static FIREPLACE: OnceLock<Model> = OnceLock::new();
    static STAIRUP: OnceLock<Model> = OnceLock::new();
    static STAIRDOWN: OnceLock<Model> = OnceLock::new();
    static DINING: OnceLock<Model> = OnceLock::new();
    static ECG: OnceLock<Model> = OnceLock::new();
    static COT: OnceLock<Model> = OnceLock::new();
    static TESTBENCH: OnceLock<Model> = OnceLock::new();
    static FABRICATION: OnceLock<Model> = OnceLock::new();
    static LOGGING: OnceLock<Model> = OnceLock::new();
    static MILL: OnceLock<Model> = OnceLock::new();
    static RIVERARCHIVE: OnceLock<Model> = OnceLock::new();
    static EXCHANGER: OnceLock<Model> = OnceLock::new();
    static INTAKEPIPE: OnceLock<Model> = OnceLock::new();
    static CONDENSER: OnceLock<Model> = OnceLock::new();
    static ROTARYDISTRIBUTOR: OnceLock<Model> = OnceLock::new();
    match a {
        Asset::Exchanger => EXCHANGER.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/boundary_waterworks_heat_exchanger.mesh.json"
            ))
            .expect("boundary_waterworks_heat_exchanger")
        }),
        Asset::IntakePipe => INTAKEPIPE.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/boundary_waterworks_intake_pipe.mesh.json"
            ))
            .expect("boundary_waterworks_intake_pipe")
        }),
        Asset::Condenser => CONDENSER.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/boundary_waterworks_condenser.mesh.json"
            ))
            .expect("boundary_waterworks_condenser")
        }),
        Asset::RotaryDistributor => ROTARYDISTRIBUTOR.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/saint_paul_depot_rotary_distributor.mesh.json"
            ))
            .expect("saint_paul_depot_rotary_distributor")
        }),
        Asset::Ecg => ECG.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/minnesota_ecg_research_bench.mesh.json"
            ))
            .expect("minnesota_ecg_research_bench")
        }),
        Asset::Cot => COT.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/minnesota_adjustable_patient_cot.mesh.json"
            ))
            .expect("minnesota_adjustable_patient_cot")
        }),
        Asset::TestBench => TESTBENCH.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/minnesota_precision_test_bench.mesh.json"
            ))
            .expect("minnesota_precision_test_bench")
        }),
        Asset::Fabrication => FABRICATION.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/minnesota_cleanroom_assembly_line.mesh.json"
            ))
            .expect("minnesota_cleanroom_assembly_line")
        }),
        Asset::Logging => LOGGING.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/minnesota_logging_heritage_exhibit.mesh.json"
            ))
            .expect("minnesota_logging_heritage_exhibit")
        }),
        Asset::Mill => MILL.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/minnesota_mill_heritage_exhibit.mesh.json"
            ))
            .expect("minnesota_mill_heritage_exhibit")
        }),
        Asset::RiverArchive => RIVERARCHIVE.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/minnesota_river_archive_desk.mesh.json"
            ))
            .expect("minnesota_river_archive_desk")
        }),
        Asset::ArtGlass => ARTGLASS.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/manor_oak_art_glass.mesh.json"
            ))
            .expect("manor_oak_art_glass")
        }),
        Asset::Fireplace => FIREPLACE.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/manor_red_marble_fireplace.mesh.json"
            ))
            .expect("manor_red_marble_fireplace")
        }),
        Asset::StairUp => STAIRUP.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/manor_oak_stair_up.mesh.json"
            ))
            .expect("manor_oak_stair_up")
        }),
        Asset::StairDown => STAIRDOWN.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/manor_oak_stair_down.mesh.json"
            ))
            .expect("manor_oak_stair_down")
        }),
        Asset::Dining => DINING.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/manor_mahogany_dining.mesh.json"
            ))
            .expect("manor_mahogany_dining")
        }),
        Asset::ChampionElevation => CHAMPION.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_champion_elevation.mesh.json"
            ))
            .expect("Northstar Champion elevation")
        }),
        Asset::Forge => FORGE.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_league_forge.mesh.json"
            ))
            .expect("Northstar League forge")
        }),
        Asset::OperationsDesk => OPERATIONS_DESK.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_operations_control_desk.mesh.json"
            ))
            .expect("Northstar operations desk")
        }),
        Asset::OperationsRelay => OPERATIONS_RELAY.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_operations_relay_column.mesh.json"
            ))
            .expect("Northstar operations relay")
        }),
        Asset::OperationsIsolator => OPERATIONS_ISOLATOR.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_operations_isolator.mesh.json"
            ))
            .expect("Northstar operations isolator")
        }),
        Asset::Switchgear => SWITCHGEAR.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_ice_switchgear.mesh.json"
            ))
            .expect("Northstar ICE switchgear")
        }),
        Asset::Healing => HEALING.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_healing_station.mesh.json"
            ))
            .expect("Northstar healing station")
        }),
        Asset::Service => SERVICE.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_care_service_counter.mesh.json"
            ))
            .expect("Northstar service counter")
        }),
        Asset::Trade => TRADE.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_trade_exchange.mesh.json"
            ))
            .expect("Northstar trade exchange")
        }),
        Asset::Battle => BATTLE.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_battle_score_gallery.mesh.json"
            ))
            .expect("Northstar score gallery")
        }),
        Asset::Archive => ARCHIVE.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/northstar_time_archive_portal.mesh.json"
            ))
            .expect("Northstar archive portal")
        }),

        Asset::Organ => ORGAN.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/gothic_pipe_organ.mesh.json"
            ))
            .expect("authored Gothic organ")
        }),
        Asset::Clock => CLOCK.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/gothic_longcase_clock.mesh.json"
            ))
            .expect("authored Gothic clock")
        }),
        Asset::Cabinet => CABINET.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/carved_library_cabinet.mesh.json"
            ))
            .expect("authored library cabinet")
        }),
        Asset::Sofa => SOFA.get_or_init(|| {
            Model::parse(crate::model_storage::include_model!(
                "models/northstar_furnishings/rounded_link_lounge_sofa.mesh.json"
            ))
            .expect("authored lounge sofa")
        }),
    }
}
fn fit(k: &mut Kit<'_>, a: Asset, [x0, x1, z0, z1]: [f32; 4], height: f32) {
    let a0 = k.point([x0, 0., z0]);
    let a1 = k.point([x1, 0., z1]);
    asset(a).append_fitted(
        &mut k.mesh.solid,
        [a0[0], a1[0], a0[2], a1[2]],
        0.06 * k.scale[1],
        height * k.scale[1],
    );
}
fn underlay(k: &mut Kit<'_>, w: usize, h: usize, donor: [usize; 2]) {
    // The matching analytic room material is already continuous beneath the
    // claimed source cell. Never reproject a low-resolution donor texture.
    if floor_material::has_furnishing_material(k) {
        return;
    }
    // The original painting is a fallback for a camera-clipped object. A
    // complete model covers that old miniature with the actual room-floor
    // tile; the player footing remains exactly the source's native plane.
    let col = k.plot.column as i32 + (donor[0] as i32 - k.plot.x as i32) * 2;
    let row = k.plot.row as i32 + (donor[1] as i32 - k.plot.z as i32) * 2;
    let (Ok(col), Ok(row)) = (usize::try_from(col), usize::try_from(row)) else {
        return;
    };
    if col + 1 >= k.grid.width || row + 1 >= k.grid.height {
        return;
    }
    let (u0, _, v0, _) = k.grid.uv(col, row);
    let (_, u1, _, v1) = k.grid.uv(col + 1, row + 1);
    for z in 0..h {
        for x in 0..w {
            let a = k.point([16. * x as f32 / w as f32, 0.045, 16. * z as f32 / h as f32]);
            let b = k.point([
                16. * (x + 1) as f32 / w as f32,
                0.045,
                16. * (z + 1) as f32 / h as f32,
            ]);
            append_top(
                &mut k.mesh.textured,
                [a[0], b[0], a[2], b[2]],
                a[1],
                (u0, u1, v0, v1),
            );
        }
    }
}
fn manor_donor(k: &Kit<'_>) -> [usize; 2] {
    match plans()[k.plot.plan].map.as_str() {
        "MnDuluthManorGallery" => [12, 6],
        "MnDuluthManorAttic" => [5, 4],
        _ => [6, 7],
    }
}
pub(super) fn organ(k: &mut Kit<'_>) {
    let d = manor_donor(k);
    underlay(k, 6, 4, d);
    fit(k, Asset::Organ, [0.15, 15.85, 0.2, 15.8], 33.5);
}
pub(super) fn clock(k: &mut Kit<'_>) {
    let d = manor_donor(k);
    underlay(k, 2, 4, d);
    fit(k, Asset::Clock, [0.45, 15.55, 1.3, 7.4], 29.5);
}
pub(super) fn cabinet(k: &mut Kit<'_>) -> bool {
    // Only the actual illustrated reading nooks accept the library cabinet
    // with reference volumes and reading lamp. Dishes/looms need their own
    // exact source top, rather than repeating the same furnished drawer.
    if !matches!(
        (plans()[k.plot.plan].map.as_str(), k.plot.x, k.plot.z),
        ("MnDuluthManorHall", 4, 4) | ("MnDuluthManorGallery", 6, 12)
    ) {
        return false;
    }
    let d = manor_donor(k);
    underlay(k, 2, 2, d);
    fit(k, Asset::Cabinet, [0.4, 15.6, 1.0, 15.0], 14.0);
    true
}
pub(super) fn sofa(k: &mut Kit<'_>) {
    underlay(k, 4, 2, [8, 9]);
    fit(k, Asset::Sofa, [0.15, 15.85, 0.6, 15.4], 12.0);
}

pub(super) fn heal(k: &mut Kit<'_>) {
    underlay(k, 2, 2, [6, 3]);
    fit(k, Asset::Healing, [0.15, 15.85, 0.1, 8.4], 29.0);
}
pub(super) fn service(k: &mut Kit<'_>, lobby: bool) {
    let (w, donor) = if lobby { (4, [15, 5]) } else { (6, [6, 3]) };
    underlay(k, w, 1, donor);
    fit(k, Asset::Service, [0.1, 15.9, 0.35, 15.65], 9.5);
}
pub(super) fn link_console(k: &mut Kit<'_>, mode: &str) {
    let (a, h, rows) = match mode {
        "link-trade" => (Asset::Trade, 20., 4),
        "link-time" => (Asset::Archive, 24., 4),
        _ => (Asset::Battle, 23., 2),
    };
    underlay(k, 8, rows, [10, 6]);
    fit(k, a, [0.30, 15.70, 0.6, 15.4], h);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sculpted_signature_models_parse_and_fit_native_bounds() {
        for a in [
            Asset::Organ,
            Asset::Clock,
            Asset::Cabinet,
            Asset::Sofa,
            Asset::Healing,
            Asset::Service,
            Asset::Trade,
            Asset::Battle,
            Asset::Archive,
            Asset::ChampionElevation,
            Asset::Forge,
            Asset::Switchgear,
            Asset::OperationsDesk,
            Asset::OperationsRelay,
            Asset::OperationsIsolator,
            Asset::ArtGlass,
            Asset::Fireplace,
            Asset::StairUp,
            Asset::StairDown,
            Asset::Dining,
            Asset::Ecg,
            Asset::Cot,
            Asset::TestBench,
            Asset::Fabrication,
            Asset::Logging,
            Asset::Mill,
            Asset::RiverArchive,
            Asset::Exchanger,
            Asset::IntakePipe,
            Asset::Condenser,
            Asset::RotaryDistributor,
        ] {
            let mut surface = crate::mesh::SurfaceMeshData::default();
            asset(a).append_fitted(&mut surface, [3., 11., 4., 14.], 0.06, 12.);
            assert!(surface.indices.len() > 5000);
            assert!(
                surface
                    .positions
                    .iter()
                    .all(|p| p.iter().all(|v| v.is_finite())
                        && (2.999..=11.001).contains(&p[0])
                        && (0.059..=12.061).contains(&p[1])
                        && (3.999..=14.001).contains(&p[2]))
            );
            assert!(
                surface
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < surface.positions.len())
            );
            assert_eq!(surface.positions.len(), surface.colors.len());
        }
    }
}

pub(super) fn champion_elevation(k: &mut Kit<'_>) {
    fit(k, Asset::ChampionElevation, [0., 16., 12.3, 15.98], 30.);
}
pub(super) fn forge(k: &mut Kit<'_>) {
    fit(k, Asset::Forge, [0.2, 15.8, 0.2, 15.8], 24.0);
}
pub(super) fn operations_desk(k: &mut Kit<'_>) {
    fit(k, Asset::OperationsDesk, [0.15, 15.85, 0.35, 15.75], 22.0);
}
pub(super) fn operations_relay(k: &mut Kit<'_>) {
    fit(k, Asset::OperationsRelay, [0.35, 15.65, 0.4, 15.6], 25.0);
}
pub(super) fn operations_isolator(k: &mut Kit<'_>) {
    fit(k, Asset::OperationsIsolator, [0.35, 15.65, 0.4, 15.6], 15.5);
}
pub(super) fn switchgear(k: &mut Kit<'_>) {
    underlay(k, 2, 2, [10, 16]);
    fit(k, Asset::Switchgear, [0.3, 15.7, 0.4, 15.6], 19.);
}

pub(super) fn art_glass(k: &mut Kit<'_>) {
    fit(k, Asset::ArtGlass, [0.1, 15.9, 12.5, 15.98], 27.6);
}
pub(super) fn fireplace(k: &mut Kit<'_>) {
    underlay(k, 4, 2, [6, 7]);
    fit(k, Asset::Fireplace, [0.1, 15.9, 0.3, 15.8], 26.);
}
pub(super) fn stair_head(k: &mut Kit<'_>, up: bool) {
    fit(
        k,
        if up { Asset::StairUp } else { Asset::StairDown },
        [0.10, 15.9, 0.3, 15.8],
        26.0,
    );
}
pub(super) fn manor_dining(k: &mut Kit<'_>) {
    underlay(k, 4, 4, [6, 7]);
    fit(k, Asset::Dining, [0.4, 15.6, 0.4, 15.6], 12.);
}

pub(super) fn field_fixture(
    k: &mut Kit<'_>,
    slot: city_fixtures::Kind,
    w: usize,
    h: usize,
    donor: [usize; 2],
) {
    use city_fixtures::Kind;
    let (a, hi) = match slot {
        Kind::Ecg => (Asset::Ecg, 21.),
        Kind::Cot => (Asset::Cot, if plans()[k.plot.plan].map == "MnMinneapolisPulseLab" { 10.5 } else { 13. }),
        Kind::TestBench => (Asset::TestBench, 19.),
        Kind::Fabrication => (Asset::Fabrication, 22.),
        Kind::Logging => (Asset::Logging, 15.),
        Kind::Mill => (Asset::Mill, 15.),
        Kind::RiverArchive => (Asset::RiverArchive, 12.),
        _ => return, // Source-exact clinical/quality stations have their own physical kit.
    };
    underlay(k, w, h, donor);
    fit(k, a, [0.2, 15.8, 0.4, 15.6], hi);
}

pub(super) fn boundary_fixture(k: &mut Kit<'_>, kind: boundary_plant::Kind) {
    use boundary_plant::Kind;
    let (a, hi) = match kind {
        Kind::Exchanger => (Asset::Exchanger, 14.),
        Kind::IntakePipe => (Asset::IntakePipe, 9.5),
        Kind::Condenser => (Asset::Condenser, 18.),
        Kind::RotaryDistributor => (Asset::RotaryDistributor, 9.5),
    };
    fit(k, a, [0.15, 15.85, 0.15, 15.85], hi);
}
