//! Interior floor designs. Each placement stays on plain boards or tile,
//! leaving the existing woven picture, enamel seal and entrance mat exposed.

mod patterns;

use super::Print;
use patterns::{
    Art, BAY, BINDING, BIRCH_BARK, BLOSSOM, BRAID, BROCADE, CANOE, CATTAILS, COG, CUP, DORY,
    DULCIMER, HEART, HOPVINE, KEYS, LAUREL, LINSEY, MARQUETRY, PARQUET, PENNONS, PINE, QUATREFOIL,
    RAPIDS, REED, RIVET, RUFFLES, SHEAF, SHELL, SPINDLE, SPOOL, SPRIG, STAR, TRESTLE, TULIP, WHEAT,
    WINDROSE,
};

type Inks = [[u8; 3]; 4];

const MOSS: Inks = [
    [255, 241, 188],
    [200, 188, 117],
    [113, 144, 106],
    [70, 103, 94],
];
const BIRCH: Inks = [
    [255, 244, 201],
    [217, 177, 109],
    [156, 113, 78],
    [114, 83, 72],
];
const LOON: Inks = [
    [246, 245, 208],
    [180, 209, 191],
    [105, 151, 161],
    [66, 89, 121],
];
const LAKE: Inks = [
    [255, 240, 200],
    [153, 206, 187],
    [69, 152, 155],
    [57, 99, 121],
];
const TOBACCO: Inks = [
    [255, 241, 196],
    [232, 172, 110],
    [189, 112, 84],
    [129, 69, 84],
];
const ROSE: Inks = [
    [255, 240, 199],
    [236, 178, 140],
    [199, 117, 120],
    [133, 75, 104],
];
const GRAPE: Inks = [
    [255, 240, 198],
    [227, 182, 171],
    [162, 122, 151],
    [98, 83, 127],
];
const FLAX: Inks = [
    [255, 243, 194],
    [228, 197, 113],
    [198, 145, 66],
    [147, 96, 63],
];
const SLATE: Inks = [
    [255, 240, 199],
    [201, 202, 186],
    [130, 152, 151],
    [84, 94, 115],
];
const CIDER: Inks = [
    [255, 241, 192],
    [246, 190, 109],
    [205, 121, 81],
    [149, 84, 77],
];
const GLACIER: Inks = [
    [245, 245, 218],
    [179, 210, 215],
    [123, 158, 183],
    [81, 107, 147],
];
const COPPER: Inks = [
    [255, 239, 195],
    [222, 180, 120],
    [176, 123, 88],
    [122, 76, 66],
];
const CEDAR: Inks = [
    [255, 244, 206],
    [218, 179, 121],
    [147, 150, 106],
    [94, 109, 74],
];
const TARN: Inks = [
    [255, 243, 195],
    [197, 209, 152],
    [114, 158, 139],
    [67, 116, 120],
];
const IRIS: Inks = [
    [255, 245, 217],
    [205, 196, 223],
    [153, 141, 183],
    [106, 96, 140],
];
const BRICK: Inks = [
    [255, 240, 200],
    [224, 167, 114],
    [193, 119, 98],
    [141, 80, 80],
];
const PLUM: Inks = [
    [255, 245, 214],
    [246, 181, 153],
    [184, 117, 119],
    [125, 75, 101],
];
const GOLD: Inks = [
    [255, 245, 200],
    [234, 202, 131],
    [209, 151, 84],
    [144, 100, 68],
];
const LINEN: Inks = [
    [255, 245, 208],
    [229, 195, 139],
    [182, 144, 107],
    [128, 97, 84],
];

pub(super) fn draw(map: &str, put: &mut impl FnMut(Print)) {
    let (inks, details): (Inks, &[(i32, i32, Art)]) = match map {
        // Homes, cabins, workshops and civic rooms.
        "MnBemidjiHeritageHouse" => (
            CEDAR,
            &[(8, 9, PINE), (7, 8, BIRCH_BARK), (10, 8, BIRCH_BARK)],
        ),
        "MnBemidjiNorthHouse" => (BIRCH, &[(6, 5, LINSEY), (8, 4, SPRIG)]),
        "MnBemidjiShelfHouse" => (GRAPE, &[(4, 5, SPOOL), (6, 5, PARQUET)]),
        "MnBoundaryRootBeerCabin" => (CIDER, &[(6, 5, CUP), (6, 6, HOPVINE)]),
        "MnBrainerdOutfitter" => (TARN, &[(6, 5, CANOE)]),
        "MnDetroitLakesCanoeCabin" => (LAKE, &[(2, 2, REED), (7, 2, REED)]),
        "MnDetroitLakesRangerCabin" => (MOSS, &[(2, 2, SPRIG), (6, 2, PINE), (7, 2, SPRIG)]),
        "MnDriftlessFishingGuruHouse" => (LOON, &[(3, 5, RAPIDS)]),
        "MnDuluthBeachShelter" => (GLACIER, &[(4, 8, SHELL), (5, 9, RUFFLES)]),
        "MnDuluthBoatClub1F" => (LAKE, &[(8, 8, WINDROSE), (6, 8, DORY), (11, 8, DORY)]),
        "MnDuluthBoatClub2F" => (LOON, &[(4, 6, CATTAILS), (8, 9, CANOE)]),
        "MnDuluthCargoOffice" => (COPPER, &[(7, 8, COG), (8, 9, TRESTLE), (11, 8, COG)]),
        "MnDuluthCommunityKitchen" => (CIDER, &[(8, 9, LAUREL), (5, 7, SHEAF), (10, 7, SHEAF)]),
        "MnDuluthFisherCottage" => (LAKE, &[(3, 7, REED), (5, 9, CANOE)]),
        "MnDuluthForemanHome" => (TOBACCO, &[(6, 8, KEYS), (5, 6, COG)]),
        "MnDuluthHarborHouse" => (LAKE, &[(4, 5, DORY), (5, 6, RAPIDS)]),
        "MnDuluthHillGardenHouse" => (MOSS, &[(5, 7, TULIP), (6, 9, LAUREL), (8, 7, SPRIG)]),
        "MnDuluthHillHouse" => (GLACIER, &[(2, 2, PINE), (6, 2, BIRCH_BARK)]),
        "MnDuluthHillRanger" => (TARN, &[(6, 7, BIRCH_BARK), (7, 7, PINE)]),
        "MnDuluthHillsideHostel1F" => (CIDER, &[(8, 8, MARQUETRY), (7, 8, CUP), (10, 8, CUP)]),
        "MnDuluthHillsideHostel2F" => (CEDAR, &[(8, 7, BIRCH_BARK), (4, 7, PINE), (11, 7, PINE)]),
        "MnDuluthHistoryHouse" => (SLATE, &[(3, 6, QUATREFOIL), (5, 7, PENNONS)]),
        "MnDuluthLakesideHome" => (GLACIER, &[(7, 6, CATTAILS), (5, 9, BAY)]),
        "MnDuluthLookoutLodge1F" => (CEDAR, &[(4, 7, PINE), (11, 7, PINE), (9, 6, WINDROSE)]),
        "MnDuluthLookoutLodge2F" => (FLAX, &[(3, 9, BAY), (13, 8, STAR), (11, 4, STAR)]),
        "MnDuluthPointGardenHome" => (ROSE, &[(5, 6, HOPVINE), (6, 8, TULIP)]),
        "MnDuluthPotteryHouse" => (GRAPE, &[(4, 9, LINSEY), (6, 6, QUATREFOIL)]),
        "MnDuluthQuarryPractice" => (SLATE, &[(6, 7, COG), (8, 8, MARQUETRY), (11, 7, COG)]),
        "MnDuluthReadingHall1F" => (PLUM, &[(7, 8, SPOOL), (8, 9, KEYS), (10, 8, SPOOL)]),
        "MnDuluthReadingHall2F" => (
            GRAPE,
            &[(3, 8, MARQUETRY), (8, 9, BINDING), (11, 9, BINDING)],
        ),
        "MnDuluthSailorClub1F" => (LAKE, &[(8, 8, WINDROSE), (5, 6, CANOE)]),
        "MnDuluthSailorClub2F" => (LOON, &[(3, 8, PINE), (6, 9, RUFFLES), (12, 7, DORY)]),
        "MnDuluthSandHouse" => (GOLD, &[(4, 8, SHELL), (6, 9, RAPIDS)]),
        "MnDuluthSlipHouse" => (LOON, &[(5, 6, CUP), (6, 8, BIRCH_BARK)]),
        "MnDuluthTerraceHome" => (BRICK, &[(6, 9, LAUREL), (5, 6, SHEAF)]),
        "MnDuluthUnionHall1F" => (COPPER, &[(6, 6, TRESTLE), (7, 8, RIVET), (9, 8, RIVET)]),
        "MnDuluthUnionHall2F" => (SLATE, &[(4, 7, PENNONS), (9, 9, COG), (12, 9, COG)]),
        "MnDuluthWeatherStudy1F" => (GLACIER, &[(6, 8, WINDROSE), (4, 6, STAR), (11, 6, STAR)]),
        "MnDuluthWeatherStudy2F" => (LOON, &[(10, 9, BAY), (11, 8, SPINDLE)]),
        "MnFairBarn" => (FLAX, &[(4, 4, WHEAT), (6, 4, SHEAF)]),
        "MnFairGrandstand" => (
            BRICK,
            &[
                (3, 1, PENNONS),
                (6, 1, PENNONS),
                (5, 10, MARQUETRY),
                (5, 8, STAR),
                (6, 8, STAR),
            ],
        ),
        "MnGrandMaraisArtistHouse" => (GRAPE, &[(0, 5, BLOSSOM), (5, 5, SPINDLE), (3, 6, BROCADE)]),
        "MnGrandMaraisFisherHouse" => (LAKE, &[(0, 6, REED), (3, 6, CANOE)]),
        "MnIcemythServicePassage" => (GLACIER, &[(4, 8, BRAID), (9, 8, BRAID), (7, 4, WINDROSE)]),
        "MnLeechLakeFisherHouse" => (LAKE, &[(4, 5, REED), (6, 5, RUFFLES)]),
        "MnMinneapolisAnglerHome" => (LOON, &[(3, 6, RAPIDS), (6, 3, CATTAILS)]),
        "MnMinneapolisArrivalInfo" => (SLATE, &[(4, 5, TRESTLE), (3, 6, RIVET)]),
        "MnMinneapolisArtsStudio" => (PLUM, &[(4, 1, SPINDLE), (3, 6, LINSEY)]),
        "MnMinneapolisBoatHouse" => (TARN, &[(6, 3, DORY), (3, 6, CANOE)]),
        "MnMinneapolisBookbinder" => (GRAPE, &[(1, 4, BINDING), (3, 6, KEYS)]),
        "MnMinneapolisBridgeHome" => (COPPER, &[(2, 5, TRESTLE), (4, 6, COG)]),
        "MnMinneapolisCedarHome" => (CEDAR, &[(6, 3, PINE), (5, 6, BIRCH_BARK)]),
        "MnMinneapolisCommunityKitchen" => (CIDER, &[(3, 4, WHEAT), (4, 5, CUP)]),
        "MnMinneapolisCommunityLibrary" => {
            (GRAPE, &[(3, 3, BINDING), (5, 7, PARQUET), (8, 3, BINDING)])
        }
        "MnMinneapolisCooperativeFlat" => (ROSE, &[(6, 3, TULIP), (3, 6, SPRIG)]),
        "MnMinneapolisCornerHome" => (
            GOLD,
            &[
                (2, 4, KEYS),
                (9, 4, KEYS),
                (15, 4, KEYS),
                (3, 7, BRAID),
                (3, 10, BRAID),
            ],
        ),
        "MnMinneapolisCouriersDesk" => (BIRCH, &[(3, 5, PARQUET), (5, 6, SPINDLE)]),
        "MnMinneapolisDispatcherHouse" => (BRICK, &[(5, 5, COG), (6, 6, TRESTLE)]),
        "MnMinneapolisFieldClub" => (MOSS, &[(4, 7, PINE), (7, 7, PINE), (7, 1, CANOE)]),
        "MnMinneapolisGardenFlat" => (ROSE, &[(2, 2, TULIP), (5, 3, QUATREFOIL)]),
        "MnMinneapolisGardenersHome" => (CEDAR, &[(2, 2, LAUREL), (4, 3, SPRIG)]),
        "MnMinneapolisGrainExchange" => (FLAX, &[(4, 5, WHEAT), (6, 6, SHEAF)]),
        "MnMinneapolisGreenhouse" => (MOSS, &[(2, 2, SPRIG), (4, 2, SPRIG), (3, 3, LAUREL)]),
        "MnMinneapolisLakeCabin" => (LOON, &[(3, 6, BAY), (6, 3, REED)]),
        "MnMinneapolisMillForemanHome" => (TOBACCO, &[(6, 4, COG), (3, 6, LINSEY)]),
        "MnMinneapolisMillWorkersHouse" => (FLAX, &[(6, 3, SHEAF), (3, 6, WHEAT)]),
        "MnMinneapolisMusicRoom" => (
            GRAPE,
            &[
                (4, 1, DULCIMER),
                (7, 1, DULCIMER),
                (5, 9, MARQUETRY),
                (5, 7, STAR),
                (6, 11, STAR),
            ],
        ),
        "MnMinneapolisNortheastHome" => (ROSE, &[(6, 3, SPOOL), (3, 6, BROCADE)]),
        "MnMinneapolisPatternStudio" => (PLUM, &[(6, 3, SPINDLE), (5, 6, BIRCH_BARK)]),
        "MnMinneapolisPrintShop" => (SLATE, &[(1, 3, BINDING), (3, 6, KEYS)]),
        "MnMinneapolisRiverFamilyHome" => (GLACIER, &[(6, 3, CATTAILS), (4, 6, BAY)]),
        "MnMinneapolisRiverNaturalist" => (TARN, &[(1, 3, REED), (3, 6, RAPIDS)]),
        "MnMinneapolisToolFlat" => (COPPER, &[(6, 3, COG), (3, 6, RIVET), (5, 6, RIVET)]),
        "MnMinneapolisToolWorkshop" => (BRICK, &[(3, 6, COG), (6, 3, PARQUET)]),
        "MnNorthShoreSmokehouse" => (CIDER, &[(3, 5, CUP), (4, 4, WHEAT)]),
        "MnPineCountryFishingGuruHouse" => (MOSS, &[(2, 4, REED), (3, 5, BAY)]),
        "MnR02Farmhouse" => (CEDAR, &[(5, 8, HOPVINE), (5, 5, TULIP), (4, 8, SHEAF)]),
        "MnR02ToolShed" => (LINEN, &[(3, 4, RIVET), (4, 5, COG), (4, 6, PARQUET)]),
        "MnR06NeedleCabin" => (CEDAR, &[(4, 6, PINE), (5, 5, BIRCH_BARK), (6, 6, PINE)]),
        "MnR12RangerHut" => (
            MOSS,
            &[
                (4, 6, WINDROSE),
                (2, 7, PINE),
                (6, 7, PINE),
                (8, 1, TRESTLE),
            ],
        ),
        "MnR15LakeCabin" => (LAKE, &[(4, 5, DORY), (5, 6, RUFFLES)]),
        "MnR17RangerHut" => (TARN, &[(4, 3, PINE), (6, 2, BIRCH_BARK)]),
        "MnRainyRiverWarmingHut" => (PLUM, &[(6, 3, CUP), (4, 3, BROCADE)]),
        "MnRiverValleyFishingGuruHouse" => (LAKE, &[(3, 4, REED), (3, 2, RAPIDS)]),
        "MnRochesterClerkHouse" => (SLATE, &[(4, 5, RIVET), (6, 6, PARQUET)]),
        "MnRochesterPatientHouse" => (ROSE, &[(4, 5, HOPVINE), (6, 6, HEART)]),
        "MnRyansHouse" => (COPPER, &[(4, 5, SPINDLE)]),
        "MnStPaulAnglerHouse" => (
            TARN,
            &[
                (3, 7, CATTAILS),
                (5, 7, CATTAILS),
                (8, 9, CANOE),
                (12, 7, REED),
            ],
        ),
        "MnStPaulArchiveAnnex" => (
            LINEN,
            &[
                (6, 7, BINDING),
                (11, 7, BINDING),
                (4, 9, KEYS),
                (9, 9, KEYS),
            ],
        ),
        "MnStPaulBoatCoop" => (LAKE, &[(6, 3, DORY), (3, 5, CANOE)]),
        "MnStPaulCapitolArchive" => (
            COPPER,
            &[(2, 8, MARQUETRY), (8, 6, BINDING), (12, 6, BINDING)],
        ),
        "MnStPaulCivicMuseum" => (LOON, &[(6, 8, WINDROSE), (4, 8, SPINDLE), (9, 8, SPINDLE)]),
        "MnStPaulCommunityHall" => (
            TOBACCO,
            &[(3, 8, RIVET), (8, 9, BROCADE), (11, 7, QUATREFOIL)],
        ),
        "MnStPaulEastWorkshop" => (COPPER, &[(3, 8, MARQUETRY), (7, 7, COG), (11, 7, COG)]),
        "MnStPaulFairAgricultureHall" => (FLAX, &[(6, 8, WHEAT), (3, 7, SHEAF), (11, 7, SHEAF)]),
        "MnStPaulFairBreederBarn" => (
            CEDAR,
            &[(4, 8, HOPVINE), (3, 7, PINE), (8, 7, SHEAF), (13, 5, SHEAF)],
        ),
        "MnStPaulFairCraftHouse" => (PLUM, &[(6, 3, SPOOL), (3, 5, BROCADE)]),
        "MnStPaulFairExhibitionHall" => (GOLD, &[(3, 8, SPINDLE), (6, 7, PENNONS), (11, 7, STAR)]),
        "MnStPaulFairInfoHouse" => (GOLD, &[(6, 3, RIVET), (3, 5, PENNONS)]),
        "MnStPaulFairQuizPavilion" => (PLUM, &[(6, 3, SPINDLE), (3, 5, KEYS)]),
        "MnStPaulFreightOffice" => (TOBACCO, &[(3, 8, COG), (5, 9, TRESTLE), (11, 8, COG)]),
        "MnStPaulSouthLandingInn" => (LAKE, &[(7, 9, RUFFLES), (3, 8, DORY), (11, 8, DORY)]),
        "MnStPaulSouthLandingSurvey" => (GLACIER, &[(6, 8, WINDROSE), (4, 8, REED), (9, 8, REED)]),
        "MnStPaulStreetGardenHouse" => (MOSS, &[(6, 3, SPRIG), (3, 5, LAUREL)]),
        "MnStPaulSummitExhibitionClub" => (
            GRAPE,
            &[(8, 8, MARQUETRY), (3, 8, QUATREFOIL), (12, 8, QUATREFOIL)],
        ),
        "MnStPaulSummitMoveStudyHouse" => (SLATE, &[(6, 3, BINDING), (4, 6, KEYS)]),
        "MnStPaulSummitPressHouse" => (SLATE, &[(3, 5, PARQUET), (6, 4, BINDING)]),
        "MnStPaulTransitHeritageHouse" => (COPPER, &[(3, 5, TRESTLE), (6, 3, RIVET)]),
        "MnStPaulWestSeventhBooks" => (GRAPE, &[(3, 9, KEYS), (7, 7, SPOOL), (11, 7, SPOOL)]),
        "MnStPaulWestsideArena" => (
            FLAX,
            &[
                (4, 8, WINDROSE),
                (2, 8, STAR),
                (8, 8, STAR),
                (8, 3, PENNONS),
            ],
        ),
        "MnStPaulWestsideCommunity" => (
            LINEN,
            &[
                (3, 8, QUATREFOIL),
                (11, 8, QUATREFOIL),
                (6, 8, PARQUET),
                (7, 3, PENNONS),
            ],
        ),
        // Markets, clinics and public services.
        "MnBemidjiMart" => (MOSS, &[(4, 3, PINE), (9, 3, PINE), (6, 5, LINSEY)]),
        "MnBemidjiPokecenter1F" => (MOSS, &[(1, 4, PINE), (7, 2, LAUREL)]),
        "MnBrainerdMart" => (GOLD, &[(4, 3, COG), (9, 3, COG), (6, 5, PARQUET)]),
        "MnBrainerdPokecenter1F" => (FLAX, &[(1, 4, COG), (7, 2, WHEAT)]),
        "MnDetroitLakesMart" => (LAKE, &[(4, 6, CANOE), (9, 3, REED)]),
        "MnDetroitLakesPokecenter1F" => (LOON, &[(1, 4, DORY), (7, 2, RAPIDS)]),
        "MnDuluthDockSupplies" => (LAKE, &[(8, 9, RUFFLES), (6, 8, REED)]),
        "MnDuluthFieldClinic" => (GLACIER, &[(1, 4, REED), (7, 2, LAUREL)]),
        "MnDuluthHillSupplies" => (MOSS, &[(5, 8, PINE), (8, 8, PINE), (9, 4, BIRCH_BARK)]),
        "MnDuluthLakeOutfitter" => (GOLD, &[(9, 4, CATTAILS), (5, 8, CANOE)]),
        "MnDuluthMaritimeCoop1F" => (LOON, &[(8, 8, WINDROSE), (6, 8, DORY), (11, 8, DORY)]),
        "MnDuluthMaritimeCoop2F" => (SLATE, &[(5, 8, RUFFLES), (8, 8, RUFFLES), (9, 4, REED)]),
        "MnDuluthMart" => (BRICK, &[(3, 6, DORY), (4, 6, RAPIDS)]),
        "MnDuluthPointOutfitter" => (BRICK, &[(5, 8, DORY), (6, 9, CANOE)]),
        "MnDuluthPokecenter1F" => (LAKE, &[(1, 4, SHELL), (7, 2, BAY)]),
        "MnDuluthToolExchange" => (GRAPE, &[(5, 8, COG), (6, 9, KEYS), (8, 8, COG)]),
        "MnElyMart" => (CEDAR, &[(9, 6, BIRCH_BARK), (5, 6, PINE), (8, 6, PINE)]),
        "MnElyPokecenter1F" => (
            GLACIER,
            &[(1, 4, PINE), (7, 2, QUATREFOIL), (8, 2, QUATREFOIL)],
        ),
        "MnGrandMaraisMart" => (LAKE, &[(5, 6, CANOE), (9, 3, STAR)]),
        "MnGrandMaraisPokecenter" => (LAKE, &[(1, 4, STAR), (8, 2, DORY), (6, 2, REED)]),
        "MnGrandRapidsMart" => (TARN, &[(10, 4, CATTAILS), (3, 6, RAPIDS)]),
        "MnGrandRapidsPokecenter1F" => (TARN, &[(1, 4, REED), (7, 2, BAY)]),
        "MnInternationalFallsMart" => (GLACIER, &[(4, 6, RUFFLES), (9, 3, SPINDLE)]),
        "MnInternationalFallsPokecenter1F" => (IRIS, &[(1, 4, SPINDLE), (7, 2, BROCADE)]),
        "MnLeechLakeCareCabin" => (CEDAR, &[(1, 4, REED), (6, 2, PINE), (8, 2, PINE)]),
        "MnMankatoMart" => (CIDER, &[(3, 6, WHEAT), (9, 3, SHEAF)]),
        "MnMankatoPokecenter1F" => (CIDER, &[(1, 4, STAR), (7, 2, WHEAT)]),
        "MnMinneapolisDepartmentStore1F" => (
            IRIS,
            &[
                (11, 4, WINDROSE),
                (5, 2, SPINDLE),
                (3, 3, TRESTLE),
                (14, 4, SPINDLE),
            ],
        ),
        "MnMinneapolisDepartmentStore2F" => (
            SLATE,
            &[(2, 3, KEYS), (7, 3, KEYS), (1, 6, BINDING), (5, 6, BINDING)],
        ),
        "MnMinneapolisDepartmentStore3F" => (LAKE, &[(9, 2, RUFFLES), (4, 5, DORY), (8, 5, DORY)]),
        "MnMinneapolisDepartmentStore4F" => (
            PLUM,
            &[
                (2, 6, HOPVINE),
                (7, 6, HOPVINE),
                (2, 1, STAR),
                (13, 1, STAR),
            ],
        ),
        "MnMinneapolisDepartmentStore5F" => (
            GOLD,
            &[
                (10, 1, PENNONS),
                (13, 1, PENNONS),
                (2, 5, COG),
                (11, 5, COG),
            ],
        ),
        "MnMinneapolisGardenShop" => (MOSS, &[(3, 6, LAUREL), (10, 3, TULIP)]),
        "MnMinneapolisMart" => (IRIS, &[(3, 6, TRESTLE), (9, 3, RIVET)]),
        "MnMinneapolisPokecenter1F" => (IRIS, &[(1, 4, RIVET), (6, 2, TRESTLE)]),
        "MnMinneapolisSouthMarket" => (FLAX, &[(3, 6, SHEAF), (4, 6, WHEAT), (9, 3, SHEAF)]),
        "MnMinneapolisStoreElevator" => (SLATE, &[(1, 1, KEYS)]),
        "MnMinneapolisSupplyCoop" => (TARN, &[(3, 6, RIVET), (4, 6, KEYS), (9, 3, RIVET)]),
        "MnMoorheadMart" => (FLAX, &[(4, 6, WHEAT), (9, 3, SHEAF), (8, 6, SHEAF)]),
        "MnMoorheadPokecenter1F" => (GOLD, &[(1, 4, SHEAF), (6, 2, WHEAT), (8, 2, RIVET)]),
        "MnRochesterMart" => (ROSE, &[(3, 6, HOPVINE), (9, 3, HEART)]),
        "MnRochesterPokecenter1F" => (ROSE, &[(0, 6, HEART), (7, 2, LAUREL)]),
        "MnSplitRockPokecenter1F" => (LOON, &[(1, 4, STAR), (6, 2, BROCADE)]),
        "MnStCloudMart" => (CEDAR, &[(4, 3, SPOOL), (9, 3, SPOOL), (6, 5, KEYS)]),
        "MnStCloudPokecenter1F" => (CEDAR, &[(1, 4, BINDING), (7, 2, KEYS)]),
        "MnStPaulEastAidClinic" => (MOSS, &[(1, 4, HEART), (6, 2, RIVET), (8, 2, RIVET)]),
        "MnStPaulFairBerrySnack" => (ROSE, &[(9, 3, BLOSSOM), (5, 6, LAUREL), (8, 6, BLOSSOM)]),
        "MnStPaulFairFestivalMail" => (IRIS, &[(9, 3, RIVET), (5, 6, KEYS), (8, 6, RIVET)]),
        "MnStPaulFairFoodHall" => (CIDER, &[(9, 3, SHEAF), (5, 6, WHEAT), (8, 6, SHEAF)]),
        "MnStPaulFairGardenStand" => (MOSS, &[(9, 2, TULIP), (5, 6, HOPVINE)]),
        "MnStPaulLowertownCafe" => (COPPER, &[(9, 3, CUP), (5, 6, BROCADE), (8, 6, CUP)]),
        "MnStPaulLowertownCrafts" => (PLUM, &[(9, 3, SPOOL), (5, 6, LINSEY), (8, 6, SPOOL)]),
        "MnStPaulLowertownExchange" => (COPPER, &[(5, 3, COG), (11, 4, MARQUETRY), (5, 6, RIVET)]),
        "MnStPaulLowertownExchange2F" => (
            PLUM,
            &[
                (2, 3, PENNONS),
                (10, 3, PENNONS),
                (0, 6, SPOOL),
                (5, 6, SPOOL),
            ],
        ),
        "MnStPaulLowertownExchange3F" => (MOSS, &[(4, 5, COG), (8, 5, COG), (6, 3, TRESTLE)]),
        "MnStPaulMart" => (LAKE, &[(4, 6, TRESTLE), (9, 3, DORY)]),
        "MnStPaulPokecenter1F" => (LAKE, &[(1, 4, REED), (6, 2, TRESTLE)]),
        "MnStPaulRiversideSupplies" => (TARN, &[(9, 3, REED), (5, 6, CANOE)]),
        "MnStPaulWestSeventhBakery" => (GOLD, &[(9, 3, CUP), (5, 6, HOPVINE), (8, 6, SHEAF)]),
        "MnWinonaMart" => (BRICK, &[(9, 3, STAR), (3, 6, BAY), (5, 6, STAR)]),
        "MnWinonaPokecenter1F" => (BRICK, &[(1, 4, STAR), (7, 2, RAPIDS)]),
        _ => return,
    };
    for &(x, y, art) in details {
        put(Print { x, y, art, inks });
    }
}
