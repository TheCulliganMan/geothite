//! Work clothes for the people posted along Minnesota's roads and waterways.
//! Each partner keeps a distinct uniform across conversations and shifts.

use crystal_core::map::ObjectEvent;
use crystal_render_api::northstar_cast::Design;

// Each post has its own silhouette. Keep the two partners recognizable from
// behind as well, with different hair, coats and shoulder trim.
use crystal_render_api::northstar_cast::POST_CITY as CITY;

use crystal_render_api::northstar_cast::POST_PATROL as PATROL;

use crystal_render_api::northstar_cast::POST_RANGER as RANGER;

use crystal_render_api::northstar_cast::POST_LAKE as LAKE;

use crystal_render_api::northstar_cast::POST_HARBOR as HARBOR;

use crystal_render_api::northstar_cast::POST_RAIL as RAIL;

use crystal_render_api::northstar_cast::POST_TRAIL as TRAIL;

use crystal_render_api::northstar_cast::POST_WORKS as WORKS;

// Blue crystal insignia distinguish the agents from the public wardens.
// Three of them share the same operations room.
use crystal_render_api::northstar_cast::POST_ICE as ICE;

pub(super) fn look(map: &str, actor: &ObjectEvent) -> Option<&'static Design> {
    let id = actor.object_identifier.as_deref().unwrap_or(&actor.script);
    // Several naturalists use a shared villager bank. Match the named person
    // here so the same bank still supplies ordinary neighbors elsewhere.
    match actor.script.as_str() {
        "MnDevilsKettleRanger" | "MN_DULUTH_X_HILLRANGER_F1_HOST" => return Some(&RANGER[0]),
        "MnElyRanger" => return Some(&RANGER[1]),
        "MnFallsTrailWarden" => return Some(&TRAIL[0]),
        _ => {}
    }
    match id {
        "BWS_GRANITE_RETURN_RANGER" | "MN_R20_RANGER" => return Some(&RANGER[0]),
        "BWS_QUIET_RETURN_RANGER" | "MN_ML_PARK_RANGER" => return Some(&RANGER[1]),
        "MN_ICE_RANGER_MARA" => return Some(&TRAIL[1]),
        "MN_R14_BRIDGE_KEEPER" | "MN_R10_ROAD_KEEPER" => return Some(&WORKS[1]),
        _ if actor.sprite != "SPRITE_OFFICER" => return None,
        _ => {}
    }
    if id.starts_with("MN_ICE_HQ_") || id.starts_with("MN_ICE_ARC_INTAKE_") {
        return Some(match id {
            // These roving operatives carry their own radio and wear the
            // field uniform shown in their portrait.
            "MN_ICE_HQ_CARGO_SEARCH" | "MN_ICE_HQ_RELAY_PATROL" => return None,
            "MN_ICE_HQ_OPERATIONS_PATROL" => &ICE[2],
            "MN_ICE_HQ_CARGO_MANIFEST" | "MN_ICE_HQ_WORKSHOP" | "MN_ICE_HQ_DISPATCH"
            | "MN_ICE_HQ_ARCHIVE" | "MN_ICE_HQ_ESCORT" | "MN_ICE_ARC_INTAKE_RECORDS" => &ICE[1],
            _ => &ICE[0],
        });
    }
    // Object names survive script rewrites, new shifts and changes of facing.
    let (station, partner) = id.rsplit_once('_')?;
    let crew = match station {
        "MN_MP_EAST_WARDEN" | "MN_ST_PAUL_FAIR_GUARD" | "MN_BOUNDARY_LEAGUE_GUARD" => &CITY,
        "MN_MP_NORTH_WARDEN" | "MN_RC_PRAIRIE_WARDEN" | "MNCOHESIONBEMIDJINORTH"
        | "MNCOHESIONBRAINERDEAST" | "MN_GRAND_RAPIDS_WEST_GUARD" => &PATROL,
        "MN_BEMIDJI_WEST_WARDEN" | "MN_BOUNDARY_VOYAGEURS_GUARD" | "MNCOHESIONITASCAWEST"
        | "MNCOHESIONBRAINERDWEST" | "MN_W_TRAIL_WARDEN" | "BWS_PENDING_GATE" => &RANGER,
        "MN_BRAINERD_NORTH_WARDEN" | "MN_LEECH_NORTH_WARDEN" | "MN_MK_RIVER_WARDEN" => &LAKE,
        "MN_DULUTH_SHORE_GUARD" | "MNCOHESIONMARAISWEST" => &HARBOR,
        "MN_BOUNDARY_GUNFLINT_GUARD" | "MNCOHESIONMARAISEAST" | "MN_SC_NORTH_WARDEN" => &TRAIL,
        "MN_DULUTH_RANGE_GUARD" | "MN_BEMIDJI_EAST_WARDEN" | "MN_GRAND_RAPIDS_EAST_GUARD" => &WORKS,
        _ => return individual(map, id),
    };
    Some(&crew[usize::from(matches!(partner, "SOUTH" | "EAST" | "B"))])
}

fn individual(map: &str, id: &str) -> Option<&'static Design> {
    Some(match id {
        "MN_BEMIDJI_OFFICER" | "MN_ST_PAUL_RECORDS_OFFICER" => &CITY[1],
        "MN_R05_WARDEN" | "MN_DULUTH_NORTH_GUARD" => &PATROL[0],
        "MN_BOUNDARY_BORDER_RANGER" | "MN_R06_CAMP_WARDEN" => &RANGER[0],
        "MN_BOUNDARY_ADMISSION_RANGER" | "MN_BRAINERD_RANGER" => &RANGER[1],
        "MN_DETROIT_BEACH_WARDEN" | "MN_R07_WARDEN" | "MN_R16_RIVER_WARDEN" => &LAKE[0],
        "MN_DETROIT_LAKE_RANGER" | "BWS_REED_RETURN_RANGER" => &LAKE[1],
        "MN_DULUTH_BRIDGE_KEEPER" => &HARBOR[0],
        "MN_R18_DOCK_RANGER" => &HARBOR[1],
        "MN_R04_BRIDGE_KEEPER" => &WORKS[0],
        "MN_R10_SURVEY_WALKER" => &WORKS[1],
        "MN_R09_RAIL_KEEPER" | "MN_ST_PAUL_GLACIER_CONDUCTOR" | "MN_STAPLES_CONDUCTOR" => &RAIL[0],
        "MN_WINONA_STATION_CONDUCTOR" | "MN_ST_CLOUD_GLACIER_CONDUCTOR"
        | "MN_DETROIT_GLACIER_CONDUCTOR" => &RAIL[1],
        "MN_R17_ROUTE_RANGER" | "MN_FALLS_RANGER" => &TRAIL[0],
        "MN_R20_FALLS_WARDEN" | "MN_R08_TRAIL_WARDEN" => &TRAIL[1],
        _ if map.starts_with("MnR") && id.ends_with("_WARDEN") => &RANGER[0],
        // Named story actors such as Voss keep their trainer designs.
        _ => return None,
    })
}
