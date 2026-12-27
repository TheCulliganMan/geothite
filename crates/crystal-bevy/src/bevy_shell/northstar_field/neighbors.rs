//! Field wardrobe for civilian roles that share a walking sheet. The map
//! script stays with a resident across movement, camera changes and saves.

use crystal_core::map::ObjectEvent;
use crystal_render_api::northstar_cast::{Cut, Design, Hair, Hat, Mark, field_design};

// Adena has her own walking bank, separate from the shared resident slots.
pub(in crate::bevy_shell) const ADENA: Design = field_design(
    "mn_cabin_adena",
    true,
    [1.38, 0.95],
    [
        0xefaf84, 0x452519, 0x9e2847, 0x292a3a, 0x731e39, 0xbd4359, 0x563228,
    ],
    (Hair::Mane, Hat::None, Cut::Tunic, Mark::Pin),
);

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

const NEIGHBORS: &[Design] = &[
    // Match the cabin portrait's orange coat, mint knitwear and river boots.
    field_design(
        "mn_cabin_ryan",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0xc36531, 0x214653, 0x98c6b4, 0xe4bd4a, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Jacket, Mark::Pin),
    ),

    // Lakewalk, riverbank and neighborhood children.
    field_design(
        "mn_local_photo_kid",
        false,
        [1.09, 0.96],
        [
            0x995330, 0x312237, 0xea9a36, 0x29435f, 0xb5ebd2, 0x338077, 0x783740,
        ],
        (Hair::Shag, Hat::None, Cut::Shorts, Mark::Pin),
    ),
    field_design(
        "mn_local_beachcomber",
        false,
        [1.07, 0.95],
        [
            0xe69663, 0x663933, 0x1f7992, 0x283856, 0xffe8b8, 0xf47c52, 0x534038,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Shorts, Mark::Pin),
    ),
    field_design(
        "mn_local_garden_kid",
        false,
        [1.09, 0.94],
        [
            0xbb7348, 0x373040, 0x418550, 0x314d65, 0xd7e884, 0xf3b535, 0x723938,
        ],
        (Hair::Shag, Hat::Backcap, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_gift_kid",
        false,
        [1.05, 0.95],
        [
            0xf0ad77, 0x522a38, 0x4779af, 0x3c3252, 0xffedce, 0xe6495c, 0x913a48,
        ],
        (Hair::Wave, Hat::None, Cut::Jersey, Mark::Pin),
    ),
    field_design(
        "mn_local_juice_kid",
        false,
        [1.10, 0.96],
        [
            0x995232, 0x3b2235, 0xb14670, 0x3a395c, 0xffde94, 0x66cdb9, 0x6b3b34,
        ],
        (Hair::Crop, Hat::Visor, Cut::Shorts, Mark::Pin),
    ),
    field_design(
        "mn_local_balloon_kid",
        false,
        [1.05, 0.93],
        [
            0x81402b, 0x312337, 0xf7b240, 0x304f6e, 0xf7e7bc, 0xbf503e, 0x3d4f69,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Shorts, Mark::Sash),
    ),
    // The elders' route and neighborhood activities.
    field_design(
        "mn_local_farmer",
        false,
        [1.32, 1.08],
        [
            0xffbc8b, 0xdad4ca, 0x3f734f, 0x344f6e, 0xc5db7d, 0xdc773c, 0x573737,
        ],
        (Hair::Fringe, Hat::Straw, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_garden_elder",
        true,
        [1.25, 1.02],
        [
            0xbc714b, 0xe3dcdb, 0x317455, 0x453663, 0xd4e77a, 0xf27f76, 0x503a3d,
        ],
        (Hair::Bun, Hat::None, Cut::Tunic, Mark::Spectacles),
    ),
    field_design(
        "mn_local_draftsman",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x83454a, 0x323550, 0xeac47c, 0x4b98a8, 0x5b4034,
        ],
        (Hair::Fringe, Hat::None, Cut::Vest, Mark::Mustache),
    ),
    field_design(
        "mn_local_bird_elder",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x346381, 0x334457, 0xf7d484, 0xda8137, 0x554031,
        ],
        (Hair::Fringe, Hat::Cap, Cut::Vest, Mark::Mustache),
    ),
    field_design(
        "mn_local_trail_elder",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x9b503e, 0x36365b, 0xd9e2c1, 0x60ac91, 0x593740,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Jacket, Mark::Beard),
    ),
    field_design(
        "mn_local_net_elder",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x7f443d, 0x37344d, 0xa8dce1, 0xce9844, 0x5b4034,
        ],
        (Hair::Fringe, Hat::Bucket, Cut::Shirt, Mark::Mustache),
    ),
    field_design(
        "mn_local_mason",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x7f443d, 0x37344d, 0xf0d1a5, 0xce9844, 0x5b4034,
        ],
        (Hair::Fringe, Hat::Hardhat, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_press_operator",
        false,
        [1.44, 0.99],
        [
            0xffbc8b, 0x605064, 0x36597a, 0x303452, 0xf1eee5, 0xb45142, 0x4e3432,
        ],
        (Hair::Crop, Hat::None, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_ski_guide",
        false,
        [1.39, 1.02],
        [
            0xe69663, 0x2e354a, 0x237978, 0x233551, 0xe2edd6, 0xf6b453, 0x22616d,
        ],
        (Hair::Windswept, Hat::Goggles, Cut::Peacoat, Mark::Ski),
    ),

    // River gear, patchwork and the bluff guides' helmet lamps.
    field_design(
        "mn_local_net_mender",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0x22647c, 0x33415a, 0xb0e0d4, 0xe68b37, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_quilter",
        true,
        [1.25, 1.02],
        [
            0xbc714b, 0xe3dcdb, 0x884e82, 0x443766, 0xf4dbb7, 0x407ac1, 0x4a3543,
        ],
        (Hair::Bun, Hat::None, Cut::Dress, Mark::Spectacles),
    ),
    field_design(
        "mn_local_spelunker",
        false,
        [1.36, 1.09],
        [
            0xbc714b, 0x3a2931, 0xdc7529, 0x304369, 0xffdc85, 0x337574, 0x624038,
        ],
        (Hair::Shag, Hat::Hardhat, Cut::Jacket, Mark::Lamp),
    ),
    field_design(
        "mn_local_repairer",
        false,
        [1.40, 1.05],
        [
            0xffbc8b, 0x71402a, 0x336679, 0x273d57, 0xe9b54d, 0xab4932, 0x423036,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_sketcher",
        false,
        [1.37, 1.00],
        [
            0xbc714b, 0x3a3052, 0x5d4f8c, 0x2f334a, 0xffe8c5, 0xef7298, 0x5d3344,
        ],
        (Hair::Windswept, Hat::None, Cut::Vest, Mark::Pin),
    ),
    // Rochester homes, the bike path and the gym's sidewalk beat.
    field_design(
        "mn_local_night_nurse",
        true,
        [1.35, 0.96],
        [
            0xe69663, 0x673735, 0x387a8b, 0x285062, 0xf8ecd5, 0xea6973, 0x533a43,
        ],
        (Hair::Bun, Hat::None, Cut::Shirt, Mark::Badge),
    ),
    field_design(
        "mn_local_photographer",
        false,
        [1.36, 1.09],
        [
            0xbc714b, 0x3a2931, 0x386a94, 0x303b56, 0xffe0ad, 0xe7953a, 0x6a3f31,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Jacket, Mark::Pin),
    ),
    field_design(
        "mn_local_rider",
        false,
        [1.25, 0.94],
        [
            0xbc714b, 0x2f313e, 0x27847f, 0x2a3553, 0xfceab7, 0xf4ac38, 0xd35a34,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Track, Mark::Spectacles),
    ),
    field_design(
        "mn_local_cyclist",
        true,
        [1.36, 0.98],
        [
            0xbc714b, 0x38293f, 0x855192, 0x2a2e52, 0xf3dccf, 0x5ed2c8, 0x5a386d,
        ],
        (Hair::Pony, Hat::Hardhat, Cut::Track, Mark::Cuffs),
    ),
    field_design(
        "mn_local_drummer",
        false,
        [1.37, 1.00],
        [
            0xbc714b, 0x3a3052, 0x373753, 0x282432, 0xe6dbaf, 0xd8494b, 0x822644,
        ],
        (Hair::Hawk, Hat::None, Cut::Jersey, Mark::Cuffs),
    ),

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
