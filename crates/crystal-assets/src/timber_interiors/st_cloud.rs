//! St. Cloud rooms use the pack's house and facility collision banks.
//! Registration and the flat painter read the same block rows. Each pair
//! of drawing rows covers one block row, with dots for continuous flooring.

use anyhow::{Context, Result, ensure};

use super::{Collection, Interior};

pub(crate) struct Plan {
    pub(crate) bank: &'static str,
    /// Width in 32-pixel metatiles.
    pub(crate) width: u16,
    pub(crate) blocks: &'static [u16],
    /// Left half of the return mat in movement squares.
    pub(crate) exit: (u16, u16),
    pub(super) palette: &'static str,
    pub(super) floor: [&'static str; 2],
    pub(super) drawing: &'static [&'static str],
}

pub(crate) fn plan(name: &str) -> Option<Plan> {
    Some(match name {
        "MnStCloudCutterHome" => CUTTER_HOME,
        "MnStCloudBridgeHouse" => BRIDGE_HOUSE,
        "MnStCloudStudentFlat" => STUDENT_FLAT,
        "MnStCloudDepotDuplex" => DEPOT_DUPLEX,
        "MnStCloudStoneWorks" => STONE_WORKS,
        "MnStCloudCampusLibrary" => CAMPUS_LIBRARY,
        "MnStCloudRiverCafe" => RIVER_CAFE,
        _ => return None,
    })
}

impl Plan {
    pub(super) fn project(
        &self,
        map: &str,
        art: &'static Collection,
        bank: &str,
        width: usize,
        blocks: &[u16],
    ) -> Result<Option<Interior>> {
        if self.bank != bank || usize::from(self.width) != width || self.blocks != blocks {
            return Ok(None);
        }
        let mut cells = Vec::with_capacity(blocks.len() * 4);
        for (y, row) in self.drawing.iter().enumerate() {
            let tiles = row.split_ascii_whitespace();
            ensure!(
                tiles.clone().count() == width * 2,
                "{map} row {y} width"
            );
            for (x, tile) in tiles.enumerate() {
                let block = blocks
                    .get(y / 2 * width + x / 2)
                    .with_context(|| format!("{map} block at ({x},{y})"))?;
                let tile = if tile == "." {
                    self.floor[(x + y) % 2]
                } else {
                    tile
                };
                let cell = art
                    .classic_cell(tile, *block, self.palette)
                    .with_context(|| format!("{map} tile {tile} at ({x},{y})"))?;
                cells.push(Some(cell));
            }
        }
        ensure!(cells.len() == blocks.len() * 4, "{map} room height");
        Ok(Some(Interior { sheet: None, cells }))
    }
}

const BOARDS: [&str; 2] = ["oakBoard", "oakJoin"];

// The family keeps a small engraving vise by the east window. Leave the
// south face of the stone free so its unfinished work can be examined.
const CUTTER_HOME: Plan = Plan {
    bank: "house",
    width: 5,
    exit: (4, 7),
    blocks: &[
        0x0a, 0x03, 0x03, 0x0a, 0x0a, // cupboards
        0x0a, 0x0f, 0x0f, 0x0f, 0x0a, // bed and vise
        0x0f, 0x0a, 0x0f, 0x0f, 0x01, // dining nook
        0x0f, 0x0f, 0x0b, 0x0f, 0x0f, // entry
    ],
    palette: "timberBrickyard",
    floor: BOARDS,
    drawing: &[
        "portrait lantern woodView4x0A woodView4x0B woodView4x0C woodView4x0D workRailLeft workRailRight mplsSash mplsSash",
        "books mixedBooks oakShadeJoin oakShade oakShadeJoin oakShade displayrock displaymallet planes walnutDrawers",
        "mplsHeadboardLeft mplsHeadboardRight . selvedge4x2LA wovenrock4A wovenrock4B selvedge4x2RA oakShadeJoin cloudViseNW cloudViseNE",
        "mplsQuiltLeft mplsQuiltRight . selvedge4x2LB wovenrock4C wovenrock4D selvedge4x2RB . cloudViseSW cloudViseSE",
        "oakWestShade oakShadeJoin leftBenchmug rightBenchbread . . . . oakShade oakEastShade",
        "oakWest . leftApronkettle rightAproncloth . . . . . potrose",
        "oakWest . oakShade oakShadeJoin . . . . . oakEastShade",
        "oakWestCorner cloudSill cloudSill cloudSill cranberryExitL cranberryExitR cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// The watch desk and log sit below the bridge chart. A broad aisle beside
// the long breakfast table leads directly back to the offset doorway.
const BRIDGE_HOUSE: Plan = Plan {
    bank: "house",
    width: 5,
    exit: (2, 9),
    blocks: &[
        0x0a, 0x03, 0x0a, 0x03, 0x0a, // river windows
        0x06, 0x0f, 0x0f, 0x0f, 0x0a, // bedroom
        0x0a, 0x0f, 0x0a, 0x0f, 0x07, // log, table
        0x02, 0x0f, 0x0f, 0x0f, 0x0a, // range
        0x0f, 0x0b, 0x0f, 0x0f, 0x0f, // entry
    ],
    palette: "timberHarbor",
    floor: BOARDS,
    drawing: &[
        "chart oars timber cloudBridgeWest cloudBridgePier cloudBridgeSpan cloudBridgeEast timber lantern portrait",
        "receiver dispatch oakShadeJoin oakShade displayboat displaybell oakShadeJoin oakShade orchidShelf walnutDrawers",
        "mixedBooks oakShadeJoin . selvedge2x0LA wovenmap2A wovenmap2B selvedge2x0RA . mplsHeadboardLeft mplsHeadboardRight",
        "sideboard . . selvedge2x0LB wovenmap2C wovenmap2D selvedge2x0RB . mplsQuiltLeft mplsQuiltRight",
        "leftBenchmap rightBenchclock . . leftBenchbread rightBenchmug . . oakShade potleaf",
        "leftApronquill rightApronbook . . leftApronfruit rightApronkettle . . . flourBin",
        "oakWestShade oakShadeJoin . . oakShade oakShadeJoin . . mplsKettleLeft mplsKettleRight",
        "potagave . . . . . . . kitchenRackSW kitchenRackSE",
        "oakWestShade . . . . . . . oakShade oakEastShade",
        "oakWestCorner cloudSill indigoExitL indigoExitR cloudSill cloudSill cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// Two independent sleeping and study bays share a kitchenette. The short
// partition stops at row 3, leaving both sides open to the front hall.
const STUDENT_FLAT: Plan = Plan {
    bank: "house",
    width: 6,
    exit: (6, 7),
    blocks: &[
        0x0a, 0x0a, 0x03, 0x11, 0x0a, 0x0a, // desks
        0x06, 0x0f, 0x0f, 0x06, 0x0f, 0x07, // beds and divider
        0x06, 0x0a, 0x0f, 0x0f, 0x0f, 0x01, // kitchenette
        0x0f, 0x0f, 0x0f, 0x0b, 0x0f, 0x0f, // entry
    ],
    palette: "timberStudio",
    floor: BOARDS,
    drawing: &[
        "displaycanvas calendar mplsSash mplsSash cityView2x1A cityView2x1B timber lantern mplsSash mplsSash displaybook displayloobit",
        "mixedBooks potiris screen keyboard oakShadeJoin oakShade books oakShade readingLedgerL readingLedgerR readingLamp fieldJournals",
        "pillow oakShadeJoin oakShade oakShadeJoin . . mixedBooks . oakShade oakShadeJoin oakShade pillow",
        "bedSpread7 . . . . . potleaf . . . . bedSpread2",
        "pickles . mplsKettleLeft mplsKettleRight . . oakShade . wovenbook7A wovenbook7B . oakEastShade",
        "flourBin . kitchenRackSW kitchenRackSE . . . . wovenbook7C wovenbook7D . travelChest",
        "oakWestShade . oakShade oakShadeJoin . . . . . . . oakEastShade",
        "oakWestCorner cloudSill cloudSill cloudSill cloudSill cloudSill violetExitL violetExitR cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// Narrow railway flat. The shift card hangs just below the station clock.
const DEPOT_DUPLEX: Plan = Plan {
    bank: "house",
    width: 4,
    exit: (4, 9),
    blocks: &[
        0x0a, 0x03, 0x0a, 0x0a, // time clock
        0x06, 0x0f, 0x0f, 0x07, // bunk
        0x0a, 0x0f, 0x0f, 0x07, // writing table
        0x0f, 0x0f, 0x0f, 0x0a, // galley
        0x0f, 0x0f, 0x0b, 0x0f, // entry
    ],
    palette: "timberPrint",
    floor: BOARDS,
    drawing: &[
        "displaytrain calendar cityView2x0A cityView2x0B railClockLeft railClockRight mplsTruss mplsSash",
        "mplsLocker travelChest oakShadeJoin oakShade dispatch cloudShiftCard books displayticket",
        "pillow oakShadeJoin . . oakShade oakShadeJoin oakShade mixedBooks",
        "bedSpread3 . . . . . . walnutDrawers",
        "leftBenchletters rightBenchstack . woventrain5A woventrain5B . . potdaisy",
        "leftApronstamp rightApronticket . woventrain5C woventrain5D . . pickles",
        "oakWestShade oakShadeJoin . . . . mplsKettleLeft mplsKettleRight",
        "oakWest . . . . . kitchenRackSW kitchenRackSE",
        "oakWest . . . . . oakShade oakEastShade",
        "oakWestCorner cloudSill cloudSill cloudSill flaxExitL flaxExitR cloudSill oakEastCorner",
    ],
};

// A work bay to the west, an order counter to the east. The island below
// the vise presents the two polished cuts on the side facing the entrance.
const STONE_WORKS: Plan = Plan {
    bank: "facility",
    width: 6,
    exit: (4, 9),
    blocks: &[
        0x02, 0x02, 0x01, 0x01, 0x02, 0x02, // tool wall
        0x02, 0x02, 0x00, 0x00, 0x00, 0x0e, // machinery
        0x0d, 0x00, 0x00, 0x31, 0x31, 0x31, // order counter
        0x00, 0x02, 0x00, 0x00, 0x00, 0x02, // samples
        0x00, 0x00, 0x0c, 0x00, 0x00, 0x00, // entry
    ],
    palette: "cloudGranite",
    floor: ["cloudPaving", "cloudPaving"],
    drawing: &[
        "mplsTruss mplsSash mplsSash mplsTruss mplsArchLeft mplsArchRight mplsArchLeft mplsArchRight mplsTruss workRailLeft workRailRight mplsTruss",
        "mplsLocker planes displaymallet displayrock . . . . displaygear mplsLocker dispatch ledger",
        "mplsLatheLeft mplsLatheRight cloudViseNW cloudViseNE . . . . . . . mplsLocker",
        "walnutDrawers sideboard cloudViseSW cloudViseSE . . . . . . . travelChest",
        "millPail . . . . . readingLedgerL readingLedgerR storeBell storeCounter storeTill storeLedger",
        "potagave . . . . . . . . . . .",
        ". . cloudGraySlab cloudRoseSlab . . . wovenmallet3A wovenmallet3B . displaygear displayclock",
        ". . cloudGrayCut cloudRoseCut . . . wovenmallet3C wovenmallet3D . walnutDrawers potleaf",
        ". . . . . . . . . . . .",
        "cloudSill cloudSill cloudSill cloudSill indigoExitL indigoExitR cloudSill cloudSill cloudSill cloudSill cloudSill cloudSill",
    ],
};

// The reading hall has a lending desk, an atlas table, and two study
// tables. Both aisles wrap around the atlas to reach the history stacks.
const CAMPUS_LIBRARY: Plan = Plan {
    bank: "facility",
    width: 7,
    exit: (6, 9),
    blocks: &[
        0x02, 0x02, 0x02, 0x01, 0x02, 0x02, 0x02, // windows
        0x0d, 0x00, 0x00, 0x00, 0x00, 0x02, 0x02, // stacks
        0x31, 0x31, 0x00, 0x02, 0x00, 0x00, 0x0e, // lending and atlas
        0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x0e, // study tables
        0x00, 0x00, 0x00, 0x0c, 0x00, 0x00, 0x00, // entry
    ],
    palette: "cloudLibrary",
    floor: BOARDS,
    drawing: &[
        "libraryPost mixedBooks books libraryPost cloudLightNW cloudLightNE railClockLeft railClockRight cloudLightNW cloudLightNE libraryPost books mixedBooks libraryPost",
        "deskVolumes fieldJournals readingLamp deskVolumes cloudLightSW cloudLightSE oakShadeJoin oakShade cloudLightSW cloudLightSE books deskVolumes fieldJournals books",
        "books oakShadeJoin oakShade oakShadeJoin oakShade oakShadeJoin . . oakShade oakShadeJoin deskVolumes books mixedBooks deskVolumes",
        "walnutDrawers . . . . . . . . . fieldJournals mixedBooks deskVolumes books",
        "deskVolumes storeLedger readingLamp storeBell . . leftBenchmap rightBenchbook . . oakShade oakShadeJoin oakShade potleaf",
        "oakWestShade oakShadeJoin oakShade oakShadeJoin . . leftApronquill rightApronglass . . . . . sideboard",
        "oakWest . leftBenchstack rightBenchlamp . selvedge2x3LA wovenbook2A wovenbook2B selvedge2x3RA . leftBenchbook rightBenchquill . mixedBooks",
        "oakWest . leftApronbook rightApronquill . selvedge2x3LB wovenbook2C wovenbook2D selvedge2x3RB . leftApronlamp rightApronstack . walnutDrawers",
        "oakWest . oakShade oakShadeJoin . . . . . . oakShade oakShadeJoin . oakEastShade",
        "oakWestCorner cloudSill cloudSill cloudSill cloudSill cloudSill spruceExitL spruceExitR cloudSill cloudSill cloudSill cloudSill cloudSill oakEastCorner",
    ],
};

// Open kitchen and glazed pastry case on one side, two river-facing
// tables on the other. The line for the baker runs clear of both tables.
const RIVER_CAFE: Plan = Plan {
    bank: "facility",
    width: 6,
    exit: (6, 9),
    blocks: &[
        0x02, 0x02, 0x01, 0x01, 0x01, 0x02, // oven and view
        0x02, 0x00, 0x00, 0x00, 0x02, 0x0e, // prep and seating
        0x31, 0x31, 0x31, 0x00, 0x00, 0x00, // counter
        0x00, 0x00, 0x00, 0x00, 0x02, 0x0e, // tea table
        0x00, 0x00, 0x00, 0x0c, 0x00, 0x00, // entry
    ],
    palette: "cloudBakery",
    floor: BOARDS,
    drawing: &[
        "cloudOvenNW cloudOvenNE displaybread displaywheat timber lantern cloudBridgeWest cloudBridgePier cloudBridgeSpan cloudBridgeEast lantern timber",
        "cloudOvenSW cloudOvenSE flourBin pickles oakShadeJoin oakShade oakShadeJoin oakShade oakShadeJoin oakShade displayteapot displaymug",
        "mplsKettleLeft mplsKettleRight oakShade oakShadeJoin . . . . leftBenchmug rightBenchpie oakShade potrose",
        "kitchenRackSW kitchenRackSE . . . . . . leftApronfruit rightApronmug . sideboard",
        "storeTill cafeCup cloudCaseL cloudCaseR storeBell cafeOrder . . oakShade oakShadeJoin . oakEastShade",
        "oakWestShade oakShadeJoin oakShade oakShadeJoin oakShade oakShadeJoin . . . . . oakEast",
        "oakWest . selvedge5x1LA wovenbread5A wovenbread5B selvedge5x1RA . . leftBenchcup rightBenchteapot . potiris",
        "oakWest . selvedge5x1LB wovenbread5C wovenbread5D selvedge5x1RB . . leftApronpie rightAproncloth . walnutDrawers",
        "oakWest . . . . . . . oakShade oakShadeJoin . oakEastShade",
        "oakWestCorner cloudSill cloudSill cloudSill cloudSill cloudSill cranberryExitL cranberryExitR cloudSill cloudSill cloudSill oakEastCorner",
    ],
};
