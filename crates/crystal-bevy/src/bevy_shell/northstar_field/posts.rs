//! Work clothes for the people posted along Minnesota's roads and waterways.
//! Each partner keeps a distinct uniform across conversations and shifts.

use crystal_core::map::ObjectEvent;
use crystal_render_api::northstar_cast::{Cut, Design, Hair, Hat, Mark, field_design};

// Each post has its own silhouette. Keep the two partners recognizable from
// behind as well, with different hair, coats and shoulder trim.
const CITY: [Design; 2] = [
    field_design(
        "mn_duty_city_a", false, [1.45, 1.05],
        [0xe69663, 0x2c2230, 0x3b5291, 0x202e4f, 0x6aa5cd, 0xffc336, 0x222638],
        (Hair::Crop, Hat::Visor, Cut::Police, Mark::Badge),
    ),
    field_design(
        "mn_duty_city_b", true, [1.41, 1.03],
        [0xa15a39, 0x302137, 0x185777, 0x192e46, 0xafe4e4, 0xf5ca55, 0x312b37],
        (Hair::Bun, Hat::Visor, Cut::Police, Mark::Badge),
    ),
];

const PATROL: [Design; 2] = [
    field_design(
        "mn_duty_patrol_a", true, [1.40, 1.00],
        [0xf0a77c, 0x703533, 0x8c2842, 0x442638, 0xd9b785, 0x7a182e, 0x402635],
        (Hair::Pony, Hat::Alpine, Cut::Police, Mark::Radio),
    ),
    field_design(
        "mn_duty_patrol_b", false, [1.46, 1.07],
        [0x874536, 0x282337, 0xb54046, 0x422741, 0xb9977d, 0x5e2332, 0x231e32],
        (Hair::Wave, Hat::Alpine, Cut::Police, Mark::Radio),
    ),
];

const RANGER: [Design; 2] = [
    field_design(
        "mn_duty_ranger_a", false, [1.38, 1.08],
        [0xde8d58, 0xcac2af, 0x206543, 0x334636, 0xc68e4d, 0xe7b756, 0x663731],
        (Hair::Fringe, Hat::Straw, Cut::Jacket, Mark::Mustache),
    ),
    field_design(
        "mn_duty_ranger_b", true, [1.36, 0.96],
        [0xb4694b, 0x352437, 0x348059, 0x203c35, 0xe9bf73, 0xc88238, 0x582f2c],
        (Hair::Braids, Hat::Straw, Cut::Jacket, Mark::Badge),
    ),
];

const LAKE: [Design; 2] = [
    field_design(
        "mn_duty_lake_a", true, [1.40, 1.00],
        [0xf7b077, 0x813239, 0x136981, 0x124369, 0xead9a2, 0xf25c29, 0x2d3850],
        (Hair::Bob, Hat::Bucket, Cut::Vest, Mark::Badge),
    ),
    field_design(
        "mn_duty_lake_b", false, [1.39, 1.06],
        [0x9a5138, 0x352138, 0x124974, 0x293554, 0x58c8c3, 0xff9733, 0x1c3044],
        (Hair::Shag, Hat::Bucket, Cut::Vest, Mark::Badge),
    ),
];

const HARBOR: [Design; 2] = [
    field_design(
        "mn_duty_harbor_a", false, [1.46, 1.05],
        [0xe29765, 0xaaa6a9, 0x203c6c, 0x182f4f, 0x85d1ef, 0xed5654, 0x1d2334],
        (Hair::Wave, Hat::Sailor, Cut::Peacoat, Mark::Beard),
    ),
    field_design(
        "mn_duty_harbor_b", true, [1.38, 1.01],
        [0x84412f, 0x31203a, 0x31668a, 0x25294a, 0xffe1c4, 0xcf334d, 0x252035],
        (Hair::Puffs, Hat::Sailor, Cut::Peacoat, Mark::Earrings),
    ),
];

const RAIL: [Design; 2] = [
    field_design(
        "mn_duty_rail_a", true, [1.39, 1.00],
        [0xcf7546, 0x302335, 0x463176, 0x2b2446, 0xc3ada2, 0xdc4350, 0x331d36],
        (Hair::Bun, Hat::Cap, Cut::Blazer, Mark::Badge),
    ),
    field_design(
        "mn_duty_rail_b", false, [1.43, 1.07],
        [0xffbf8f, 0x6d4541, 0x273665, 0x25223c, 0xa2c7d2, 0xaa2537, 0x2e2636],
        (Hair::Windswept, Hat::Cap, Cut::Blazer, Mark::Spectacles),
    ),
];

const TRAIL: [Design; 2] = [
    field_design(
        "mn_duty_trail_a", false, [1.44, 1.06],
        [0xad603d, 0x302636, 0x116268, 0x233548, 0x82d8cf, 0xe95731, 0x624331],
        (Hair::Shag, Hat::Knit, Cut::Coat, Mark::Badge),
    ),
    field_design(
        "mn_duty_trail_b", true, [1.42, 0.99],
        [0xe5956e, 0x613039, 0x2777ad, 0x313952, 0xeff8ea, 0xffb131, 0x5e3031],
        (Hair::Pony, Hat::Knit, Cut::Coat, Mark::Badge),
    ),
];

const WORKS: [Design; 2] = [
    field_design(
        "mn_duty_works_a", true, [1.37, 1.04],
        [0x914b35, 0x282232, 0xd44a29, 0x2f3f56, 0x395376, 0xffcc32, 0x432c28],
        (Hair::Braids, Hat::Hardhat, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_duty_works_b", false, [1.44, 1.06],
        [0xffb782, 0xa34b2f, 0x315e89, 0x313048, 0xca4922, 0xffaf2b, 0x603a33],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Mustache),
    ),
];

// Blue crystal insignia distinguish the agents from the public wardens.
// Three of them share the same operations room.
const ICE: [Design; 3] = [
    field_design(
        "mn_duty_ice_a", false, [1.38, 1.03],
        [0xffbc8b, 0x68392d, 0x335ecb, 0x234b9a, 0x293974, 0x93e4ff, 0x203968],
        (Hair::Crop, Hat::Band, Cut::Jacket, Mark::Radio),
    ),
    field_design(
        "mn_duty_ice_b", false, [1.40, 1.00],
        [0xbc714b, 0x25213a, 0x293862, 0x202d4b, 0x4d60ab, 0x89dbfe, 0x21305c],
        (Hair::Fringe, Hat::Band, Cut::Jacket, Mark::Radio),
    ),
    field_design(
        "mn_duty_ice_c", false, [1.47, 1.10],
        [0xdf9563, 0x8c8182, 0x485394, 0x2f355a, 0x202951, 0x95d2eb, 0x1c2948],
        (Hair::Windswept, Hat::Band, Cut::Jacket, Mark::Radio),
    ),
];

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
