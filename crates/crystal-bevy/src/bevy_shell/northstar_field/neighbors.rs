//! Field wardrobe for civilian roles that share a walking sheet. The map
//! script stays with a resident across movement, camera changes and saves.

use crystal_core::map::ObjectEvent;
use crystal_render_api::northstar_cast::Design;

// Adena has her own walking bank, separate from the shared resident slots.
pub(in crate::bevy_shell) use crystal_render_api::northstar_cast::ADENA;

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
        "MN_RYAN" => "mn_cabin_ryan",

        // Civilian children on the legacy bug-catcher bank. These are
        // neighborhood encounters and a trade, with no battle equipment.
        "MN_NEIGHBOR_BEMIDJI_SAPLING" | "MN_NEIGHBOR_MANKATO_LEAF" => "mn_local_garden_kid",
        "MN_NEIGHBOR_BW_FERN" | "MN_NEIGHBOR_MANKATO_FLUFF" => "mn_local_camper",
        "MN_DL_LAKEWALK" => "mn_local_photo_kid",
        "MN_DL_SHELLS" | "MN_NEIGHBOR_MARAIS_GREEN" => "mn_local_beachcomber",
        "MN_MK_NEWSIE" => "mn_local_typesetter",
        "MN_RC_BALL_KID" => "mn_local_gift_kid",
        "MN_TRADE_STPAUL_DUCK" => "mn_local_runner",
        "MN_W_BERRY_KID" => "mn_local_juice_kid",
        "MnFairBalloonKid" => "mn_local_balloon_kid",

        // Mill, press, campus and river shops along the Mankato hills.
        "MN_MK_BUILDER" | "MnBrainerdPaddleHomeTalk" => "mn_local_shipwright",
        "MN_MK_GEOLOGIST" => "mn_local_geologist",
        "MN_MK_BAKER" => "mn_local_baker",
        "MN_MK_PRINTER" | "MN_SPX_SUMMITPRESSHOUSE_HOST" => "mn_local_press_operator",
        "MN_MK_GROWER" => "mn_local_seed_saver",
        "MN_MK_SEEDER" | "MnFairFlorist" => "mn_local_nature_kid",
        "MN_MK_CLASSMATE" => "mn_local_school_kid",
        "MN_MK_STUDENT" | "MnFairRingSpectatorC" => "mn_local_spectator",
        "MN_MK_MASON" | "MN_WINONA_STATION_MASON" | "MN_DL_COPPER" => "mn_local_mason",
        "MnFallsSkiGuide" => "mn_local_ski_guide",

        // Keep the older guides' silver hair and whiskers along the routes.
        "MN_R01_FARMER" | "MN_R02_FARMER" | "MN_R04_GARDENER" | "MN_RC_GARDENER"
        | "MN_ST_PAUL_DEPOT_GARDENER" => "mn_local_farmer",
        "MN_R02_GARDEN_GROWER" | "MN_DL_TULIP" | "MN_NEIGHBOR_ELY_FLOWERS"
        | "MN_NEIGHBOR_MPLS_WINDOW_BOX" | "MN_NEIGHBOR_MOORHEAD_NURSERY"
        | "MnBrainerdGrowerHomeTalk" | "MnDuluth_MN_DULUTH_GARDEN_HOST"
        | "MnFairHerbVendor" => "mn_local_garden_elder",
        "MN_R05_LOOKOUT" | "MN_R10_LAKE_WATCHER" | "MN_DL_CLOCKMAKER"
        | "MN_BEMIDJI_ARCHIVIST" => "mn_local_draftsman",
        "MN_R06_PINE_WATCHER" | "MN_R07_BIRDER" | "MN_R11_N02" | "MN_R14_POND_WATCHER"
        | "MN_R18_WATCH_BEACH" | "MN_DULUTH_X_OBSERVATION_VIEW" => "mn_local_bird_elder",
        "MN_R08_BIRCH_WALKER" | "MN_R12_N01" | "MN_R15_ROAD_WALKER" | "MN_R16_TRAIL_GUIDE"
        | "MN_R19_PRAIRIE_WALKER" | "MN_ST_PAUL_BLUFF_WALKER" | "MnGrandMaraisWalker"
        | "MnDuluth_MN_DULUTH_HILL_WALKER" => "mn_local_trail_elder",
        "MN_R06_CABIN_KEEPER" => "mn_local_innkeeper",
        "MN_R11_N03" => "mn_local_deckhand",
        "MN_R15_PIER_WATCHER" | "MN_MK_ANGLER" => "mn_local_lake_fisher",
        "MN_SMALL_INTERIOR_GRAND_MARAIS_NET_MENDER" => "mn_local_net_elder",

        // Houses and nearby streets use the same sprite banks for very
        // different jobs. Follow the resident's script across doorways.
        "MN_W_NET_MENDER" => "mn_local_net_mender",
        "MN_W_QUILTER" | "MN_DL_WEAVER" | "MN_DL_SWEATER" | "MN_MK_WEAVER"
        | "MN_SMALL_INTERIOR_R06_KNITTER" | "MN_SMALL_INTERIOR_RAINY_MITTEN_MENDER"
        | "MN_TRADE_MARAIS" => "mn_local_quilter",
        "MN_RC_NIGHT_NURSE" => "mn_local_night_nurse",
        "MN_RC_PHOTOGRAPHER" => "mn_local_photographer",
        "MN_RC_RIDER" => "mn_local_rider",
        "MN_DL_CYCLIST" => "mn_local_cyclist",
        "MN_RC_DRUMMER" => "mn_local_drummer",
        "MN_SC_SKETCHER" | "MN_DL_PRINTMAKER" => "mn_local_sketcher",
        "MN_SC_BRIDGE_TENDER" | "MN_NEIGHBOR_ELY_RADIO_REPAIR" | "MN_TRADE_FALLS" => {
            "mn_local_repairer"
        }
        "MN_SC_GEOLOGY_MAJOR" | "MN_TRADE_RAPIDS" | "MnFairRockhound" => "mn_local_spelunker",
        "MN_DL_FOREMAN" | "MN_DL_LOADER" | "MN_NEIGHBOR_RAPIDS_MILLHAND" => "mn_local_shift_lead",
        "MN_DL_ORE" | "MN_BEMIDJI_LOGGER" | "MN_DL_INTERIOR_WAREHOUSE_WORKER" => "mn_local_millwright",
        "MN_DL_CLAY" | "MN_SC_ENGRAVER" | "MN_NEIGHBOR_RAPIDS_NAILS" => "mn_local_artisan",
        "MN_DL_CARGO" | "MN_NEIGHBOR_ST_PAUL_CARGO" | "MN_SC_NIGHT_PORTER" => "mn_local_porter",
        "MN_DL_SUITCASE" | "MN_DL_LODGE" | "MN_MOORHEAD_COMMUTER" => "mn_local_traveler",
        "MN_DL_COURIER" => "mn_local_courier",
        "MN_DL_PAGES" | "MN_DL_READER" | "MN_NEIGHBOR_ST_CLOUD_BOOK" => "mn_local_archivist",
        "MN_DL_SKETCH" | "MN_NEIGHBOR_MARAIS_PALETTE" | "MN_NEIGHBOR_RAPIDS_DRAWING" => {
            "mn_local_painter"
        }
        "MN_SC_LIBRARIAN" | "MN_NEIGHBOR_MPLS_NE_READER" | "MN_MP_LIBRARY_ARCHIVIST"
        | "MN_DULUTH_X_READINGHALL_F2_HOST" => "mn_local_reader",
        "MN_SC_BAKER" | "MN_NEIGHBOR_MPLS_FLOUR" => "mn_local_baker",
        "MN_DL_GROWER" | "MN_NEIGHBOR_BEMIDJI_PICKER" => "mn_local_seed_saver",
        "MN_DL_GEOLOGIST" | "MN_DL_SAND" | "MN_SC_CARVER" | "MN_NEIGHBOR_FALLS_CAVER" => {
            "mn_local_geologist"
        }
        "MN_W_BOATMAN" | "MN_DL_CABLE" | "MN_NEIGHBOR_ST_PAUL_CRATES" => "mn_local_deckhand",
        "MN_DL_CAPTAIN" => "mn_local_keeper",
        "MN_DL_CANOE" => "mn_local_canoeist",
        "MN_TRADE_MPLS_CART" => "mn_local_snack_vendor",
        "MN_TRADE_BRAINERD" | "MN_TRADE_BOUNDARY" => "mn_local_naturalist",
        "MN_TRADE_WINONA" | "MN_TRADE_ITASCA" => "mn_local_nature_kid",
        "MN_TRADE_MANKATO" => "mn_local_apprentice",
        "MN_TRADE_FAIR" => "mn_local_fairgoer",
        "MN_W_COMMUTER" | "MN_DL_ANGLER" | "MN_NEIGHBOR_BEMIDJI_CAST"
        | "MN_NEIGHBOR_ST_CLOUD_BITE" => "mn_local_angler",
        "MN_DL_WAIT" | "MN_NEIGHBOR_MPLS_LINE" | "MN_NEIGHBOR_LEECH_LAKE_CAST" => {
            "mn_local_fly_fisher"
        }
        "MN_DL_HIKER" | "MN_W_TRAVELER" | "MN_NEIGHBOR_DETROIT_LAKES_TRAVEL" => {
            "mn_local_daytripper"
        }
        "MN_RC_POND_WATCH" | "MN_DL_FOSSIL" | "MN_NEIGHBOR_MANKATO_SHELL" => "mn_local_naturalist",
        "MN_NEIGHBOR_BEMIDJI_BIRDER" | "MN_NEIGHBOR_BRAINERD_DUCKS" => "mn_local_birder",
        "MN_W_BIRDER" | "MN_DL_GARDEN" | "MN_NEIGHBOR_MOORHEAD_SOWING" => "mn_local_nature_kid",
        "MN_W_TREE_FAN" | "MN_NEIGHBOR_ST_PAUL_RACE" => "mn_local_runner",
        "MN_W_PATCH_KID" | "MN_SC_APPRENTICE" | "MN_DL_MODEL_BUILDER" => "mn_local_apprentice",
        "MN_DL_RETURN_BOOK" | "MN_NEIGHBOR_ST_PAUL_BOOKMARK" | "MN_NEIGHBOR_ST_CLOUD_ATLAS" => {
            "mn_local_school_kid"
        }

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
        | "MN_MP_RESCUED_DISPATCHER"
        | "MnN2SouthEllisStreet" => "mn_local_dispatcher",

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

use crystal_render_api::northstar_cast::NEIGHBOR_LOOKS as NEIGHBORS;
