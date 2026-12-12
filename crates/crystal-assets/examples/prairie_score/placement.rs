//! Keep a continuous musical line through every tile of a road or waterway.
use anyhow::{Context, Result, bail};

pub(super) fn cue(map: &str) -> Result<&'static str> {
    let place = map.strip_prefix("Mn").context("expected Minnesota map")?;
    let music = match place {
        s if s.contains("Pokecenter") || s.ends_with("Clinic") || s.ends_with("CareCabin") => {
            "MUSIC_MN_SUNPATCH"
        }
        "R06NeedleCabin"
        | "R17RangerHut"
        | "RainyRiverWarmingHut"
        | "DuluthBeachShelter"
        | "DuluthHillsideHostel1F"
        | "DuluthHillsideHostel2F"
        | "StPaulSouthLandingInn"
        | "BoundaryWatersSurveyShelter" => "MUSIC_MN_SUNPATCH",
        s if s.ends_with("Cafe")
            || s.ends_with("Mart")
            || s.ends_with("Outfitter")
            || s.ends_with("CommunityKitchen")
            || s.starts_with("MinneapolisDepartmentStore") =>
        {
            "MUSIC_MN_TUCK_IN"
        }
        "BoundaryRootBeerCabin"
        | "MothlightLodge"
        | "NorthShorePieShop"
        | "NorthShoreSmokehouse"
        | "MinneapolisStoreElevator"
        | "MinneapolisGardenShop"
        | "MinneapolisSouthMarket"
        | "MinneapolisRiverInn"
        | "StPaulWestSeventhBakery" => "MUSIC_MN_TUCK_IN",
        s if s.ends_with("Gym") || s.ends_with("Arena") => "MUSIC_MN_WARM_UP",
        "GymReviewHall"
        | "DuluthTrainingAnnex"
        | "DuluthQuarryPractice"
        | "MinneapolisBattleClub" => "MUSIC_MN_WARM_UP",
        "StateFairgrounds" | "StPaulFairInfoHouse" | "StPaulFairQuizPavilion" => {
            "MUSIC_MN_BLUE_RIBBON"
        }
        "FairGrandstand"
        | "StPaulFairFoodHall"
        | "StPaulFairBerrySnack"
        | "MinneapolisCornerHome" => "MUSIC_MN_MIDWAY",
        s if s.starts_with("StPaulFair") || s.starts_with("Fair") => "MUSIC_MN_BUTTERCUP",
        // Rail, field and ranger stations have different purposes.
        "WinonaStation"
        | "DetroitLakesStation"
        | "StCloudStation"
        | "StPaulUnionDepot"
        | "StaplesStation"
        | "StaplesRailJunction" => "MUSIC_MN_GREEN_LINE",
        "WinonaFieldStation" | "GrandMaraisFieldStation" => "MUSIC_MN_FIELD_NOTES",
        "Winona" => "MUSIC_MN_PORCH_LIGHT",
        "MississippiWinonaMouth" => "MUSIC_MN_POSTCARDS",
        s if s.starts_with("WinonaHome") || s.ends_with("Farmhouse") => "MUSIC_MN_SCREEN_DOOR",
        "RyansHouse" | "MothlightLoft" | "R15LakeCabin" | "R12RangerHut" => "MUSIC_MN_SCREEN_DOOR",
        "RochesterFossilLab"
        | "BrainerdRangerStation"
        | "GrandRapidsSurveyDepot"
        | "MinneapolisFoundryMuseum"
        | "MinneapolisCommunityLibrary"
        | "MinneapolisGreenhouse"
        | "MinneapolisRiverNaturalist"
        | "StPaulSummitMoveStudyHouse" => "MUSIC_MN_UNDER_GLASS",
        s if s.starts_with("Rochester") => "MUSIC_MN_WINDOWS_AT_DAWN",
        "MinneapolisDispatchOffice"
        | "IceCargoBasement"
        | "IceMaintenance"
        | "IceOperations"
        | "IceRecords"
        | "IceRelayFloor"
        | "IceTransfer" => "MUSIC_MN_COLD_STORAGE",
        "MinneapolisArtsStudio"
        | "MinneapolisMusicRoom"
        | "MinneapolisPatternStudio"
        | "MinneapolisFieldClub" => "MUSIC_MN_SKYWAY",
        "MinneapolisGrainExchange" | "FieldMargin" => "MUSIC_MN_ELEVATOR",
        "Moorhead" | "Mankato" | "StCloud" => "MUSIC_MN_COTTONWOOD",
        s if s.starts_with("Minneapolis")
            && (s.ends_with("Home")
                || s.ends_with("House")
                || s.ends_with("Flat")
                || s.ends_with("Cabin")) =>
        {
            "MUSIC_MN_KITCHEN_WINDOW"
        }
        s if s.starts_with("Minneapolis") => "MUSIC_MN_AFTER_HOURS",
        "StPaulAnglerHouse"
        | "DuluthFisherCottage"
        | "DuluthForemanHome"
        | "DuluthHillHouse"
        | "DuluthTerraceHome"
        | "DuluthLakesideHome"
        | "DuluthSlipHouse"
        | "DuluthSandHouse"
        | "DuluthHarborHouse"
        | "BemidjiNorthHouse"
        | "BemidjiShelfHouse"
        | "GrandMaraisFisherHouse"
        | "LeechLakeFisherHouse" => "MUSIC_MN_KITCHEN_WINDOW",
        "StPaul"
        | "StPaulStreetGardenHouse"
        | "StPaulCapitolLibrary"
        | "StPaulArchiveAnnex"
        | "StPaulWestSeventhBooks"
        | "StPaulCapitolArchive" => "MUSIC_MN_CATHEDRAL_HILL",
        s if s.starts_with("StPaul") => "MUSIC_MN_CAPITOL_STEPS",
        "Duluth" | "DuluthHillGardenHouse" | "DuluthPointGardenHome" => "MUSIC_MN_BREAKWATER",
        s if s.starts_with("DuluthReadingHall")
            || s.starts_with("DuluthWeatherStudy")
            || s.starts_with("DuluthLookoutLodge") =>
        {
            "MUSIC_MN_BREAKWATER"
        }
        s if s.starts_with("DuluthOre") || s.starts_with("IronDrill") => "MUSIC_MN_THIRD_SHIFT",
        s if s.starts_with("Duluth") || s.starts_with("NorthShore") => "MUSIC_MN_LIFT_BRIDGE",
        "MaraisCedarApproach" | "R11SplitRockLighthouse" => "MUSIC_MN_ARTIST_POINT",
        s if s.starts_with("GrandMarais") => "MUSIC_MN_ARTIST_POINT",
        "IronHaulage" | "IronVentilation" | "IronPumpGallery" | "IronSump" | "R05RockCut"
        | "BoundaryIntake" => "MUSIC_MN_BLUE_SPARKS",
        "LakeItasca" | "ItascaGatehouse" | "FormerShores" => "MUSIC_MN_OTHER_SHORE",
        s if s.starts_with("Mississippi") || s.starts_with("Driftless") => "MUSIC_MN_FIRST_MILE",
        "BoundaryWaters" | "MilleLacs" | "InnerBasin" | "LayeredFen" => "MUSIC_MN_PADDLE_SKY",
        s if s.starts_with("Boundary") || s.starts_with("Ely") || s.starts_with("TallTale") => {
            "MUSIC_MN_NORTHWIND"
        }
        "InternationalFalls" => "MUSIC_MN_RIVER_LIGHTS",
        "RainyRiverIcefields" | "LeagueLobby" => "MUSIC_MN_WHITEOUT_RIDGE",
        s if s.starts_with("VoyageursIce")
            || s.starts_with("Ice")
            || s.contains("Cave")
            || s == "DevilsKettle" =>
        {
            "MUSIC_MN_THIN_ICE"
        }
        "LeagueChampion" => "MUSIC_MN_ONE_MORE_STEP",
        "LeagueHallOfFame" => "MUSIC_MN_ASCENT",
        s if s.starts_with("LeagueRoom") => "MUSIC_MN_CROWN_OF_WINTER",
        s if s.starts_with("Brainerd")
            || s.starts_with("Bemidji")
            || s.starts_with("GrandRapids") =>
        {
            "MUSIC_MN_LAKE_STREET"
        }
        s if s.starts_with("DetroitLakes") || s.starts_with("LeechLake") => "MUSIC_MN_FIVE_SKIPS",
        s if s.starts_with("Preserve") || s.ends_with("FishingGuruHouse") => "MUSIC_MN_FIRST_MILE",
        s if s.starts_with('R') => {
            s.get(1..3)
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|number| number.checked_sub(1))
                .and_then(|index| crate::catalog::ROUTES.get(index))
                .with_context(|| format!("unscored road {map}"))?
                .cue
                .id
        }
        _ => bail!("unscored place {map}"),
    };
    Ok(music)
}
