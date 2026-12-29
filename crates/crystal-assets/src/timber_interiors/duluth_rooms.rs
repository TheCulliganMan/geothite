//! Duluth's port, trade counters and domestic workrooms. These finish the
//! projected 2D cells only. Keep the installed stair and service geometry.

use anyhow::{Context, Result};

use super::{Cell, Collection, Interior};

mod architecture;

const LIFT: [&str; 6] = [
    "dlLiftA", "dlLiftB", "dlLiftC", "dlLiftD", "dlLiftE", "dlLiftF",
];
const WOODS: [&str; 4] = [
    "woodView4x0A",
    "woodView4x0B",
    "woodView4x0C",
    "woodView4x0D",
];
const LAKE: [&str; 4] = [
    "lakeView4x0A",
    "lakeView4x0B",
    "lakeView4x0C",
    "lakeView4x0D",
];
const CHART: [&str; 4] = ["dlChartA", "dlChartB", "dlChartC", "dlChartD"];
const TEA: [&str; 4] = ["dlSupperA", "dlSupperB", "dlSupperC", "dlSupperD"];
const LOG: [&str; 4] = [
    "readingLamp",
    "readingBundle",
    "readingLedgerL",
    "readingLedgerR",
];
const CASE: [&str; 2] = ["dlCabinetA", "dlCabinetB"];
const BENCH: [&str; 2] = ["dlSetteeA", "dlSetteeB"];
const GEAR: [&str; 2] = ["dlLockerA", "dlLockerB"];
const CARGO: [&str; 2] = ["dlCargoA", "dlCargoB"];
const WEATHER: [&str; 2] = ["dlGaugesA", "dlGaugesB"];

pub(super) fn furnish(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    interior: &mut Option<Interior>,
) -> Result<()> {
    let Some(name) = map.strip_prefix("MnDuluth") else {
        return Ok(());
    };
    let Some(room) = interior else { return Ok(()) };
    let mut plan = Plan {
        art,
        room,
        blocks,
        w: width * 2,
    };
    match (width, blocks.len(), name) {
        (
            8,
            48,
            "BoatBuilder" | "OreWarehouse1F" | "OreWarehouse2F" | "TrainingAnnex"
            | "MaritimeCoop3F",
        ) if bank == "facility" => plan.workroom(name),
        (8, 48, "HarborWorkshop") if matches!(bank, "mn_echo_harbor" | "mn_arc_harbor") => {
            plan.workroom(name)
        }
        (
            7,
            42,
            "DockSupplies" | "HillSupplies" | "LakeOutfitter" | "PointOutfitter" | "ToolExchange",
        )
        | (8, 48, "MaritimeCoop1F" | "MaritimeCoop2F")
            if bank.starts_with("mn_shop_duluth") =>
        {
            plan.shop(name)
        }
        (6, 24, "Mart") if bank == "mn_shop_duluthmart" => {
            plan.clear_aisle(4)?;
            plan.row(4, 4, &["storePack", "storeFlasks"])?;
            plan.row(4, 5, &CASE)?;
            plan.row(8, 4, &["storeChest", "storeRolls"])?;
            plan.row(8, 5, &CASE)
        }
        (6, 30, "HistoryHouse") => plan.frame(10, name),
        (6, 36, _) | (8, 48, _) if art.rooms.contains_key(map) => {
            plan.frame(12, name)?;
            plan.home(name)
        }
        _ => Ok(()),
    }?;
    architecture::finish(art, name, &mut plan.room.cells)
}

struct Plan<'a> {
    art: &'static Collection,
    room: &'a mut Interior,
    blocks: &'a [u16],
    w: usize,
}

impl Plan<'_> {
    fn put(&mut self, x: usize, y: usize, tile: &str) -> Result<()> {
        let palette = match tile {
            "storeOak" | "storeOakEnd" => "shopFloor",
            t if t.starts_with("dl") => "duluthPort",
            t if t.starts_with("store") => "generalStore",
            t if t.starts_with("reading") || t.starts_with("desk") => "capitolWalnut",
            t if t.contains("View") => "timberPrint",
            _ => "timberHarbor",
        };
        let slot = &mut self.room.cells[y * self.w + x];
        if let Some(cell) = slot {
            cell.set_classic(self.art, tile, palette)
                .with_context(|| format!("Duluth furnishing {tile}"))?;
        } else {
            let block = self.blocks[y / 2 * (self.w / 2) + x / 2];
            *slot = Some(
                self.art
                    .classic_cell(tile, block, palette)
                    .with_context(|| format!("Duluth casework {tile}"))?,
            );
        }
        Ok(())
    }

    fn row(&mut self, x: usize, y: usize, tiles: &[&str]) -> Result<()> {
        for (i, tile) in tiles.iter().enumerate() {
            self.put(x + i, y, tile)?
        }
        Ok(())
    }

    fn table(&mut self, x: usize, y: usize, tiles: [&str; 4]) -> Result<()> {
        self.row(x, y, &tiles[..2])?;
        self.row(x, y + 1, &tiles[2..])
    }

    // Recess the furniture into a continuous jamb wherever old house plans
    // left squares of exterior darkness between a shelf and the doormat.
    fn frame(&mut self, h: usize, name: &str) -> Result<()> {
        for y in 1..h {
            for x in 1..self.w - 1 {
                let slot = &mut self.room.cells[y * self.w + x];
                // On these plans hallRail is the last walkable plank. The
                // front of the room is on the solid row below it.
                if let Some(cell) = slot
                    && cell.classic().name == "hallRail"
                    && y == h - 3
                {
                    let board = if name.starts_with("ReadingHall") {
                        "herringbone"
                    } else if x % 2 == 0 {
                        "oakBoard"
                    } else {
                        "oakJoin"
                    };
                    let palette = cell.classic().palette;
                    cell.set_finish(self.art, board, palette)
                        .context("Duluth floor edge")?;
                    continue;
                }
                if !self.room.cells[y * self.w + x].is_some_and(|c| c.classic().name == "shadow") {
                    continue;
                }
                let tile = if y == 1 {
                    "dlCrown"
                } else if y == h - 1 {
                    "dlFoot"
                } else if y == h - 2 {
                    "dlFront"
                } else if x == 1 {
                    "dlPostL"
                } else if x == self.w - 2 {
                    "dlPostR"
                } else {
                    continue;
                };
                self.put(x, y, tile)?;
            }
        }
        Ok(())
    }

    fn shell(&mut self, exit: bool) -> Result<()> {
        for x in 0..self.w {
            self.put(x, 0, "shadow")?;
            if x == 0 || x == self.w - 1 {
                for y in 1..12 {
                    self.put(x, y, "shadow")?
                }
                continue;
            }
            self.put(x, 1, "dlCrown")?;
            if x == 1 || x == self.w - 2 {
                for y in 2..10 {
                    self.put(x, y, if x == 1 { "dlPostL" } else { "dlPostR" })?
                }
            }
            self.put(x, 10, "dlFront")?;
            self.put(x, 11, "dlFoot")?;
        }
        if exit {
            let x = (self.w / 2) & !1;
            self.row(x, 10, &["oakBoard", "oakJoin"])?;
            self.row(x, 11, &["indigoExitL", "indigoExitR"])?;
        }
        Ok(())
    }

    // The court has no physical net. Keep the marks low and flush with the
    // boards, including the clear two-square approaches at both ends.
    fn court(&mut self) -> Result<()> {
        for y in 5..=8 {
            for x in 4..12 {
                self.put(
                    x,
                    y,
                    if matches!(y, 5 | 8) {
                        "dlLine"
                    } else {
                        "dlMat"
                    },
                )?;
            }
        }
        self.table(7, 6, ["dlRoundA", "dlRoundB", "dlRoundC", "dlRoundD"])
    }

    fn workroom(&mut self, name: &str) -> Result<()> {
        let warehouse = name.starts_with("OreWarehouse");
        let workshop = name == "HarborWorkshop";
        let upstairs = matches!(name, "OreWarehouse2F" | "MaritimeCoop3F");
        self.shell(!upstairs)?;
        for x in 2..14 {
            if !workshop {
                match (name, x) {
                    ("OreWarehouse1F", 13) | ("OreWarehouse2F" | "MaritimeCoop3F", 3) => (),
                    ("OreWarehouse1F", 12) | ("OreWarehouse2F", 2) => self.put(x, 2, "dlSlate")?,
                    ("MaritimeCoop3F", 2) => self.put(x, 2, "oakBoard")?,
                    _ => self.put(x, 2, if warehouse { "dlSteel" } else { "dlBoard" })?,
                }
            }
            for y in 3..10 {
                if workshop && y == 3 {
                    continue;
                }
                let tile = if warehouse {
                    "dlSlate"
                } else if x % 2 == 0 {
                    "oakBoard"
                } else {
                    "oakJoin"
                };
                self.put(x, y, tile)?;
            }
        }
        match name {
            "BoatBuilder" => {
                self.row(5, 2, &LIFT)?;
                self.row(4, 3, &GEAR)?;
                self.row(6, 3, &["galleryplanes", "displaymallet"])?;
                self.row(3, 7, &["dlSkiffA", "dlSkiffB", "dlSkiffC", "dlSkiffD"])
            }
            "HarborWorkshop" => {
                self.row(3, 5, &GEAR)?;
                self.row(3, 6, &CASE)?;
                self.row(3, 7, &["galleryplanes", "displaygear"])?;
                self.row(3, 8, &["workRailLeft", "workRailRight"])?;
                self.row(12, 6, &WEATHER)?;
                self.row(12, 7, &["displaylog", "displayclock"])
            }
            "OreWarehouse1F" => {
                self.row(4, 2, &LIFT)?;
                self.row(
                    6,
                    3,
                    &[
                        "deskBoxes",
                        "gallerydispatch",
                        "galleryfolders",
                        "deskBoxes",
                    ],
                )?;
                for (x, y) in [(2, 6), (4, 6), (4, 7), (12, 6), (12, 7)] {
                    self.row(x, y, &CARGO)?
                }
                self.row(8, 10, &["dlSlate"; 2])
            }
            "OreWarehouse2F" => {
                self.row(6, 2, &LAKE)?;
                self.row(8, 3, &["deskVolumes", "gallerydispatch"])?;
                for (x, y) in [(10, 6), (2, 8), (4, 8), (4, 9)] {
                    self.row(x, y, &CARGO)?
                }
                self.row(12, 6, &["deskBoxes", "deskVolumes"])?;
                self.row(12, 7, &["displaylog", "galleryfolders"])
            }
            _ => {
                if upstairs {
                    self.row(5, 2, &LIFT)?;
                    self.row(12, 2, &GEAR)?;
                } else {
                    self.row(6, 2, &WOODS)?;
                    self.put(3, 2, "displayprize")?;
                    self.put(12, 2, "displayclock")?;
                }
                self.court()
            }
        }
    }

    // The stock sheets reserve a two-by-two floor emblem between aisles.
    fn clear_aisle(&mut self, y: usize) -> Result<()> {
        self.row(6, y, &["storeOak", "storeOakEnd"])?;
        self.row(6, y + 1, &["storeOakEnd", "storeOak"])
    }

    fn shop(&mut self, name: &str) -> Result<()> {
        let upstairs = name == "MaritimeCoop2F";
        self.shell(!upstairs)?;
        self.clear_aisle(6)?;
        let (stock, sign) = match name {
            "HillSupplies" => (GEAR, "storePack"),
            "DockSupplies" => (["storeFlasks", "dispensaryBlue"], "displaybottle"),
            "LakeOutfitter" => (["displayreel", "displaybait"], "displayrillbow"),
            "PointOutfitter" => (["storeFlasks", "displaycup"], "displaybottle"),
            "ToolExchange" => (["displaymallet", "galleryplanes"], "displaygear"),
            "MaritimeCoop1F" => (CARGO, "storeChest"),
            _ => (["dispensaryRed", "dispensaryBlue"], "storeFlasks"),
        };
        for x in 2..12 {
            if upstairs && x == 8 {
                continue;
            }
            self.put(x, 2, "dlBoard")?;
        }
        if upstairs {
            self.row(4, 2, &LAKE)?;
        } else if matches!(name, "PointOutfitter" | "HillSupplies") {
            self.row(6, 2, &WOODS)?;
        } else if name == "LakeOutfitter" {
            self.row(6, 2, &LAKE)?;
        } else {
            self.row(5, 2, &LIFT)?;
        }
        self.row(5, 3, &["storeClear"; 3])?;
        if !upstairs {
            self.row(8, 3, &["storeClear"; 2])?
        }
        self.row(10, 3, &stock)?;
        self.row(2, 6, &stock)?;
        self.row(2, 7, &CASE)?;
        self.put(11, 6, sign)?;
        self.put(11, 7, "walnutDrawers")
    }

    fn home(&mut self, name: &str) -> Result<()> {
        match name {
            "BeachShelter" => self.table(7, 7, TEA),
            "BoatClub1F" => {
                self.table(3, 7, CHART)?;
                self.put(12, 6, "displaypaddle")?;
                self.put(12, 7, "walnutDrawers")
            }
            "BoatClub2F" => {
                self.row(7, 5, &GEAR)?;
                self.row(7, 6, &CASE)?;
                self.row(7, 7, &["galleryspools", "displaycloth"])?;
                self.row(7, 8, &["workRailLeft", "workRailRight"])
            }
            "CargoOffice" => {
                self.row(12, 6, &CARGO)?;
                self.table(5, 7, LOG)
            }
            "CommunityKitchen" => {
                self.row(12, 6, &["dlHobA", "dlHobB"])?;
                self.row(12, 7, &CASE)?;
                self.table(7, 7, TEA)
            }
            "FisherCottage" => {
                for y in 6..10 {
                    self.put(11, y, "dlPostR")?;
                }
                self.row(9, 2, &GEAR)?;
                self.table(7, 7, TEA)
            }
            "ForemanHome" => self.table(3, 7, LOG),
            "HillGardenHouse" => {
                for (x, flower) in [(2, "troughpotiris"), (9, "troughpotrose")] {
                    self.put(x, 6, "troughpotleaf")?;
                    self.put(x, 7, flower)?;
                    self.put(x, 8, "displayspade")?;
                    self.put(x, 9, "walnutDrawers")?;
                }
                Ok(())
            }
            "HillRanger" => self.table(3, 7, CHART),
            "HillsideHostel1F" => {
                self.row(12, 6, &["storePack", "displayboots"])?;
                self.table(5, 7, TEA)
            }
            "HillsideHostel2F" => self.row(8, 2, &LIFT),
            "LakesideHome" => {
                self.row(0, 4, &["shadow", "nets"])?;
                self.row(0, 5, &["shadow", "walnutDrawers"])?;
                self.table(8, 6, CHART)
            }
            "LookoutLodge1F" => {
                self.row(12, 6, &["displaylamp", "deskVolumes"])?;
                self.table(7, 7, TEA)
            }
            "LookoutLodge2F" => {
                self.row(6, 6, &WEATHER)?;
                self.table(11, 7, CHART)
            }
            "PointGardenHome" => {
                self.row(8, 6, &["displaysprouts", "troughpotleaf"])?;
                self.row(8, 7, &CASE)
            }
            "PotteryHouse" => {
                for y in 5..10 {
                    self.put(11, y, "dlPostR")?;
                }
                self.row(2, 3, &["displaybowl", "displaycrock"])?;
                self.put(1, 4, "galleryplanes")?;
                self.put(1, 5, "walnutDrawers")
            }
            "QuarryPractice" => {
                for x in 2..14 {
                    self.put(x, 4, if x % 2 == 0 { "oakBoard" } else { "oakJoin" })?;
                }
                self.row(2, 8, &BENCH)?;
                self.row(12, 8, &BENCH)?;
                self.row(2, 9, &CASE)?;
                self.row(12, 9, &CASE)?;
                self.court()
            }
            "ReadingHall1F" => self.table(5, 7, LOG),
            "ReadingHall2F" => self.table(11, 7, LOG),
            "SailorClub1F" => {
                self.row(3, 5, &GEAR)?;
                self.row(3, 6, &CASE)?;
                self.table(3, 7, TEA)
            }
            "SailorClub2F" => self.table(9, 7, LOG),
            "SandHouse" => {
                self.row(3, 10, &["displayjar", "displayrock"])?;
                self.row(3, 11, &["dlFoot"; 2])
            }
            "SlipHouse" => {
                self.row(0, 5, &["shadow", "displaykettle"])?;
                self.row(0, 6, &["shadow", "walnutDrawers"])
            }
            "TerraceHome" => {
                self.row(8, 8, &["dlHobA", "dlHobB"])?;
                self.row(8, 9, &["displaypie", "displaylog"])
            }
            "UnionHall1F" => {
                self.row(8, 4, &["gallerydispatch", "galleryfolders"])?;
                self.table(3, 7, LOG)
            }
            "UnionHall2F" => {
                self.row(9, 5, &["deskBoxes", "deskVolumes"])?;
                self.row(9, 6, &CASE)?;
                self.table(9, 7, LOG)
            }
            "WeatherStudy1F" => {
                self.row(12, 6, &WEATHER)?;
                self.table(9, 7, CHART)
            }
            "WeatherStudy2F" => {
                self.row(12, 4, &WEATHER)?;
                self.table(9, 5, CHART)
            }
            _ => Ok(()),
        }
    }
}
