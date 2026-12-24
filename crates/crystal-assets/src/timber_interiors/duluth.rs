//! Homes on the Duluth hillside and around the harbor. Each drawing uses
//! the house bank's original movement quadrants, including a paired mat.
//! Dots alternate the two floor tiles. Fixtures and rugs use whole squares.

pub(crate) use super::st_cloud::Plan;

pub(crate) fn plan(name: &str) -> Option<Plan> {
    Some(match name {
        "MnDuluthWeaverHome" => WEAVER,
        "MnDuluthPrintFlat" => PRINT,
        "MnDuluthOrchardHouse" => ORCHARD,
        "MnDuluthLakeviewFlat" => LAKEVIEW,
        "MnDuluthPilotHouse" => PILOT,
        "MnDuluthBicycleHouse" => BICYCLE,
        "MnDuluthClockmakerHome" => CLOCK,
        "MnDuluthRailFlat" => RAIL,
        "MnDuluthMusicHouse" => MUSIC,
        "MnDuluthGlassHouse" => GLASS,
        _ => return None,
    })
}

const OAK: [&str; 2] = ["oakBoard", "oakJoin"];
const BIRCH: [&str; 2] = ["lakePlankEnd", "lakePlank"];
const PARQUET: [&str; 2] = ["shoreChevronL", "shoreChevronR"];

// The loom spans two full bays. A clear step in front of the shuttle
// separates the work area from the finished piece below the bed.
const WEAVER: Plan = Plan {
    bank: "house",
    width: 5,
    exit: (4, 7),
    blocks: &[
        0x0a, 0x03, 0x03, 0x03, 0x0a, // yarn and windows
        0x0a, 0x0a, 0x0f, 0x0f, 0x0a, // loom, bed
        0x0a, 0x0f, 0x0f, 0x0f, 0x0f, // range
        0x0f, 0x0f, 0x0b, 0x0f, 0x0f, // entry
    ],
    palette: "lakeQuilt",
    floor: BIRCH,
    drawing: &[
        "lakeFabricA lakeFabricA lakeDrapeWest lakePaneA lakePaneB lakePaneA lakePaneB lakeDrapeEast displayloom displaythread",
        "lakeFabricB lakeFabricB lakeSill lakeSill lakeSill lakeSill lakeSill lakeSill capitalTextilesL capitalTextilesR",
        "shoreLoomA shoreLoomB shoreLoomC shoreLoomD . . lakeRay lakeGlint lakeCoverA lakeCoverB",
        "shoreLoomE shoreLoomF shoreLoomG shoreLoomH . . . . lakeCoverC lakeCoverD",
        "lakeRangeA lakeRangeB . . . lakeWeaveA lakeWeaveB lakeWeaveC . lakeEast",
        "lakeRangeC lakeRangeD . . . lakeWeaveD lakeWeaveE lakeWeaveF . lakeEast",
        "lakeWest . . . . . . . . lakeEast",
        "lakeSW lakeFoot lakeFoot lakeFoot violetExitL violetExitR lakeFoot lakeFoot lakeFoot lakeSE",
    ],
};

// Proofs dry beside the press. Paper, ink and the easel stay on that
// side of the flat, leaving the entire west aisle for the sleeping nook.
const PRINT: Plan = Plan {
    bank: "house",
    width: 4,
    exit: (2, 9),
    blocks: &[
        0x0a, 0x03, 0x03, 0x0a, // prints
        0x06, 0x0f, 0x0a, 0x0a, // bunk, press
        0x0f, 0x0a, 0x0f, 0x07, // table
        0x06, 0x0f, 0x0f, 0x0a, // paint
        0x0f, 0x0b, 0x0f, 0x0f, // entry
    ],
    palette: "shoreInk",
    floor: OAK,
    drawing: &[
        "mplsPier mplsPrint cityView4x1A cityView4x1B cityView4x1C cityView4x1D mplsPrint mplsPier",
        "mixedBooks potleaf oakShadeJoin oakShade oakShadeJoin oakShade capitalPressL capitalPressR",
        "pillow oakShadeJoin . . shoreProofA shoreProofB mplsPressHead mplsEasel",
        "bedSpread7 . . . shoreProofC shoreProofD mplsPressBed walnutDrawers",
        "oakWestShade . leftBenchcup rightBenchbread oakShade oakShadeJoin oakShade displaystamp",
        "oakWest . leftApronteapot rightApronpie . . . paper",
        "displaykettle . oakShade wovenpaint7A wovenpaint7B . workPaintA workPaintB",
        "stove . . wovenpaint7C wovenpaint7D . workPaintC workPaintD",
        "oakWestShade . . . . . oakShade oakEastShade",
        "oakWestCorner cloudSill cranberryExitL cranberryExitR cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// Herbs in the glazed bay, jam on the cool side of the range. The
// breakfast table and the pantry both face the long open center aisle.
const ORCHARD: Plan = Plan {
    bank: "house",
    width: 6,
    exit: (8, 7),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x03, 0x03, 0x0a, // conservatory
        0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, // bed, range
        0x06, 0x0a, 0x0f, 0x0f, 0x0f, 0x0a, // breakfast, jam
        0x0f, 0x0f, 0x0f, 0x0f, 0x0b, 0x0f, // entry
    ],
    palette: "lakeGarden",
    floor: BIRCH,
    drawing: &[
        "lakePanel displayrose lakeLeafA lakeLeafB lakeBasilA lakeBasilB lakePaneA lakePaneB lakePaneA lakePaneB displayfruit displayjar",
        "potrose lakeCup lakeLeafC lakeLeafD lakeBasilC lakeBasilD lakeSill lakeSill lakeSill lakeSill capitalDishesL capitalDishesR",
        "lakeCoverA lakeCoverB . . . . lakeRay lakeGlint lakeRay lakeGlint lakeRangeA lakeRangeB",
        "lakeCoverC lakeCoverD . . . . . . . . lakeRangeC lakeRangeD",
        "potleaf . lakeToastA lakeToastB . wovendaisy5A wovendaisy5B . . . capitalJarsL capitalJarsR",
        "lakeCloset . lakeToastC lakeToastD . wovendaisy5C wovendaisy5D . . . capitalDrawersL capitalDrawersR",
        "lakeWest . . . . . . . . . . lakeEast",
        "lakeSW lakeFoot lakeFoot lakeFoot lakeFoot lakeFoot lakeFoot lakeFoot spruceExitL spruceExitR lakeFoot lakeSE",
    ],
};

// A low panoramic window above the student's field notes. The sample
// cabinet faces the open east aisle beside the fossil table.
const LAKEVIEW: Plan = Plan {
    bank: "house",
    width: 5,
    exit: (2, 7),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x03, 0x0a, // bay, books
        0x06, 0x0f, 0x0f, 0x0f, 0x0a, // bunk, samples
        0x06, 0x0f, 0x0f, 0x0a, 0x0f, // fossil table
        0x0f, 0x0b, 0x0f, 0x0f, 0x0f, // entry
    ],
    palette: "shoreSlate",
    floor: PARQUET,
    drawing: &[
        "displaymap lantern shoreBayA shoreBayB shoreBayC shoreBayD mplsSash mplsSash displayrock mixedBooks",
        "fieldJournals books shoreBayE shoreBayF shoreBayG shoreBayH oakShadeJoin oakShade capitalScaleL capitalScaleR",
        "pillow . . . . . . . cloudGraySlab cloudRoseSlab",
        "bedSpread4 . . . . . . . cloudGrayCut cloudRoseCut",
        "displaykettle . selvedge2x0LA wovenmap2A wovenmap2B selvedge2x0RA workFossilA workFossilB . oakEast",
        "stove . selvedge2x0LB wovenmap2C wovenmap2D selvedge2x0RB workFossilC workFossilD . oakEast",
        "oakWest . . . . . . . . oakEast",
        "oakWestCorner cloudSill indigoExitL indigoExitR cloudSill cloudSill cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// The pilot can look over the chart table straight at the lift bridge.
// A compass rose sits between the galley and the berth's return aisle.
const PILOT: Plan = Plan {
    bank: "house",
    width: 5,
    exit: (6, 9),
    blocks: &[
        0x0a, 0x03, 0x03, 0x03, 0x0a, // lift bridge
        0x0a, 0x0f, 0x0f, 0x0f, 0x0a, // berth, hull model
        0x06, 0x0f, 0x0a, 0x0f, 0x07, // chart
        0x0f, 0x0f, 0x0f, 0x0f, 0x07, // galley
        0x0f, 0x0f, 0x0f, 0x0b, 0x0f, // entry
    ],
    palette: "shorePilot",
    floor: OAK,
    drawing: &[
        "oars displaybell dlLiftA dlLiftB dlLiftC dlLiftD dlLiftE dlLiftF displaywind displayboat",
        "dlLockerA dlLockerB oakShadeJoin oakShade oakShadeJoin oakShade oakShadeJoin oakShade dlGaugesA dlGaugesB",
        "mplsHeadboardLeft mplsHeadboardRight . . . . . . dlSkiffA dlSkiffB",
        "mplsQuiltLeft mplsQuiltRight . . . . . . dlSkiffC dlSkiffD",
        "displayboots . . . dlChartA dlChartB . . . receiver",
        "travelChest . . . dlChartC dlChartD . . . ledger",
        "oakWestShade shoreRoseA shoreRoseB shoreRoseC shoreRoseD oakShadeJoin . . . displaykettle",
        "oakWest shoreRoseE shoreRoseF shoreRoseG shoreRoseH . . . . stove",
        "oakWest . . . . . . . . oakEastShade",
        "oakWestCorner cloudSill cloudSill cloudSill cloudSill cloudSill indigoExitL indigoExitR cloudSill oakEastCorner",
    ],
};

// The full bicycle and pegboard occupy the same bench. Leave a square
// behind the wheels for the mechanic and a clear approach along the front.
const BICYCLE: Plan = Plan {
    bank: "house",
    width: 6,
    exit: (4, 7),
    blocks: &[
        0x0a, 0x03, 0x03, 0x03, 0x0a, 0x0a, // high windows
        0x06, 0x0f, 0x0a, 0x0f, 0x0f, 0x0a, // table, bed
        0x0a, 0x0f, 0x0f, 0x0a, 0x0a, 0x0a, // stove, cycle and tools
        0x0f, 0x0f, 0x0b, 0x0f, 0x0f, 0x0f, // entry
    ],
    palette: "shoreSpoke",
    floor: OAK,
    drawing: &[
        "mplsPier mplsBike mplsArchLeft mplsArchRight mplsArchLeft mplsArchRight mplsArchLeft mplsArchRight mplsBike mplsPier mplsSash mplsSash",
        "mplsLocker travelChest oakShadeJoin oakShade oakShadeJoin oakShade oakShadeJoin oakShade capitalToolsL capitalToolsR books potleaf",
        "displayboots . . . leftBenchmug rightBenchmap . . oakShade oakShadeJoin mplsHeadboardLeft mplsHeadboardRight",
        "sideboard . . . leftApronbread rightApronglass . . . . mplsQuiltLeft mplsQuiltRight",
        "mplsKettleLeft mplsKettleRight wovengear3A wovengear3B oakShade oakShadeJoin shoreBikeA shoreBikeB shoreBikeC shoreBikeD workRailLeft workRailRight",
        "kitchenRackSW kitchenRackSE wovengear3C wovengear3D . . shoreBikeE shoreBikeF shoreBikeG shoreBikeH toolsTable planes",
        "oakWestShade oakShadeJoin . . . . oakShade oakShadeJoin oakShade oakShadeJoin oakShade oakEastShade",
        "oakWestCorner cloudSill cloudSill cloudSill cranberryExitL cranberryExitR cloudSill cloudSill cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// The tall case clock continues down the west wall to the repair bench.
const CLOCK: Plan = Plan {
    bank: "house",
    width: 5,
    exit: (4, 9),
    blocks: &[
        0x0a, 0x0a, 0x03, 0x03, 0x0a, // clock face
        0x0a, 0x0f, 0x0f, 0x0f, 0x07, // pendulum, bunk
        0x06, 0x0a, 0x0f, 0x0f, 0x07, // gears
        0x0f, 0x0f, 0x0f, 0x0a, 0x0f, // supper
        0x0f, 0x0f, 0x0b, 0x0f, 0x0f, // entry
    ],
    palette: "shoreWalnut",
    floor: PARQUET,
    drawing: &[
        "shoreClockA shoreClockB displaygear displaybell woodView4x1A woodView4x1B woodView4x1C woodView4x1D lantern portrait",
        "shoreClockC shoreClockD capitalToolsL capitalToolsR oakShadeJoin oakShade oakShadeJoin oakShade books displayclock",
        "shoreClockE shoreClockF . . . . . . . pillow",
        "shoreClockG shoreClockH . . . . . . . bedSpread5",
        "toolsTable . leftBenchclock rightBenchgear . . wovenclock5A wovenclock5B . displayteapot",
        "walnutDrawers . leftAprongear rightApronclock . . wovenclock5C wovenclock5D . stove",
        "oakWest . . . . . dlSupperA dlSupperB . oakEast",
        "oakWest . . . . . dlSupperC dlSupperD . oakEast",
        "oakWest . . . . . . . . oakEast",
        "oakWestCorner cloudSill cloudSill cloudSill flaxExitL flaxExitR cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// A narrow railway apartment with the model line running across its
// width. The gap at the east end connects the bed to the front door.
const RAIL: Plan = Plan {
    bank: "house",
    width: 4,
    exit: (4, 9),
    blocks: &[
        0x0a, 0x03, 0x03, 0x0a, // schedule
        0x06, 0x0f, 0x0f, 0x0a, // berth
        0x0a, 0x0a, 0x0f, 0x07, // railway
        0x0f, 0x0f, 0x0f, 0x07, // range
        0x0f, 0x0f, 0x0b, 0x0f, // entry
    ],
    palette: "lakeRace",
    floor: BIRCH,
    drawing: &[
        "displaytrain displayticket lakePaneA lakePaneB lakePaneA lakePaneB railClockLeft railClockRight",
        "capitalSchedule capitalBinders lakeSill lakeSill lakeSill lakeSill capitalLogL capitalLogR",
        "lakeCloset . lakeRay lakeGlint lakeRay lakeGlint lakeCoverA lakeCoverB",
        "travelChest . . . . . lakeCoverC lakeCoverD",
        "shoreTrainA shoreTrainB shoreTrainC shoreTrainD . . . lakeCup",
        "shoreTrainE shoreTrainF shoreTrainG shoreTrainH . . . sideboard",
        "lakeWest . . lakeRaceA lakeRaceB lakeRaceC . displaybread",
        "lakeWest . . lakeRaceD lakeRaceE lakeRaceF . stove",
        "lakeWest . . . . . . lakeEast",
        "lakeSW lakeFoot lakeFoot lakeFoot cranberryExitL cranberryExitR lakeFoot lakeSE",
    ],
};

// The short bookcase splits the apartment from the recital room. There
// is room to approach the piano from its entire front edge.
const MUSIC: Plan = Plan {
    bank: "house",
    width: 7,
    exit: (6, 9),
    blocks: &[
        0x0a, 0x03, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // music library
        0x0a, 0x0f, 0x0d, 0x0f, 0x0a, 0x0a, 0x0a, // piano and bass
        0x0f, 0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x07, // dining alcove
        0x06, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, 0x07, // sitting area
        0x0f, 0x0f, 0x0f, 0x0b, 0x0f, 0x0f, 0x0f, // entry
    ],
    palette: "shoreRecital",
    floor: PARQUET,
    drawing: &[
        "lantern portrait mplsArchLeft mplsArchRight mplsPier mplsNote mplsNote mplsPier mplsArchLeft mplsArchRight mplsArchLeft mplsArchRight mplsNote lantern",
        "orchidShelf books oakShadeJoin oakShade mixedBooks displayquill displaysheet mixedBooks displaylamp books mixedBooks displaysheet potleaf mplsAmp",
        "mplsHeadboardLeft mplsHeadboardRight . . books . . . shoreKeysA shoreKeysB shoreKeysC shoreKeysD shoreBassA shoreBassB",
        "mplsQuiltLeft mplsQuiltRight . . . . . . shoreKeysE shoreKeysF shoreKeysG shoreKeysH shoreBassC shoreBassD",
        "oakWest . leftBenchbread rightBenchteapot . . . . . . . . . displaystack",
        "oakWest . leftApronpie rightApronmug . selvedge3x1LA wovensheet3A wovensheet3B selvedge3x1RA . . . . sideboard",
        "displaykettle . . . . selvedge3x1LB wovensheet3C wovensheet3D selvedge3x1RB . dlSetteeA dlSetteeB . mixedBooks",
        "stove . . . . . . . . . dlCabinetA dlCabinetB . potleaf",
        "oakWest . . . . . . . . . . . . oakEast",
        "oakWestCorner cloudSill cloudSill cloudSill cloudSill cloudSill cranberryExitL cranberryExitR cloudSill cloudSill cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// Daylight across a single long cutting table. The west lane continues
// past the kitchen and sitting room to the artisan's private quarters.
const GLASS: Plan = Plan {
    bank: "house",
    width: 6,
    exit: (2, 11),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // glass wall
        0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, // bed, supplies
        0x06, 0x0f, 0x0a, 0x0a, 0x0f, 0x07, // cutting bench
        0x06, 0x0f, 0x0f, 0x0f, 0x0f, 0x07, // long aisle
        0x0f, 0x0f, 0x0f, 0x0a, 0x0f, 0x0a, // breakfast, range
        0x0f, 0x0b, 0x0f, 0x0f, 0x0f, 0x0f, // entry
    ],
    palette: "shoreGlass",
    floor: OAK,
    drawing: &[
        "mplsPier lantern cloudLightNW cloudLightNE shoreGlassA shoreGlassB shoreGlassC shoreGlassD cloudLightNW cloudLightNE lantern mplsPier",
        "books potrose cloudLightSW cloudLightSE shoreGlassE shoreGlassF shoreGlassG shoreGlassH cloudLightSW cloudLightSE displaypaint displaycanvas",
        "lakeCoverA lakeCoverB oakShade oakShadeJoin shoreRayA shoreRayB shoreRayC shoreRayD oakShade oakShadeJoin workPaintA workPaintB",
        "lakeCoverC lakeCoverD . . . . . . . . workPaintC workPaintD",
        "mixedBooks . . . shoreCutA shoreCutB leftBenchcanvas rightBenchbrushes . . . mplsEasel",
        "walnutDrawers . . . shoreCutC shoreCutD leftApronpaint rightApronglass . . . travelChest",
        "potiris . . . oakShade oakShadeJoin oakShade oakShadeJoin . . . potleaf",
        "sideboard . . . . . . . . . . flourBin",
        "oakWest . . . wovensun7A wovensun7B leftBenchfruit rightBenchteapot . . mplsKettleLeft mplsKettleRight",
        "oakWest . . . wovensun7C wovensun7D leftApronbread rightApronmug . . kitchenRackSW kitchenRackSE",
        "oakWest . . . . . oakShade oakShadeJoin . . oakShade oakEastShade",
        "oakWestCorner cloudSill violetExitL violetExitR cloudSill cloudSill cloudSill cloudSill cloudSill cloudSill cloudSill oakEastCorner",
    ],
};
