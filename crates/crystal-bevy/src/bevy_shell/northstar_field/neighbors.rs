//! Field wardrobe for civilian roles that share a walking sheet. The map
//! script stays with a resident across movement, camera changes and saves.

use crystal_core::map::ObjectEvent;
use crystal_render_api::northstar_cast::{Cut, Design, Hair, Hat, Mark, field_design};

pub(super) fn look(base: &Design, map: &str, object: &ObjectEvent) -> Option<&'static Design> {
    if !map.starts_with("Mn") || !base.source.starts_with("mn_resident_") {
        return None;
    }
    let script = object.script.as_str();
    let source = if map == "MnStateFairgrounds"
        && let Some(ticket) = script.strip_prefix("MnFairMazeGuest")
    {
        fair_guest(base.source, ticket.parse().ok()?)?
    } else {
        // The FieldHM wrapper changes the conversation entry point only.
        occupation(script.strip_suffix("FieldHM").unwrap_or(script))?
    };
    NEIGHBORS.iter().find(|d| d.source == source && d.female == base.female)
}

// The fair reuses eight sheets in order along its paths. Break the repeated
// line of matching hats with the guest's permanent number on the map. Keep
// the original drawing in the rotation for subjects like the grandparents.
fn fair_guest(base: &str, ticket: u16) -> Option<&'static str> {
    let row = ticket.checked_sub(1)? / 8;
    let choices = match base {
        "mn_resident_youngster" => [
            "mn_local_runner", "mn_local_camper", "mn_local_apprentice",
        ],
        "mn_resident_lass" => [
            "mn_local_ribbon", "mn_local_nature_kid", "mn_local_school_kid",
        ],
        "mn_resident_pokefan_m" => [
            "mn_local_spectator", "mn_local_walker", "mn_local_traveler",
        ],
        "mn_resident_pokefan_f" => [
            "mn_local_daytripper", "mn_local_fairgoer", "mn_local_birder",
        ],
        "mn_resident_teacher" => [
            "mn_local_birder", "mn_local_daytripper", "mn_local_fairgoer",
        ],
        "mn_resident_fisher" => [
            "mn_local_traveler", "mn_local_spectator", "mn_local_naturalist",
        ],
        "mn_resident_granny" if row % 2 == 0 => return Some("mn_local_grandmother"),
        "mn_resident_super_nerd" if row % 3 == 0 => return Some("mn_local_naturalist"),
        "mn_resident_super_nerd" if row % 3 == 2 => return Some("mn_local_walker"),
        _ => return None,
    };
    Some(choices[usize::from(row % 3)])
}

fn occupation(script: &str) -> Option<&'static str> {
    Some(match script {
        // Studios, libraries and print shops.
        "MnDuluth_MN_DULUTH_ISLAND_ARTIST"
        | "MnGrandMaraisPainter"
        | "MnGrandMaraisArtistHouseArtist"
        | "MN_ST_CLOUD_OVERLOOK_ARTIST"
        | "MN_MP_NORTH_ARTIST"
        | "MN_MP_ARTSSTUDIO_HOST" => "mn_local_painter",
        "MN_DULUTH_X_POTTERYHOUSE_F1_HOST" => "mn_local_potter",
        "MN_MP_INTERIOR_PATTERN_MAKER" => "mn_local_stitcher",
        "MN_MP_INTERIOR_PRINT_APPRENTICE" => "mn_local_typesetter",
        "MN_MP_PRINTSHOP_HOST" | "MN_DL_INTERIOR_SAIL_MENDER" | "MnFairCraftVendor" => {
            "mn_local_printer"
        }
        "MN_MP_PATTERNSTUDIO_HOST"
        | "MN_MP_TOOLWORKSHOP_HOST"
        | "MN_DULUTH_X_TOOLEXCHANGE_F1_HOST"
        | "MnDuluthHarborWorkshop_MN_DULUTH_WORKSHOP_KEEPER"
        | "MN_R02_TOOL_KEEPER"
        | "MN_SPX_FAIRCRAFTHOUSE_HOST"
        | "MN_SPX_LOWERTOWNCRAFTS_HOST"
        | "MN_SPX_EASTWORKSHOP_HOST"
        | "MnFairWoodworker" => "mn_local_artisan",
        "MN_BEMIDJI_CLINIC_READER"
        | "MN_BRAINERD_CLINIC_READER"
        | "MN_ST_CLOUD_CLINIC_READER"
        | "MN_DULUTH_X_READINGHALL_F1_HOST"
        | "MN_FALLS_LIBRARIAN"
        | "MN_SMALL_INTERIOR_LEECH_DIARY_READER"
        | "MN_MP_COMMUNITYLIBRARY_HOST"
        | "MN_SP_INTERIOR_LIBRARY_READER" => "mn_local_reader",
        "MN_DULUTH_X_UNION_READER"
        | "MN_DL_INTERIOR_CHART_READER"
        | "MN_LEECH_SHORE_DIARIST"
        | "MN_MP_BOOKBINDER_HOST"
        | "MN_SPX_ARCHIVEANNEX_HOST"
        | "MN_SPX_ARCHIVE_HOST"
        | "MN_SPX_CAPITOLLIBRARY_HOST"
        | "MN_SPX_WESTSEVENTHBOOKS_HOST"
        | "MN_SPX_SUMMIT_READER"
        | "MN_SP_INTERIOR_PRESS_READER" => "mn_local_archivist",

        // Beds, kitchens, farm stands and concessions.
        "MN_DULUTH_X_HILLSIDEHOSTEL_F1_HOST"
        | "MN_DULUTH_X_LOOKOUTLODGE_F1_HOST"
        | "MN_MP_RIVERINN_HOST"
        | "MN_SPX_SOUTHLANDINGINN_HOST"
        | "MnFairShowHost" => "mn_local_innkeeper",
        "MN_DL_INTERIOR_HOSTEL_COOK"
        | "MN_DL_INTERIOR_TERRACE_BAKER"
        | "MN_DL_INTERIOR_KITCHEN_VOLUNTEER"
        | "MN_MP_COMMUNITYKITCHEN_HOST"
        | "MnFairKettleVendor"
        | "MnFairCurdsVendor"
        | "MnFairMilkVendor" => "mn_local_baker",
        "MN_DULUTH_X_COMMUNITYKITCHEN_F1_HOST"
        | "MN_SHORE_SMOKER"
        | "MN_SPX_WESTSEVENTHBAKERY_HOST"
        | "MN_SPX_LOWERTOWNCAFE_HOST"
        | "MN_SPX_FAIRFOODHALL_HOST"
        | "MN_SP_INTERIOR_SUPPER_VOLUNTEER" => "mn_local_cook",
        "MN_MP_MARKET_SNACK"
        | "MN_SPX_FAIRBERRYSNACK_HOST"
        | "MnFairCornVendor"
        | "MnFairPretzelVendor"
        | "MnFairGardenSnack"
        | "MnFairPickleVendor" => "mn_local_snack_vendor",
        "MN_MP_MARKET_BERRY"
        | "MN_MP_SOUTHMARKET_CLERK"
        | "MN_MP_NORTH_LOOP_VENDOR"
        | "MnFairProduceVendor"
        | "MnFairOrchardVendor" => "mn_local_orchardist",
        "MN_DETROIT_CLINIC_GARDENER"
        | "MN_DL_INTERIOR_POINT_GARDENER"
        | "MN_MK_GARDENER"
        | "MN_MP_GARDENFLAT_HOST"
        | "MN_MP_LAKE_GARDENER"
        | "MN_MOORHEAD_GARDENER"
        | "MN_ST_PAUL_GARDENER"
        | "MN_SP_INTERIOR_CITY_GARDENER"
        | "MN_DULUTH_X_HILLGARDENHOUSE_F1_HOST" => "mn_local_gardener",
        "MN_R02_NURSERY_HAND"
        | "MN_MOORHEAD_SHOP_GARDENER"
        | "MN_MP_GREENHOUSE_HOST"
        | "MN_MP_GARDENSHOP_CLERK"
        | "MN_SPX_FAIRGARDENSTAND_HOST"
        | "MN_SPX_STREETGARDENHOUSE_HOST"
        | "MN_SP_INTERIOR_CROP_GROWER" => "mn_local_grower",
        "MN_DL_INTERIOR_HILL_SEED_SAVER"
        | "MN_R16_SEED_GROWER"
        | "MnFairBerryGrower"
        | "MnFairSeedExhibitor"
        | "MnFairHoneyVendor" => "mn_local_seed_saver",

        // Dispatch, transit, heavy industry and shops.
        "MN_MP_MILLWRIGHT" => "mn_local_shift_lead",
        "MN_MP_COURIERSDESK_HOST"
        | "MN_STAPLES_PARCEL_CLERK"
        | "MN_SPX_FAIRFESTIVALMAIL_HOST"
        | "MN_SPX_FREIGHTOFFICE_HOST" => "mn_local_courier",
        "MN_WINONA_STATION_PORTER"
        | "MN_DETROIT_STATION_PORTER"
        | "MN_DL_INTERIOR_CARGO_CHECKER"
        | "MN_DETROIT_STATION_STEWARD"
        | "MN_ST_CLOUD_DEPOT_GUIDE" => "mn_local_porter",
        "MN_DULUTH_X_CARGOOFFICE_F1_HOST"
        | "MN_DULUTH_X_OREWAREHOUSE_F1_HOST"
        | "MN_DULUTH_X_LINCOLN_LOADER"
        | "MN_GR_WORKER"
        | "MN_ST_CLOUD_STONECUTTER"
        | "MN_GR_REPAIRER"
        | "MN_FALLS_PLOW_DRIVER"
        | "MN_MOORHEAD_LEVEE_HELPER"
        | "MN_MP_MILLWORKERSHOUSE_HOST"
        | "MN_R02_DRAIN_KEEPER"
        | "MnGrandMaraisTrailWorker"
        | "MnTaleWorker" => "mn_local_millwright",
        "MN_DULUTH_X_DOCKSUPPLIES_F1_HOST"
        | "MN_DULUTH_X_HILLSUPPLIES_F1_HOST"
        | "MN_DULUTH_X_LAKEOUTFITTER_F1_HOST"
        | "MN_DULUTH_X_POINTOUTFITTER_F1_HOST"
        | "MN_MP_SUPPLYCOOP_CLERK"
        | "MN_MP_MARKET_TRAIL"
        | "MN_MP_DEPT_3_CLERK"
        | "MN_BRAINERD_OUTFITTER"
        | "MN_BRAINERD_GEAR_KEEPER"
        | "MN_SPX_RIVERSIDESUPPLIES_HOST"
        | "MnFairSupplyVendor" => "mn_local_outfitter",
        "MN_MP_DEPT_2_CLERK" | "MN_SPX_EXCHANGE_MEDICINE" => "mn_local_pharmacist",
        "MN_MP_DEPT_1_CLERK" | "MN_SPX_EXCHANGE_BALLS" | "MnFairBallVendor" => {
            "mn_local_ball_clerk"
        }
        "MN_MP_DEPT_5_CLERK" | "MN_SPX_SUMMITMOVESTUDYHOUSE_HOST" => "mn_local_tm_clerk",

        // Shoreline jobs and fishing spots. Keep both Duluth piers distinct.
        "MnDuluthFloatingFisher1"
        | "MN_BRAINERD_FISHER"
        | "MN_DETROIT_DOCK_ANGLER"
        | "MN_LEECH_SHORE_FISHER"
        | "MN_ML_PARK_ANGLER"
        | "MN_R06_LAKE_ANGLER"
        | "MN_R08_FISHER" => "mn_local_angler",
        "MN_MP_LAKE_FISHER" => "mn_local_lake_fisher",
        "MnDuluthFloatingFisher2"
        | "MN_BEMIDJI_PIER_FISHER"
        | "MN_R03_ANGLER"
        | "MN_R05_FISHER"
        | "MN_ST_PAUL_RIVER_FISHER" => "mn_local_fly_fisher",
        "MnGrandMaraisKeeper"
        | "MnR11Keeper"
        | "MnGrandMaraisHarborMaster"
        | "MN_SPLIT_ROCK_SHORE_GRANDPA" => "mn_local_keeper",
        "MN_DULUTH_X_BOATBUILDER_F1_HOST"
        | "MN_DULUTH_X_BOATCLUB_F1_HOST"
        | "MN_SPX_BOATCOOP_HOST"
        | "MN_MP_INTERIOR_BOAT_VOLUNTEER"
        | "MN_SP_INTERIOR_BOAT_MEMBER"
        | "MnCanoeShopOwner" => "mn_local_shipwright",
        "MnDuluth_MN_DULUTH_HARBOR_WORKER"
        | "MN_BOUNDARY_DOCKHAND"
        | "MN_DULUTH_X_DOCK_HAND"
        | "MN_SPLIT_ROCK_DECKHAND"
        | "MnPepinDock"
        | "MnPepinOperator" => "mn_local_deckhand",
        "MN_INTERIOR_CABIN_PADDLER"
        | "MN_MARAIS_GATE_PADDLER"
        | "MN_DETROIT_CANOE_HOST"
        | "MN_ML_PARK_BOATER"
        | "MN_BOUNDARY_PORTAGE_GUIDE" => "mn_local_canoeist",
        "MN_DULUTH_X_MARITIMECOOP_F1_HOST"
        | "MN_DULUTH_X_SAILORCLUB_F1_HOST"
        | "MnDuluthHarborHouse_MN_DULUTH_HARBOR_HOST"
        | "MN_GR_RIVER_WATCHER"
        | "MN_MOORHEAD_GAUGE_KEEPER"
        | "MN_R18_WATCH_REED"
        | "MN_ST_CLOUD_RIVER_WATCHER"
        | "MN_W_RIVER_WATCHER" => "mn_local_riverwatch",

        // Science, clinics and the outdoor classroom.
        "MnFossilBluff"
        | "MnRochesterFossilLabAssistant"
        | "MN_R09_ORE_GEOLOGIST"
        | "MN_R13_GEOLOGIST"
        | "MN_MP_FOUNDRYMUSEUM_HOST" => "mn_local_geologist",
        "MN_R14_BOTANIST"
        | "MN_R17_OLD_PINES_WATCHER"
        | "MN_INTERIOR_R17_LICHEN_READER"
        | "MnFenObserver" => "mn_local_botanist",
        "MN_BOUNDARY_SURVEY_ASSISTANT"
        | "MN_SP_INTERIOR_SURVEY_VOLUNTEER"
        | "MN_DL_INTERIOR_WEATHER_READER"
        | "MN_HARBOR_RECEIVER"
        | "MnBasinSurveyor" => "mn_local_surveyor",
        "MN_R03_BIRDWATCHER"
        | "MN_R12_N02"
        | "MN_R17_MARSH_WATCHER"
        | "MN_ITASCA_OBSERVER"
        | "MnGrandMaraisBirdWatcher" => "mn_local_birder",
        "MN_R10_GALLERY_READER"
        | "MN_R13_BIRD_WATCHER"
        | "MN_R14_MARSH_WATCHER"
        | "MN_R19_OAK_READER"
        | "MN_MP_RIVERNATURALIST_HOST" => "mn_local_naturalist",
        "MN_MP_ARRIVAL_GUIDE"
        | "MN_MP_ARRIVALINFO_HOST"
        | "MN_MP_CEDAR_GUIDE"
        | "MN_RC_CITY_GUIDE"
        | "MN_W_TRAIL_GUIDE"
        | "MN_R01_BLUFF_WALKER"
        | "MN_R14_TRAIL_GUIDE"
        | "MN_R20_BORDER_GUIDE"
        | "MnFairWelcome"
        | "MnFairNorthVolunteer" => "mn_local_guide",
        "MN_FALLS_NIGHT_SKIER" | "MN_ELY_SKI_TRAINER" | "MnRainySkiGuide" => "mn_local_skier",
        "MN_R12_N03" | "MN_R12_N04" | "MN_R11_N05" | "MN_R17_HUT_KEEPER"
        | "MN_ICE_WARMING_KEEPER" => "mn_local_winter_hiker",
        "MN_R11_N01"
        | "MN_R11_N04"
        | "MN_R07_LAKE_WALKER"
        | "MN_BEMIDJI_LAKE_WALKER"
        | "MN_MP_INTERIOR_LAKE_WALKER"
        | "MN_WINONA_STATION_PADDLER"
        | "MN_ST_PAUL_DEPOT_PASSENGER"
        | "MN_DETROIT_STATION_TRAVELER" => "mn_local_daytripper",
        "MN_MP_MUSEUM_VISITOR" => "mn_local_daytripper",
        "MN_MP_BATTLE_CLUB_FAN" => "mn_local_spectator",
        "MN_MP_PARK_WITNESS" => "mn_local_traveler",
        "MN_MP_SOUTH_PARK_GUIDE" => "mn_local_runner",
        "MN_R01_HOLLOW_GUIDE"
        | "MN_R03_CAVE_WALKER"
        | "MN_R05_CUT_WALKER"
        | "MN_R09_QUARRY_GUIDE"
        | "MN_INTERIOR_R20_CLEFT_SCOUT"
        | "MN_DULUTH_X_QUARRYPRACTICE_F1_HOST" => "mn_local_spelunker",
        "MN_BEMIDJI_CLINIC_WALKER"
        | "MN_BRAINERD_CLINIC_WALKER"
        | "MN_ST_CLOUD_CLINIC_WALKER"
        | "MN_DL_INTERIOR_BEACHCOMBER"
        | "MN_ITASCA_TRAIL_WALKER"
        | "MN_MP_NORTH_GUIDE"
        | "MN_MP_UPPER_BRIDGE_GUIDE"
        | "MN_STAPLES_JUNCTION_WALKER"
        | "MnElyShorePassTrailGuide" => "mn_local_walker",
        "MN_DETROIT_CLINIC_PATIENT"
        | "MnDuluthPokecenter1F_MN_DULUTH_CLINIC_PATIENT"
        | "MN_GR_CLINIC_PATIENT"
        | "MN_MP_CLINIC_PATIENT"
        | "MN_SMALL_INTERIOR_LEECH_CARE_VISITOR"
        | "MN_MOORHEAD_CLINIC_VOLUNTEER"
        | "MN_ST_PAUL_CLINIC_FISHER"
        | "MN_ST_CLOUD_STATION_PASSENGER" => "mn_local_traveler",
        "MN_ICE_CAPTIVE_DISPATCHER"
        | "MN_MP_RESCUED_DISPATCHER" => "mn_local_dispatcher",

        // Children keep the short frame and stride, even in heavy boots.
        "MN_MP_LIBRARY_READER"
        | "MN_MP_LIBRARY_QUIET_READER"
        | "MN_SMALL_INTERIOR_BEMIDJI_NOTEBOOK"
        | "MN_DL_INTERIOR_READING_CHILD"
        | "MN_DL_INTERIOR_LETTER_WRITER"
        | "MN_DL_INTERIOR_ICE_NOTEBOOK"
        | "MN_DL_INTERIOR_LOOKOUT_SKETCHER"
        | "MN_MP_INTERIOR_BINDING_APPRENTICE"
        | "MN_SP_INTERIOR_BOOK_READER"
        | "MN_ST_PAUL_STREET_READER"
        | "MN_STAPLES_WAITING_STUDENT" => "mn_local_school_kid",
        "MN_BRAINERD_CAMPER"
        | "MN_BRAINERD_CAMP_HELPER"
        | "MN_R01_CREEK_CHILD"
        | "MN_MP_INTERIOR_POND_CHILD"
        | "MN_DL_INTERIOR_OWL_LISTENER"
        | "MN_R12_N05"
        | "MnFairBarnExplorer" => "mn_local_camper",
        "MN_ML_PARK_BIRDER"
        | "MN_MP_INTERIOR_BIRD_COUNTER"
        | "MN_MP_INTERIOR_NATURE_STUDENT"
        | "MN_MP_INTERIOR_GREENHOUSE_HELPER"
        | "MN_R13_SCOUT"
        | "MN_R14_HOLLOW_WALKER"
        | "MN_R18_WATCH_MEADOW"
        | "MnGrandMaraisHarborChild"
        | "MnLoonListener"
        | "MnFairFlowerKid" => "mn_local_nature_kid",
        "MN_DL_INTERIOR_BOAT_APPRENTICE"
        | "MN_DL_INTERIOR_TALLY_APPRENTICE"
        | "MN_MP_INTERIOR_TOOL_APPRENTICE"
        | "MN_SMALL_INTERIOR_R01_FARM_CHILD" => "mn_local_apprentice",
        "MN_INTERIOR_ELY_SHELTER_RUNNER"
        | "MN_MP_INTERIOR_COURIER_HELPER"
        | "MN_ST_CLOUD_GYM_STUDENT"
        | "MnFairFourHMember"
        | "MnFairCookieRunner"
        | "MnFairGardenRunner" => "mn_local_runner",
        "MnFairIceCreamVendor"
        | "MN_MP_MILL_LOOKOUT"
        | "MnFairLemonadeVendor"
        | "MnFairRibbonVendor"
        | "MnFairMarketSnack"
        | "MnFairBerryProject" => "mn_local_ribbon",

        // Some returning neighbors use a fisher bank indoors. Keep their
        // original knit cap, complexion and coat without a dangling rod.
        "MN_MILL_FINN"
        | "MN_MP_GARDENERSHOME_HOST"
        | "MN_NDRILL_FINN"
        | "MN_R13_LEIF"
        | "MN_RYAN"
        | "MN_R15_ELI"
        | "MN_ICE_HQ_OLLIE"
        | "MN_FALLS_THERMOMETER_KEEPER"
        | "MN_DL_INTERIOR_LAKE_CUSTOMER"
        | "MN_DL_INTERIOR_SLIP_NEIGHBOR"
        | "MN_SP_INTERIOR_RIVER_CUSTOMER"
        | "MnLakeJudge"
        | "MnFairWaterVendor"
        | "MnFairFeedVendor"
        | "MnFairStoneExhibitor" => "mn_local_lakeside",
        _ => return None,
    })
}

const NEIGHBORS: &[Design] = &[
    // Clay, paper, yarn and brass.
    field_design(
        "mn_local_stitcher",
        true,
        [1.34, 0.98],
        [
            0xba6446, 0x412739, 0x985276, 0x362b58, 0xf4e3ac, 0x62cfbc, 0x653347,
        ],
        (Hair::Bun, Hat::Band, Cut::Tunic, Mark::Sash),
    ),
    field_design(
        "mn_local_typesetter",
        false,
        [1.12, 0.94],
        [
            0xe19463, 0x4a2944, 0x266175, 0x382948, 0xf4deae, 0xdd773b, 0x512f35,
        ],
        (Hair::Shag, Hat::None, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_shift_lead",
        false,
        [1.39, 1.09],
        [
            0xcc7954, 0x4d2c31, 0x246375, 0x2d294b, 0xffcf83, 0xe75936, 0x583131,
        ],
        (Hair::Wave, Hat::Hardhat, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_painter",
        true,
        [1.36, 0.98],
        [
            0xb66845, 0x382036, 0x236171, 0x563e59, 0xf0dbb1, 0xe76551, 0x523038,
        ],
        (Hair::Puffs, Hat::Band, Cut::Work, Mark::Earrings),
    ),
    field_design(
        "mn_local_potter",
        true,
        [1.35, 1.05],
        [
            0xe49a6f, 0x56333e, 0xa94d38, 0x54426f, 0x8cd9da, 0xf4b061, 0x4c3951,
        ],
        (Hair::Bun, Hat::None, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_printer",
        true,
        [1.38, 1.01],
        [
            0x85432f, 0x272538, 0x435478, 0x412f4c, 0xf7ebd0, 0xde5971, 0x4d3131,
        ],
        (Hair::Braids, Hat::Band, Cut::Tunic, Mark::Sash),
    ),
    field_design(
        "mn_local_artisan",
        false,
        [1.40, 1.10],
        [
            0xc17e56, 0x562937, 0x277d7f, 0x503753, 0xf4bd70, 0xe36738, 0x683a30,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_reader",
        true,
        [1.34, 0.97],
        [
            0xd88460, 0x4c2f55, 0x624699, 0x393452, 0xf7ddb2, 0xe9764f, 0x5e3650,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Spectacles),
    ),
    field_design(
        "mn_local_archivist",
        false,
        [1.40, 0.98],
        [
            0xa35235, 0xc9bfbd, 0x246762, 0x33344b, 0xf6e7ce, 0xf3ae5b, 0x58382c,
        ],
        (Hair::Fringe, Hat::None, Cut::Vest, Mark::Spectacles),
    ),
    // Inns, kitchens and the market.
    field_design(
        "mn_local_innkeeper",
        false,
        [1.43, 1.07],
        [
            0xf9b486, 0x643845, 0x7c334e, 0x334663, 0xf5dcae, 0xe9a955, 0x462b42,
        ],
        (Hair::Wave, Hat::None, Cut::Formal, Mark::Bow),
    ),
    field_design(
        "mn_local_baker",
        true,
        [1.33, 1.04],
        [
            0x914535, 0x372036, 0xf9eed9, 0x597fa0, 0xec6946, 0x4e9fa3, 0x834738,
        ],
        (Hair::Bun, Hat::Band, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_cook",
        false,
        [1.38, 1.09],
        [
            0xd18a5c, 0x5a302c, 0xf8efe1, 0x29534e, 0x57977c, 0xd9384a, 0x543835,
        ],
        (Hair::Crop, Hat::Band, Cut::Peacoat, Mark::Mustache),
    ),
    field_design(
        "mn_local_snack_vendor",
        false,
        [1.34, 1.02],
        [
            0xffbd83, 0x752f27, 0xd64438, 0x4f3d64, 0xf5ecaa, 0xf5ac34, 0x512639,
        ],
        (Hair::Shag, Hat::Visor, Cut::Jersey, Mark::Badge),
    ),
    field_design(
        "mn_local_orchardist",
        false,
        [1.36, 1.10],
        [
            0x9e5734, 0x3f3034, 0x508175, 0x364977, 0xf7dfbc, 0xb8393c, 0x71403b,
        ],
        (Hair::Crop, Hat::Straw, Cut::Vest, Mark::Basket),
    ),
    field_design(
        "mn_local_gardener",
        true,
        [1.32, 0.96],
        [
            0xb15f49, 0x30283e, 0x467642, 0x454563, 0xe4db93, 0xff8877, 0x7a403a,
        ],
        (Hair::Braids, Hat::Straw, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_grower",
        false,
        [1.38, 1.07],
        [
            0xf3aa7a, 0x6d3930, 0x22624c, 0x634434, 0xc7d475, 0xe99e46, 0x613441,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Shirt, Mark::Mustache),
    ),
    field_design(
        "mn_local_seed_saver",
        true,
        [1.34, 1.02],
        [
            0x814026, 0x382535, 0xa04661, 0x344f66, 0xeed85d, 0x6bd48f, 0x713d51,
        ],
        (Hair::Puffs, Hat::Band, Cut::Tunic, Mark::Basket),
    ),
    // Freight, tools and retail.
    field_design(
        "mn_local_courier",
        false,
        [1.34, 0.98],
        [
            0xa15635, 0x372835, 0x275eaf, 0x334061, 0xdfeeff, 0xf8c238, 0x673933,
        ],
        (Hair::Shag, Hat::Cap, Cut::Jacket, Mark::Satchel),
    ),
    field_design(
        "mn_local_porter",
        false,
        [1.41, 1.09],
        [
            0xe89b69, 0x513236, 0x463963, 0x34324c, 0xe2eaf4, 0xdfa02f, 0x352a32,
        ],
        (Hair::Wave, Hat::Visor, Cut::Peacoat, Mark::Badge),
    ),
    field_design(
        "mn_local_millwright",
        false,
        [1.40, 1.13],
        [
            0xa24d33, 0x382927, 0xc9622e, 0x295167, 0xd7ed94, 0xf4bb26, 0x5a3728,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Beard),
    ),
    field_design(
        "mn_local_outfitter",
        false,
        [1.39, 1.04],
        [
            0xb4623d, 0x533229, 0x357770, 0x4d3937, 0xf4dc97, 0xf47137, 0x553231,
        ],
        (Hair::Wave, Hat::Cap, Cut::Vest, Mark::Pack),
    ),
    field_design(
        "mn_local_pharmacist",
        false,
        [1.37, 0.96],
        [
            0x81472f, 0x24233a, 0xf7f5de, 0x344452, 0x56ad9b, 0x7cbcd8, 0x424056,
        ],
        (Hair::Crop, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_local_ball_clerk",
        false,
        [1.36, 1.04],
        [
            0xf6bd87, 0x58353a, 0xe05142, 0x293c62, 0xfff1e4, 0x35bbdb, 0x50404b,
        ],
        (Hair::Shag, Hat::Cap, Cut::Jersey, Mark::Pin),
    ),
    field_design(
        "mn_local_tm_clerk",
        false,
        [1.36, 0.98],
        [
            0xbe7951, 0x34324b, 0x6043a3, 0x373458, 0xa8edef, 0xeff08b, 0x46333f,
        ],
        (Hair::Hawk, Hat::None, Cut::Track, Mark::Spark),
    ),
    field_design(
        "mn_local_dispatcher",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0xc36531, 0x214653, 0x98c6b4, 0xe4bd4a, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Work, Mark::Radio),
    ),
    // Harbor, Boundary Waters and the riverbanks.
    field_design(
        "mn_local_lake_fisher",
        false,
        [1.39, 1.03],
        [
            0xf9ba8e, 0x893b32, 0xc05a26, 0x204751, 0xffde84, 0x62d5cf, 0x503340,
        ],
        (Hair::Windswept, Hat::Bucket, Cut::Vest, Mark::Tackle),
    ),
    field_design(
        "mn_local_angler",
        false,
        [1.38, 1.09],
        [
            0x97482f, 0x3e2734, 0x7d532d, 0x294753, 0x869d54, 0xf9ad45, 0x35434f,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Vest, Mark::Tackle),
    ),
    field_design(
        "mn_local_fly_fisher",
        false,
        [1.39, 1.03],
        [
            0xf9ba8e, 0x893b32, 0x1e7784, 0x4f5032, 0xfce8ac, 0xf96438, 0x593031,
        ],
        (Hair::Windswept, Hat::Backcap, Cut::Work, Mark::Tackle),
    ),
    field_design(
        "mn_local_keeper",
        false,
        [1.41, 1.11],
        [
            0xcd8866, 0xcccad4, 0x1b476a, 0x30405a, 0xf1dfb7, 0xe9b238, 0x3c3449,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Peacoat, Mark::Beard),
    ),
    field_design(
        "mn_local_shipwright",
        false,
        [1.41, 1.10],
        [
            0xbc7044, 0x733737, 0x945038, 0x374863, 0xd8ebd5, 0xf4a242, 0x563748,
        ],
        (Hair::Wave, Hat::Band, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_deckhand",
        false,
        [1.38, 1.04],
        [
            0x8b422d, 0x29202d, 0xc84534, 0x263954, 0xeeeda1, 0x65c8d6, 0x2b3041,
        ],
        (Hair::Shag, Hat::Knit, Cut::Jersey, Mark::Rescue),
    ),
    field_design(
        "mn_local_canoeist",
        false,
        [1.38, 1.03],
        [
            0xffbc8a, 0x744230, 0xf37124, 0x36465f, 0x713f36, 0x469ead, 0x553748,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Vest, Mark::Rescue),
    ),
    field_design(
        "mn_local_riverwatch",
        false,
        [1.36, 1.02],
        [
            0xa05a36, 0x382437, 0x294759, 0x324769, 0xe4d1a1, 0xf48739, 0x614138,
        ],
        (Hair::Shag, Hat::None, Cut::Peacoat, Mark::Scarf),
    ),
    field_design(
        "mn_local_lakeside",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0xc36531, 0x214653, 0x98c6b4, 0xe4bd4a, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Work, Mark::Scarf),
    ),
    // Field notes and outdoor classes.
    field_design(
        "mn_local_geologist",
        true,
        [1.37, 1.04],
        [
            0x995131, 0x2f2137, 0xcc682e, 0x43384f, 0xf7d381, 0x48b8c4, 0x573232,
        ],
        (Hair::Bob, Hat::Hardhat, Cut::Jacket, Mark::Lamp),
    ),
    field_design(
        "mn_local_botanist",
        true,
        [1.40, 0.97],
        [
            0xeea974, 0x6d3640, 0xe9e5cc, 0x36495a, 0x58a955, 0xa43262, 0x733a39,
        ],
        (Hair::Pony, Hat::None, Cut::Coat, Mark::Pin),
    ),
    field_design(
        "mn_local_surveyor",
        true,
        [1.38, 0.98],
        [
            0xae6144, 0x492939, 0x246581, 0x353b59, 0xd7f3f4, 0xecb245, 0x472944,
        ],
        (Hair::Bob, Hat::Cap, Cut::Jacket, Mark::Radio),
    ),
    field_design(
        "mn_local_birder",
        true,
        [1.36, 1.02],
        [
            0x86452f, 0x2b2240, 0x6a543c, 0x2e5054, 0x87ad72, 0xf1b548, 0x4c3433,
        ],
        (Hair::Pony, Hat::Bucket, Cut::Vest, Mark::Spectacles),
    ),
    field_design(
        "mn_local_naturalist",
        false,
        [1.32, 0.96],
        [
            0xe9996b, 0x7c4143, 0x659552, 0x504459, 0xe5c069, 0x346e93, 0x6c3735,
        ],
        (Hair::Shag, Hat::None, Cut::Jacket, Mark::Spectacles),
    ),
    field_design(
        "mn_local_guide",
        true,
        [1.35, 1.02],
        [
            0xd67854, 0x493335, 0x117478, 0x2e4261, 0xf7e8d6, 0xec8443, 0x623e30,
        ],
        (Hair::Bob, Hat::Backcap, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_local_skier",
        true,
        [1.37, 1.01],
        [
            0xa95535, 0x392238, 0xc43865, 0x3c376b, 0x8eeae1, 0xfbd23e, 0x37334a,
        ],
        (Hair::Pony, Hat::Goggles, Cut::Track, Mark::Ski),
    ),
    field_design(
        "mn_local_winter_hiker",
        true,
        [1.37, 1.04],
        [
            0xf6b278, 0x844231, 0x4265ab, 0x343059, 0xb7edf5, 0xf97143, 0x68423a,
        ],
        (Hair::Braids, Hat::Knit, Cut::Peacoat, Mark::Mittens),
    ),
    field_design(
        "mn_local_walker",
        false,
        [1.38, 1.06],
        [
            0xa05b3a, 0x413339, 0x4677ab, 0x313852, 0xf9cf9c, 0x95c44a, 0x683934,
        ],
        (Hair::Fringe, Hat::None, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_local_traveler",
        false,
        [1.37, 1.02],
        [
            0xffba83, 0x553036, 0x944852, 0x37475d, 0xf2d690, 0x4f9d9e, 0x5b3946,
        ],
        (Hair::Wave, Hat::None, Cut::Shirt, Mark::Satchel),
    ),
    field_design(
        "mn_local_daytripper",
        true,
        [1.35, 0.97],
        [
            0xa25841, 0x252138, 0xa04568, 0x423c72, 0xfff3ca, 0x6aceba, 0x67394e,
        ],
        (Hair::Puffs, Hat::None, Cut::Blazer, Mark::Bag),
    ),
    // Fair visitors, students and apprentices.
    field_design(
        "mn_local_spectator",
        false,
        [1.39, 1.09],
        [
            0xbd764c, 0x523130, 0x733754, 0x38466c, 0xfbe8c3, 0xf1bc34, 0x563737,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Jersey, Mark::Whistle),
    ),
    field_design(
        "mn_local_fairgoer",
        true,
        [1.35, 1.05],
        [
            0xefab7e, 0x984534, 0x197a93, 0x2d4e66, 0xffe896, 0xff8463, 0x692c3c,
        ],
        (Hair::Bun, Hat::Band, Cut::Dress, Mark::Bow),
    ),
    field_design(
        "mn_local_grandmother",
        true,
        [1.26, 1.01],
        [
            0xe99d62, 0xbab1cc, 0x307e6e, 0x4a4959, 0xf8edc6, 0xe78459, 0x5b3946,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Spectacles),
    ),
    field_design(
        "mn_local_school_kid",
        true,
        [1.10, 0.94],
        [
            0x86442b, 0x36253a, 0x367c82, 0x474475, 0xf8d9b2, 0xf66c64, 0x74344b,
        ],
        (Hair::Bob, Hat::None, Cut::Skirt, Mark::Bow),
    ),
    field_design(
        "mn_local_camper",
        false,
        [1.09, 0.97],
        [
            0xd68954, 0x5b2c26, 0x586e39, 0x634c42, 0xf9d889, 0xee782c, 0x5c3433,
        ],
        (Hair::Shag, Hat::Bucket, Cut::Shorts, Mark::Pack),
    ),
    field_design(
        "mn_local_nature_kid",
        true,
        [1.10, 0.95],
        [
            0xf6ab6b, 0x7b3c2d, 0x2d9085, 0x35416e, 0xd9ea92, 0xfa9447, 0x623643,
        ],
        (Hair::Pony, Hat::Cap, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_local_apprentice",
        false,
        [1.12, 0.97],
        [
            0x91492f, 0x241b2f, 0x395ea0, 0x33465c, 0xf7b932, 0xfc7f5c, 0x763532,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_runner",
        false,
        [1.08, 0.95],
        [
            0xf7b582, 0x703b34, 0xe56a28, 0x314380, 0xfbf3c9, 0x279e9b, 0x944237,
        ],
        (Hair::Windswept, Hat::Band, Cut::Shorts, Mark::Sash),
    ),
    field_design(
        "mn_local_ribbon",
        true,
        [1.10, 0.94],
        [
            0xad5939, 0x352844, 0xa9437a, 0x66467e, 0xf4db80, 0x67d4e0, 0x653347,
        ],
        (Hair::Puffs, Hat::None, Cut::Dress, Mark::Bow),
    ),
];
