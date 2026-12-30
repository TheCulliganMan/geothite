//! Home inlays, checkout runners and public lobby mosaics. The native
//! woven pictures, enamel seals and entrance mats stay exposed.

mod casino;
mod patterns;
mod service;

use super::Print;
use patterns::{
    Art, BAY, BINDING, BIRCH_BARK, BLOSSOM, BRAID, BROCADE, CANOE, CATTAILS, COG, CUP, DORY,
    DULCIMER, HEART, HOPVINE, KEYS, LAUREL, LINSEY, MARQUETRY, PARQUET, PENNONS, PINE, QUATREFOIL,
    RAPIDS, REED, RIVET, RUFFLES, SHEAF, SHELL, SPINDLE, SPOOL, SPRIG, STAR, TRESTLE, TULIP, WHEAT,
    WINDROSE,
};
use service::{CHECKOUT, LANDING};

impl Print {
    /// Whether this floor drawing is the four-point spindle marquetry,
    /// independent of which wood palette was used for it.
    pub fn is_spindle(&self) -> bool {
        self.art == SPINDLE
    }
}

type Inks = [[u8; 3]; 4];

const MAPLE: Inks = [
    [229, 194, 155],
    [219, 181, 140],
    [202, 158, 122],
    [187, 143, 111],
];
const WALNUT: Inks = [
    [199, 146, 96],
    [190, 131, 84],
    [172, 106, 69],
    [155, 91, 61],
];
const PORCELAIN: Inks = [
    [230, 231, 209],
    [209, 218, 195],
    [190, 206, 185],
    [173, 195, 178],
];
const MOSS: Inks = [
    [255, 241, 188],
    [200, 188, 117],
    [113, 144, 106],
    [70, 103, 94],
];
const MARITIME: Inks = [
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

pub(super) fn draw(map: &str, put: &mut impl FnMut(Print)) {
    let (inks, details): (Inks, &[(i32, i32, Art)]) = match map {
        // Homes, cabins, workshops and civic rooms.
        "MnBemidjiHeritageHouse" => (MAPLE, &[(8, 9, PINE)]),
        "MnBemidjiNorthHouse" => (WALNUT, &[(6, 5, LINSEY)]),
        "MnBemidjiShelfHouse" => (WALNUT, &[(4, 5, SPOOL)]),
        "MnBoundaryRootBeerCabin" => (WALNUT, &[(6, 5, CUP)]),
        "MnBrainerdOutfitter" => (MAPLE, &[(6, 5, CANOE)]),
        "MnDetroitLakesCanoeCabin" => (WALNUT, &[(2, 2, REED)]),
        "MnDetroitLakesRangerCabin" => (WALNUT, &[(2, 2, SPRIG)]),
        "MnDriftlessFishingGuruHouse" => (WALNUT, &[(3, 5, RAPIDS)]),
        "MnDuluthBeachShelter" => (WALNUT, &[(4, 8, SHELL)]),
        "MnDuluthBoatClub1F" => (WALNUT, &[(8, 8, WINDROSE)]),
        "MnDuluthBoatClub2F" => (WALNUT, &[(4, 6, CATTAILS)]),
        "MnDuluthCargoOffice" => (MAPLE, &[(7, 8, COG)]),
        "MnDuluthCommunityKitchen" => (WALNUT, &[(8, 9, LAUREL)]),
        "MnDuluthFisherCottage" => (WALNUT, &[(3, 7, REED)]),
        "MnDuluthForemanHome" => (WALNUT, &[(6, 8, KEYS)]),
        "MnDuluthHarborHouse" => (WALNUT, &[(4, 5, DORY)]),
        "MnDuluthHillGardenHouse" => (WALNUT, &[(5, 7, TULIP)]),
        "MnDuluthHillHouse" => (WALNUT, &[(2, 2, PINE)]),
        "MnDuluthHillRanger" => (WALNUT, &[(6, 7, BIRCH_BARK)]),
        "MnDuluthHillsideHostel1F" => (WALNUT, &[(8, 8, MARQUETRY)]),
        "MnDuluthHillsideHostel2F" => (WALNUT, &[(8, 7, BIRCH_BARK)]),
        "MnDuluthHistoryHouse" => (MAPLE, &[(3, 6, QUATREFOIL)]),
        "MnDuluthLakesideHome" => (WALNUT, &[(7, 6, CATTAILS)]),
        "MnDuluthLookoutLodge1F" => (WALNUT, &[(4, 7, PINE)]),
        "MnDuluthLookoutLodge2F" => (MAPLE, &[(3, 9, BAY)]),
        "MnDuluthPointGardenHome" => (WALNUT, &[(5, 6, HOPVINE)]),
        "MnDuluthPotteryHouse" => (WALNUT, &[(4, 9, LINSEY)]),
        "MnDuluthQuarryPractice" => (MAPLE, &[(6, 7, COG)]),
        "MnDuluthReadingHall1F" => (MAPLE, &[(7, 8, SPOOL)]),
        "MnDuluthReadingHall2F" => (MAPLE, &[(3, 8, MARQUETRY)]),
        "MnDuluthSailorClub1F" => (WALNUT, &[(8, 8, WINDROSE)]),
        "MnDuluthSailorClub2F" => (WALNUT, &[(3, 8, PINE)]),
        "MnDuluthSandHouse" => (WALNUT, &[(4, 8, SHELL)]),
        "MnDuluthSlipHouse" => (WALNUT, &[(5, 6, CUP)]),
        "MnDuluthTerraceHome" => (WALNUT, &[(6, 9, LAUREL)]),
        "MnDuluthUnionHall1F" => (MAPLE, &[(6, 6, TRESTLE)]),
        "MnDuluthUnionHall2F" => (MAPLE, &[(4, 7, PENNONS)]),
        "MnDuluthWeatherStudy1F" => (MAPLE, &[(6, 8, WINDROSE)]),
        "MnDuluthWeatherStudy2F" => (MAPLE, &[(10, 9, BAY)]),
        "MnFairBarn" => (MAPLE, &[(4, 4, WHEAT)]),
        "MnFairGrandstand" => (MAPLE, &[(3, 1, PENNONS)]),
        "MnGrandMaraisArtistHouse" => (WALNUT, &[(0, 5, BLOSSOM)]),
        "MnGrandMaraisFisherHouse" => (WALNUT, &[(0, 6, REED)]),
        "MnIcemythServicePassage" => (MAPLE, &[(4, 8, BRAID)]),
        "MnLeechLakeFisherHouse" => (WALNUT, &[(4, 5, REED)]),
        "MnMinneapolisAnglerHome" => (WALNUT, &[(3, 6, RAPIDS)]),
        "MnMinneapolisArrivalInfo" => (MAPLE, &[(4, 5, TRESTLE)]),
        "MnMinneapolisArtsStudio" => (WALNUT, &[(4, 1, SPINDLE)]),
        "MnMinneapolisBoatHouse" => (WALNUT, &[(6, 3, DORY)]),
        "MnMinneapolisBookbinder" => (MAPLE, &[(1, 4, BINDING)]),
        "MnMinneapolisBridgeHome" => (WALNUT, &[(5, 5, TRESTLE)]),
        "MnMinneapolisCedarHome" => (WALNUT, &[(6, 3, PINE)]),
        "MnMinneapolisCommunityKitchen" => (WALNUT, &[(3, 4, WHEAT)]),
        "MnMinneapolisCommunityLibrary" => (MAPLE, &[(3, 3, BINDING)]),
        "MnMinneapolisCooperativeFlat" => (WALNUT, &[(6, 3, TULIP)]),
        "MnMinneapolisCornerHome" => return casino::draw(put),
        "MnMinneapolisCouriersDesk" => (MAPLE, &[(3, 5, PARQUET)]),
        "MnMinneapolisDispatcherHouse" => (MAPLE, &[(5, 5, COG)]),
        "MnMinneapolisFieldClub" => (WALNUT, &[(4, 7, PINE)]),
        "MnMinneapolisGardenFlat" => (MAPLE, &[(4, 2, TULIP)]),
        "MnMinneapolisGardenersHome" => (MAPLE, &[(2, 2, LAUREL)]),
        "MnMinneapolisGrainExchange" => (MAPLE, &[(4, 5, WHEAT)]),
        "MnMinneapolisGreenhouse" => (MAPLE, &[(2, 2, SPRIG)]),
        "MnMinneapolisLakeCabin" => (WALNUT, &[(3, 6, BAY)]),
        "MnMinneapolisMillForemanHome" => (WALNUT, &[(6, 4, COG)]),
        "MnMinneapolisMillWorkersHouse" => (WALNUT, &[(7, 4, SHEAF)]),
        "MnMinneapolisMusicRoom" => (MAPLE, &[(2, 2, DULCIMER)]),
        "MnMinneapolisNortheastHome" => (WALNUT, &[(6, 3, SPOOL)]),
        "MnMinneapolisPatternStudio" => (WALNUT, &[(6, 3, SPINDLE)]),
        "MnMinneapolisPrintShop" => (MAPLE, &[(1, 3, BINDING)]),
        "MnMinneapolisRiverFamilyHome" => (WALNUT, &[(6, 5, CATTAILS)]),
        "MnMinneapolisRiverNaturalist" => (WALNUT, &[(1, 3, REED)]),
        "MnMinneapolisToolFlat" => (WALNUT, &[(6, 5, COG)]),
        "MnMinneapolisToolWorkshop" => (WALNUT, &[(3, 6, COG)]),
        "MnNorthShoreSmokehouse" => (WALNUT, &[(3, 5, CUP)]),
        "MnPineCountryFishingGuruHouse" => (WALNUT, &[(2, 4, REED)]),
        "MnR02Farmhouse" => (WALNUT, &[(5, 8, HOPVINE)]),
        "MnR02ToolShed" => (WALNUT, &[(3, 4, RIVET)]),
        "MnR06NeedleCabin" => (WALNUT, &[(4, 6, PINE)]),
        "MnR12RangerHut" => (MAPLE, &[(4, 6, WINDROSE)]),
        "MnR15LakeCabin" => (WALNUT, &[(4, 5, DORY)]),
        "MnR17RangerHut" => (WALNUT, &[(4, 3, PINE)]),
        "MnRainyRiverWarmingHut" => (WALNUT, &[(6, 3, CUP)]),
        "MnRiverValleyFishingGuruHouse" => (WALNUT, &[(3, 4, REED)]),
        "MnRochesterClerkHouse" => (MAPLE, &[(4, 5, RIVET)]),
        "MnRochesterPatientHouse" => (WALNUT, &[(4, 5, HOPVINE)]),
        "MnRyansHouse" => (WALNUT, &[(4, 5, SPINDLE)]),
        "MnStPaulAnglerHouse" => (WALNUT, &[(3, 7, CATTAILS)]),
        "MnStPaulArchiveAnnex" => (MAPLE, &[(6, 7, BINDING)]),
        "MnStPaulBoatCoop" => (WALNUT, &[(6, 3, DORY)]),
        "MnStPaulCapitolArchive" => (MAPLE, &[(2, 8, MARQUETRY)]),
        "MnStPaulCivicMuseum" => (MAPLE, &[(6, 8, WINDROSE)]),
        "MnStPaulCommunityHall" => (WALNUT, &[(3, 8, RIVET)]),
        "MnStPaulEastWorkshop" => (MAPLE, &[(3, 8, MARQUETRY)]),
        "MnStPaulFairAgricultureHall" => (MAPLE, &[(6, 8, WHEAT)]),
        "MnStPaulFairBreederBarn" => (MAPLE, &[(4, 8, HOPVINE)]),
        "MnStPaulFairCraftHouse" => (WALNUT, &[(6, 3, SPOOL)]),
        "MnStPaulFairExhibitionHall" => (MAPLE, &[(3, 8, SPINDLE)]),
        "MnStPaulFairInfoHouse" => (MAPLE, &[(6, 3, RIVET)]),
        "MnStPaulFairQuizPavilion" => (MAPLE, &[(6, 3, SPINDLE)]),
        "MnStPaulFreightOffice" => (MAPLE, &[(3, 8, COG)]),
        "MnStPaulSouthLandingInn" => (WALNUT, &[(7, 9, RUFFLES)]),
        "MnStPaulSouthLandingSurvey" => (MAPLE, &[(6, 8, WINDROSE)]),
        "MnStPaulStreetGardenHouse" => (WALNUT, &[(6, 3, SPRIG)]),
        "MnStPaulSummitExhibitionClub" => (MAPLE, &[(8, 8, MARQUETRY)]),
        "MnStPaulSummitMoveStudyHouse" => (MAPLE, &[(6, 3, BINDING)]),
        "MnStPaulSummitPressHouse" => (MAPLE, &[(3, 5, PARQUET)]),
        "MnStPaulTransitHeritageHouse" => (MAPLE, &[(3, 5, TRESTLE)]),
        "MnStPaulWestSeventhBooks" => (WALNUT, &[(3, 9, KEYS)]),
        "MnStPaulWestsideArena" => (MAPLE, &[(4, 8, WINDROSE)]),
        "MnStPaulWestsideCommunity" => (WALNUT, &[(3, 8, QUATREFOIL)]),
        // Markets, clinics and public services.
        "MnBemidjiMart" => (MOSS, &[(3, 2, CHECKOUT), (4, 3, PINE), (9, 3, PINE), (6, 5, LINSEY)]),
        "MnBemidjiPokecenter1F" => return service::clinic(put, MOSS, (1, 4, PINE)),
        "MnBrainerdMart" => (GOLD, &[(3, 2, CHECKOUT), (4, 3, COG), (9, 3, COG), (6, 5, PARQUET)]),
        "MnBrainerdPokecenter1F" => return service::clinic(put, GOLD, (1, 4, COG)),
        "MnDetroitLakesMart" => (LAKE, &[(3, 2, CHECKOUT), (4, 6, CANOE), (9, 3, REED)]),
        "MnDetroitLakesPokecenter1F" => return service::clinic(put, LAKE, (1, 4, DORY)),
        "MnDuluthDockSupplies" => (LAKE, &[(5, 4, CHECKOUT), (8, 9, RUFFLES), (6, 8, REED)]),
        "MnDuluthFieldClinic" => return service::clinic(put, LAKE, (1, 4, REED)),
        "MnDuluthHillSupplies" => (
            MOSS,
            &[(5, 4, CHECKOUT), (5, 8, PINE), (8, 8, PINE), (9, 4, BIRCH_BARK)],
        ),
        "MnDuluthLakeOutfitter" => (GOLD, &[(5, 4, CHECKOUT), (9, 4, CATTAILS), (5, 8, CANOE)]),
        "MnDuluthMaritimeCoop1F" => (
            MARITIME,
            &[(5, 4, CHECKOUT), (8, 8, WINDROSE), (6, 8, DORY), (11, 8, DORY)],
        ),
        "MnDuluthMaritimeCoop2F" => (
            SLATE,
            &[(5, 4, CHECKOUT), (5, 8, RUFFLES), (8, 8, RUFFLES), (9, 4, REED)],
        ),
        "MnDuluthMart" => (BRICK, &[(3, 2, CHECKOUT), (3, 6, DORY), (4, 6, RAPIDS)]),
        "MnDuluthPointOutfitter" => (BRICK, &[(5, 4, CHECKOUT), (5, 8, DORY), (6, 9, CANOE)]),
        "MnDuluthPokecenter1F" => return service::clinic(put, ROSE, (1, 4, SHELL)),
        "MnDuluthToolExchange" => (
            GRAPE,
            &[(5, 4, CHECKOUT), (5, 8, COG), (6, 9, KEYS), (8, 8, COG)],
        ),
        "MnElyMart" => (CEDAR, &[(3, 2, CHECKOUT), (9, 6, BIRCH_BARK), (5, 6, PINE), (8, 6, PINE)]),
        "MnElyPokecenter1F" => return service::clinic(put, MOSS, (1, 4, PINE)),
        "MnGrandMaraisMart" => (LAKE, &[(3, 2, CHECKOUT), (5, 6, CANOE), (9, 3, STAR)]),
        "MnGrandMaraisPokecenter" => return service::clinic(put, IRIS, (1, 4, STAR)),
        "MnGrandRapidsMart" => (TARN, &[(3, 2, CHECKOUT), (10, 4, CATTAILS), (3, 6, RAPIDS)]),
        "MnGrandRapidsPokecenter1F" => return service::clinic(put, GOLD, (1, 4, REED)),
        "MnInternationalFallsMart" => (
            GLACIER,
            &[(3, 2, CHECKOUT), (4, 6, RUFFLES), (9, 3, SPINDLE)],
        ),
        "MnInternationalFallsPokecenter1F" => return service::clinic(put, IRIS, (1, 4, SPINDLE)),
        "MnLeechLakeCareCabin" => return service::clinic(put, MOSS, (1, 4, REED)),
        "MnMankatoMart" => (CIDER, &[(3, 2, CHECKOUT), (3, 6, WHEAT), (9, 3, SHEAF)]),
        "MnMankatoPokecenter1F" => return service::clinic(put, ROSE, (1, 4, STAR)),
        "MnMinneapolisDepartmentStore1F" => (
            IRIS,
            &[
                (1, 1, LANDING),
                (11, 4, WINDROSE),
                (5, 2, SPINDLE),
                (3, 3, TRESTLE),
                (14, 4, SPINDLE),
            ],
        ),
        "MnMinneapolisDepartmentStore2F" => (
            SLATE,
            &[
                (1, 1, LANDING),
                (2, 3, KEYS),
                (7, 3, KEYS),
                (1, 6, BINDING),
                (5, 6, BINDING),
            ],
        ),
        "MnMinneapolisDepartmentStore3F" => (
            LAKE,
            &[
                (1, 1, LANDING),
                (9, 2, RUFFLES),
                (4, 5, DORY),
                (8, 5, DORY),
            ],
        ),
        "MnMinneapolisDepartmentStore4F" => (
            PLUM,
            &[
                (1, 1, LANDING),
                (2, 6, HOPVINE),
                (7, 6, HOPVINE),
                (13, 1, STAR),
            ],
        ),
        "MnMinneapolisDepartmentStore5F" => (
            GOLD,
            &[
                (1, 1, LANDING),
                (10, 1, PENNONS),
                (13, 1, PENNONS),
                (2, 5, COG),
                (11, 5, COG),
            ],
        ),
        "MnMinneapolisGardenShop" => (MOSS, &[(3, 2, CHECKOUT), (3, 6, LAUREL), (10, 3, TULIP)]),
        "MnMinneapolisMart" => (IRIS, &[(3, 2, CHECKOUT), (3, 6, TRESTLE), (9, 3, RIVET)]),
        "MnMinneapolisPokecenter1F" => return service::clinic(put, IRIS, (1, 4, RIVET)),
        "MnMinneapolisSouthMarket" => (FLAX, &[(3, 3, SHEAF), (4, 6, WHEAT)]),
        "MnMinneapolisStoreElevator" => (SLATE, &[(1, 1, KEYS)]),
        "MnMinneapolisSupplyCoop" => (TARN, &[(3, 3, RIVET), (8, 6, KEYS)]),
        "MnMoorheadMart" => (
            FLAX,
            &[(3, 2, CHECKOUT), (4, 6, WHEAT), (9, 3, SHEAF), (8, 6, SHEAF)],
        ),
        "MnMoorheadPokecenter1F" => return service::clinic(put, GOLD, (1, 4, SHEAF)),
        "MnRochesterMart" => (ROSE, &[(3, 2, CHECKOUT), (3, 6, HOPVINE), (9, 3, HEART)]),
        "MnRochesterPokecenter1F" => return service::clinic(put, ROSE, (7, 2, LAUREL)),
        "MnSplitRockPokecenter1F" => return service::clinic(put, LAKE, (1, 4, STAR)),
        "MnStCloudMart" => (CEDAR, &[(3, 2, CHECKOUT), (4, 3, SPOOL), (9, 3, SPOOL), (6, 5, KEYS)]),
        "MnStCloudPokecenter1F" => return service::clinic(put, MOSS, (1, 4, BINDING)),
        "MnStPaulEastAidClinic" => return service::clinic(put, MOSS, (1, 4, HEART)),
        "MnStPaulFairBerrySnack" => (
            ROSE,
            &[(3, 2, CHECKOUT), (9, 3, BLOSSOM), (5, 6, LAUREL), (8, 6, BLOSSOM)],
        ),
        "MnStPaulFairFestivalMail" => (
            IRIS,
            &[(3, 2, CHECKOUT), (9, 3, RIVET), (5, 6, KEYS), (8, 6, RIVET)],
        ),
        "MnStPaulFairFoodHall" => (
            CIDER,
            &[(3, 2, CHECKOUT), (9, 3, SHEAF), (5, 6, WHEAT), (8, 6, SHEAF)],
        ),
        "MnStPaulFairGardenStand" => (MOSS, &[(3, 2, CHECKOUT), (9, 2, TULIP), (5, 6, HOPVINE)]),
        "MnStPaulLowertownCafe" => (
            COPPER,
            &[(3, 2, CHECKOUT), (9, 3, CUP), (5, 6, BROCADE), (8, 6, CUP)],
        ),
        "MnStPaulLowertownCrafts" => (
            PLUM,
            &[(3, 2, CHECKOUT), (9, 3, SPOOL), (5, 6, LINSEY), (8, 6, SPOOL)],
        ),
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
        "MnStPaulMart" => (LAKE, &[(3, 2, CHECKOUT), (4, 6, TRESTLE), (9, 3, DORY)]),
        "MnStPaulPokecenter1F" => return service::clinic(put, LAKE, (1, 4, REED)),
        "MnStPaulRiversideSupplies" => (TARN, &[(3, 2, CHECKOUT), (9, 3, REED), (5, 6, CANOE)]),
        "MnStPaulWestSeventhBakery" => (
            GOLD,
            &[(3, 2, CHECKOUT), (9, 3, CUP), (5, 6, HOPVINE), (8, 6, SHEAF)],
        ),
        "MnWinonaMart" => (BRICK, &[(3, 2, CHECKOUT), (9, 3, STAR), (3, 6, BAY), (5, 6, STAR)]),
        "MnWinonaPokecenter1F" => return service::clinic(put, ROSE, (1, 4, STAR)),
        _ => return,
    };
    for &(x, y, art) in details {
        put(Print { x, y, art, inks });
    }
}
