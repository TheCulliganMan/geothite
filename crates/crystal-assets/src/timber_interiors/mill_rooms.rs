//! Minneapolis joinery and the four smaller passenger concourses.
//! All finishes follow the installed 2D plan, including its partial benches.

use anyhow::{Context, Result};

use super::{Collection, Interior};

pub(super) fn furnish(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    interior: &mut Option<Interior>,
) -> Result<()> {
    let station = match (bank, map, width, blocks.len()) {
        ("train_station", "MnDetroitLakesStation", 12, 120) => blocks[113] == 0x51,
        ("train_station", "MnStCloudStation", 10, 100) => blocks[95] == 0x59,
        ("train_station", "MnWinonaStation", 10, 90) => blocks[85] == 0x72,
        ("train_station", "MnStaplesStation", 9, 81) => blocks[76] == 0x6c,
        _ => false,
    };
    let department =
        bank.starts_with("mn_shop_minneapolisdepartmentstore") && width == 8 && blocks.len() == 32;
    let plan = art
        .minneapolis
        .get(map)
        .filter(|p| p.fits(bank, width, blocks));
    if !station && (interior.is_none() || !department && plan.is_none()) {
        return Ok(());
    }
    let name = map.strip_prefix("MnMinneapolis").unwrap_or(map);
    let room = interior.get_or_insert_with(|| Interior {
        sheet: None,
        cells: vec![None; blocks.len() * 4],
    });
    for (i, cell) in room.cells.iter_mut().enumerate() {
        let (x, y) = (i % (width * 2), i / (width * 2));
        let block = blocks[y / 2 * width + x / 2];
        if station {
            if let Some((tile, palette)) = concourse(block, x, y) {
                *cell = Some(
                    art.classic_cell(tile, block, palette)
                        .context("passenger concourse")?,
                );
            }
        } else if department {
            // The old two-tile department insignia straddle plain FLOOR
            // cells. Carry the surrounding course through the whole aisle.
            if let Some(palette) = aisle(name, x, y) {
                let board = store_board(x, y);
                if let Some(old) = cell {
                    old.set_classic(art, board, palette)
                        .context("department aisle")?;
                } else {
                    *cell = Some(
                        art.classic_cell(board, block, palette)
                            .context("department aisle")?,
                    );
                }
                continue;
            }
            if let Some(tile) = display(name, x, y) {
                if let Some(old) = cell {
                    old.set_classic(art, tile, "capitolWalnut")
                        .context("department casework")?;
                } else {
                    *cell = Some(
                        art.classic_cell(tile, block, "capitolWalnut")
                            .context("department endcap")?,
                    );
                }
            }
        } else if let Some(old) = cell {
            let original = old.classic();
            if let Some(tile) = joinery(name, original.name, x, y) {
                let palette = match tile {
                    "capitolTile" => art.palettes.get("capitolStone"),
                    "storeOak" | "storeOakEnd" if name == "GardenShop" => {
                        art.palettes.get("mplsSage")
                    }
                    _ if tile.starts_with("display") || tile.starts_with("millLunch") => {
                        art.palettes.get("millCabinet")
                    }
                    _ => Some(original.palette),
                };
                old.set_finish(art, tile, palette.context("Minneapolis palette")?)
                    .with_context(|| format!("{map} drawing {tile}"))?;
            }
        }
    }
    Ok(())
}

// Keep the platform, timetable, parcel windows, planter boundaries and
// boarding gates native. Only the top half of a bench block stops a step.
fn concourse(block: u16, x: usize, y: usize) -> Option<(&'static str, &'static str)> {
    let tile = match (block, x, y) {
        (0x4f, 10 | 14, 14) | (0x58, 10, 14) | (0x6a, 10, 12) | (0x71, 12, 12) => "depotSeatL",
        (0x4f, 11 | 15, 14) | (0x58, 13, 14) | (0x6a, 13, 12) | (0x71, 15, 12) => "depotSeatR",
        (0x58, _, 14) | (0x6a | 0x71, _, 12) => "depotSeat",
        (0x51 | 0x59 | 0x6c | 0x72, _, 17 | 19) => {
            if x.is_multiple_of(2) {
                "indigoExitL"
            } else {
                "indigoExitR"
            }
        }
        (0x4c, 11..=14, 16) | (0x56, 9..=12, 16) | (0x69, 8..=11, 14) | (0x6f, 9..=12, 14) => {
            let start = match block {
                0x4c => 11,
                0x69 => 8,
                _ => 9,
            };
            let band = ["depotWingL", "depotEngineL", "depotEngineR", "depotWingR"];
            return Some((band[x - start], "unionDepot"));
        }
        // Bridge the old timber/stone seams in the waiting bay. The
        // outermost halves of the trophy and planter blocks are still solid.
        (0x24 | 0x25 | 0x40, _, 11)
        | (
            0x1c | 0x4c | 0x4f | 0x51 | 0x56 | 0x58 | 0x59 | 0x69 | 0x6a | 0x6c | 0x6f | 0x71
            | 0x72,
            _,
            10..,
        )
        | (0x1d, 5, _)
        | (0x1e, 8, _)
        | (0x26, 3, _)
        | (0x27, 6, _)
        | (0x4d, 16 | 17, 11)
        | (0x4e, 16, _)
        | (0x50, 9, _)
        | (0x57 | 0x70, 17, _)
        | (0x6b, 15, _) => "capitolTile",
        _ => return None,
    };
    Some((tile, "capitolStone"))
}

fn store_board(x: usize, y: usize) -> &'static str {
    if (x + y).is_multiple_of(2) {
        "storeOak"
    } else {
        "storeOakEnd"
    }
}

fn aisle(room: &str, x: usize, y: usize) -> Option<&'static str> {
    Some(match (room, x, y) {
        ("DepartmentStore1F", 6..=9, 4..=5) | ("DepartmentStore5F", 2..=5, 4..=5) => "mplsPearl",
        ("DepartmentStore2F", 8..=10, 4..=5) => "mplsPewter",
        ("DepartmentStore3F", 10..=11, 4..=5) => "mplsAsh",
        ("DepartmentStore4F", 8..=11, 2..=3) => "mplsSage",
        _ => return None,
    })
}

// Each department keeps the actual products on top of its own cases.
// Leave all numbered directories, staff positions and vertical runs alone.
fn display(room: &str, x: usize, y: usize) -> Option<&'static str> {
    Some(match (room, x, y) {
        ("DepartmentStore1F", 2 | 4, 7)
        | ("DepartmentStore2F", 3 | 7, 5 | 7)
        | ("DepartmentStore3F", 1 | 5 | 9, 5 | 7)
        | ("DepartmentStore5F", 0, 5 | 7) => "millShowcase",
        ("DepartmentStore1F", 4, 5) => "walnutDrawers",
        ("DepartmentStore3F" | "DepartmentStore4F", 12 | 14, 7)
        | ("DepartmentStore4F", 2 | 4 | 6 | 8, 5) => "marketBaseL",
        ("DepartmentStore3F" | "DepartmentStore4F", 13 | 15, 7)
        | ("DepartmentStore4F", 3 | 5 | 7 | 9, 5) => "marketBaseR",
        _ => return None,
    })
}

const CITY: [&str; 4] = [
    "cityView4x0A",
    "cityView4x0B",
    "cityView4x0C",
    "cityView4x0D",
];
const RIVER: [&str; 4] = [
    "riverView4x0A",
    "riverView4x0B",
    "riverView4x0C",
    "riverView4x0D",
];
const WOODS: [&str; 4] = [
    "woodView4x0A",
    "woodView4x0B",
    "woodView4x0C",
    "woodView4x0D",
];

fn wall(room: &str, x: usize) -> Option<&'static str> {
    Some(match (room, x) {
        (
            "ArtsStudio" | "PrintShop" | "CooperativeFlat" | "NortheastHome" | "CouriersDesk"
            | "ToolFlat" | "MillWorkersHouse",
            4..=7,
        ) => CITY[x - 4],
        ("RiverInn", 3..=6) => RIVER[x - 3],
        ("BoatHouse" | "ArrivalInfo", 4..=7) => RIVER[x - 4],
        ("PatternStudio", 7..=10) => CITY[x - 7],
        ("FieldClub", 4..=7) => WOODS[x - 4],
        ("GardenersHome" | "CedarHome", 2..=5) => WOODS[x - 2],
        ("Greenhouse", 7..=10) => WOODS[x - 7],
        ("GardenFlat", 3..=6) => CITY[x - 3],
        _ => return None,
    })
}

fn joinery(room: &str, tile: &'static str, x: usize, y: usize) -> Option<&'static str> {
    if room == "BattleClub" {
        return Some(match (x, y) {
            (1 | 18, 3..=13) => "libraryPost",
            (1..=5 | 14..=18, 2) => "millBackboard",
            (4, 3) => "displayclock",
            (5, 3) => "mplsLocker",
            (2 | 16, 10) => "marketBaseL",
            (3 | 17, 10) => "marketBaseR",
            (2..=3 | 16..=17, 11) => "mplsLocker",
            (7..=9 | 12..=14, 14) => "millBackboard",
            _ => return None,
        });
    }
    if matches!(room, "CornerHome" | "MillPokecenter1F" | "GrainExchange") {
        return None;
    }
    if y == 0 {
        if let Some(view) = wall(room, x) {
            return Some(view);
        }
        if matches!(tile, "mplsFanlight" | "mplsSash" | "mplsPier" | "mplsTruss") {
            return Some("millBackboard");
        }
    }
    let board = match ((x + y).is_multiple_of(2), tile == "herringboneShade") {
        (true, false) => "oakBoard",
        (false, false) => "oakJoin",
        (true, true) => "oakShade",
        (false, true) => "oakShadeJoin",
    };
    Some(match (room, x, y) {
        ("MusicRoom", 4..=7, 4) => {
            ["millKeyEndL", "millKeyBookL", "millKeyBookR", "millKeyEndR"][x - 4]
        }
        ("MusicRoom", 4..=7, 9..=10)
        | ("CedarHome", 1..=2, 2..=3)
        | ("MillForemanHome", 1..=2, 4..=5)
        | ("MillWorkersHouse", 12..=13, 5..=6)
        | ("PatternStudio", 4..=5, 5..=6)
        | ("RiverFamilyHome", 12..=13, 4..=5) => board,
        ("RiverInn", 3, 3) => "landingLedger",
        ("RiverInn", 4, 3) => "landingBell",
        ("RiverInn", 3, 4) => "landingCaseL",
        ("RiverInn", 4, 4) => "landingCaseR",
        ("CedarHome", 3, 4) | ("GardenFlat", 4, 4) => "millLunchL",
        ("CedarHome", 4, 4) | ("GardenFlat", 5, 4) => "millLunchR",
        ("CommunityKitchen", 6, 2 | 4) => "counter",
        ("BridgeHome", 8, 1) => "mplsEndTable",
        ("CommunityKitchen", 0, 6) => "pitcher",
        ("CommunityLibrary", 4..=5, 5) => "walnutDrawers",
        ("CommunityLibrary", 0..=1 | 10, 7) => "walnutDrawers",
        ("FoundryMuseum", 8..=11, 0) => "millBackboard",
        ("FoundryMuseum", 8..=11, 2) => "capitolTile",
        ("FoundryMuseum", _, _) if tile == "mplsStone" => "capitolTile",
        ("Greenhouse", 7, 2) | ("GardenersHome", 3, 1) => "troughpotleaf",
        ("Greenhouse", 9, 5) => "marketBaseL",
        ("Greenhouse", 10, 5) => "marketBaseR",
        ("GardenShop", 4 | 5 | 10 | 11 | 13 | 14, 1) => "troughpotleaf",
        ("SupplyCoop", 12..=15, 0) => "millBackboard",
        ("SupplyCoop", 6 | 7, 1) => "mplsLocker",
        ("GardenShop", 6 | 7, 2..=6) => store_board(x, y),
        ("ToolFlat", 10, 6) => "potleaf",
        ("PatternStudio", 9..=10, 1) => "spools",
        ("SouthMarket" | "SupplyCoop", 0 | 4, 5) => "marketBaseL",
        ("SouthMarket" | "SupplyCoop", 1 | 5, 5) => "marketBaseR",
        ("SupplyCoop", 11, 5 | 7) => "millShowcase",
        ("ToolWorkshop", _, 5) if tile == "mplsTracks" => "capitolTile",
        ("ToolWorkshop" | "PrintShop", _, _) if tile == "mplsStone" => "capitolTile",
        // Carry the workshop stone all the way to the threshold.
        ("ToolWorkshop" | "PrintShop", _, _) if tile == "hallRail" => "capitolTile",
        // Both tool benches expose an interactive gear on the near edge.
        ("BoatHouse" | "ToolWorkshop", 9..=10, 4) => return None,
        _ if tile.starts_with("leftApron") => "millApronL",
        _ if tile.starts_with("rightApron") => "millApronR",
        _ if matches!(tile, "herringbone" | "herringboneShade") => board,
        _ if tile == "herringboneEast" => "oakEast",
        _ if tile == "herringboneWest" => "oakWest",
        _ if tile.starts_with("display") => tile,
        _ => return None,
    })
}
