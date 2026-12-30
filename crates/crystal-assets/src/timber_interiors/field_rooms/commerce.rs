//! Furniture facing the service aisles and entrances in small businesses.

use super::{BARN, CANOE, CHART, FIELD, Finish, HARBOR, LAKE, LODGE, PINE, base, boards, exit};

pub(super) fn gate(map: &str, x: usize, y: usize, _: usize, _: u16) -> Option<Finish> {
    let vertical = map == "MnR19DetroitGate";
    let itasca = map == "MnItascaGatehouse";
    let view = match map {
        "MnItascaGatehouse" => CANOE,
        "MnGrandMaraisShoreGate" => LAKE,
        _ => PINE,
    };
    let tile = match (x, y) {
        // The station's two-way runner meets the side mats. The survey
        // chart rests on the solid counter opposite the ranger.
        (1..=8, 4) if itasca => "itascaRunnerNorth",
        (1..=8, 5) if itasca => "itascaRunnerSouth",
        (3..=6, 6) if itasca => CHART[x - 3],
        (_, 0) if vertical => *[
            "workCrossingA", "workCrossingB", "workCrossingC", "workCrossingD",
            "workArchL", "workArchR",
            "workCrossingG", "workCrossingH", "workCrossingI", "workCrossingJ",
        ].get(x)?,
        (4 | 5, 7) if vertical => exit(x),
        (0 | 9, 2 | 5) if vertical => "rangerCounter",
        (1 | 8, 2) if vertical => return Some(("rangerDeskNotes", "rangerStation")),
        (1 | 8, 5) if vertical => return Some(("rangerDeskBell", "rangerStation")),
        (1 | 8, 3 | 4) if vertical => "rangerReturn",
        (_, _) if vertical => boards(x, y),
        (0 | 9, 0 | 1) => "rangerWall",
        (1 | 8, 0) => "keeperColumn",
        (1, 1) => return Some(("readingLamp", "capitolWalnut")),
        (8, 1) => return Some(("deskBoxes", "capitolWalnut")),
        (3..=6, 0) => view[x - 3],
        (_, 0) => "rangerWall",
        (2 | 7, 1 | 2 | 7) => "rangerReturn",
        // Close the ends against the posts. Leave the service window at
        // x=5 clear, with the ledger and bell on either side of the clerk.
        (2, 3 | 6) => return Some(("storeEnd", "generalStore")),
        (3, 3) => return Some(("storeWriting", "generalStore")),
        (7, 3) => return Some(("storeChime", "generalStore")),
        (7, 6) => return Some(("storeSprig", "generalStore")),
        (3..=6, 3 | 6) => "rangerCounter",
        (0, 4 | 5) => "rangerDoorL",
        (9, 4 | 5) => "rangerDoorR",
        _ => boards(x, y),
    };
    Some((
        tile,
        if map == "MnGrandMaraisShoreGate" {
            HARBOR
        } else {
            LODGE
        },
    ))
}

pub(super) fn fair(map: &str, x: usize, y: usize, _: usize, _: u16) -> Option<Finish> {
    let tile = match (map, x, y) {
        ("MnFairBarn", 2..=5, 0) => FIELD[x - 2],
        ("MnFairBarn", _, 0) => "rangerWall",
        ("MnFairBarn", 0 | 1, 5) => ["fairStrawA", "fairStrawB"][x],
        ("MnFairBarn", 2 | 3 | 6 | 7, 5) => ["fairFenceA", "fairFenceB"][x % 2],
        ("MnFairBarn", 3 | 4, 7) => exit(x - 3),
        ("MnFairBarn", _, _) => boards(x, y),
        ("MnFairDairy", 3..=6, 0) => FIELD[x - 3],
        ("MnFairDairy", _, 0) => "rangerWall",
        ("MnFairDairy", 0 | 1 | 8 | 9, 1) => base(x),
        ("MnFairDairy", 2 | 7, 1) => "rangerReturn",
        ("MnFairDairy", 2, 2) => return Some(("storeEnd", "generalStore")),
        ("MnFairDairy", 7, 2) => return Some(("storeChime", "generalStore")),
        ("MnFairDairy", 3..=6, 2) => "rangerCounter",
        ("MnFairDairy", 0 | 1, 4 | 5) => {
            ["fairMilkA", "fairMilkB", "fairMilkC", "fairMilkD"][(y - 4) * 2 + x]
        }
        ("MnFairDairy", 8 | 9, 4 | 5) => {
            ["workJarA", "workJarB", "workJarC", "workJarD"][(y - 4) * 2 + x - 8]
        }
        ("MnFairDairy", 2 | 4, 7) => "rangerExit",
        ("MnFairDairy", _, _) => boards(x, y),
        // The top of the stage is a one-way drop. Keep the lit lip and
        // the fair marquee, give the open pit a single continuous floor.
        (_, 2..=9, 4) => "fieldPanel",
        (_, 5 | 6, 6) => return None,
        (_, 1..=10, 5..=12) => boards(x, y),
        _ => return None,
    };
    Some((tile, if map == "MnFairDairy" { LODGE } else { BARN }))
}

pub(super) fn shore(_: &str, x: usize, y: usize, cols: usize, _: u16) -> Option<Finish> {
    let bakery = cols == 8;
    let tile = match (x, y) {
        (6 | 7, 0) if bakery => ["northAwningA", "northAwningB"][x - 6],
        (2..=5, 0) => {
            if bakery {
                LAKE[x - 2]
            } else {
                CANOE[x - 2]
            }
        }
        (_, 0) => "rangerWall",
        (2 | 3, 2 | 3) => {
            let dish = if bakery {
                ["workPieA", "workPieB", "workPieC", "workPieD"]
            } else {
                ["workRillbowA", "workRillbowB", "workRillbowC", "workRillbowD"]
            };
            dish[(y - 2) * 2 + x - 2]
        }
        (0, 2 | 3) => ["rangerStoveA", "rangerStoveB"][y - 2],
        (0, 6 | 7) if bakery => return None,
        (0, 6 | 7) => "rangerLeft",
        (_, 1..=4) if x == cols - 2 => "rangerReturn",
        (_, 5) if x == cols - 2 => return Some(("storeTill", "generalStore")),
        (_, 5) if x == cols - 1 => "rangerCounter",
        (2 | 3, 7) => exit(x),
        _ => boards(x, y),
    };
    Some((tile, if bakery { LODGE } else { BARN }))
}

// The long fixtures have a second row with MART_SHELF collision. Use
// doors below the products instead of stacking two sets of merchandise.
pub(super) fn mart(map: &str, x: usize, y: usize, _: usize, block: u16) -> Option<Finish> {
    match (x, y, block) {
        (6 | 7, 2 | 3, _) => {
            let floor = if map == "MnMinneapolisMart" {
                "mplsPewter"
            } else {
                "shopFloor"
            };
            Some((
                if (x + y).is_multiple_of(2) {
                    "storeOak"
                } else {
                    "storeOakEnd"
                },
                floor,
            ))
        }
        // Keep the local scenery and shop name, with one short fabric
        // canopy over a consistent group of jars instead of tiny icons.
        (2 | 3 | 8..=11, 0, _) => Some((["northAwningA", "northAwningB"][x % 2], LODGE)),
        (11, 2..=7, 0x4a | 0x4c..=0x4e) => {
            let tile = if y.is_multiple_of(2) {
                "northJars"
            } else {
                "fieldPanel"
            };
            Some((tile, LODGE))
        }
        (0..=9, 5, 0x49..=0x4c) => {
            // In the recessed plan, the west partition at x=0 is not a shelf.
            if x == 0 && block == 0x4b {
                return Some(("rangerLeft", LODGE));
            }
            if x == 1 && block == 0x4b {
                return None;
            }
            Some((["marketBaseL", "marketBaseR"][x % 2], "timberOrchard"))
        }
        (0, 2 | 3, 0x48) | (0, 4, 0x4b) => Some(("rangerLeft", LODGE)),
        (_, 6, 0) => Some(("rangerSill", LODGE)),
        (_, 7, 0) => Some(("rangerCut", LODGE)),
        (0 | 1 | 4 | 5, 1, _) => Some((base(x), LODGE)),
        (8..=11, 1, _) => Some(("northJars", LODGE)),
        _ => None,
    }
}

pub(super) fn waiting(_: &str, x: usize, y: usize, _: usize, _: u16) -> Option<Finish> {
    // The seated visitor stands in the gap between the two pairs.
    match (x, y) {
        (7 | 8, 5 | 7) => Some((["depotSeatL", "depotSeatR"][x - 7], "capitolStone")),
        _ => None,
    }
}

pub(super) fn review(_: &str, x: usize, y: usize, _: usize, block: u16) -> Option<Finish> {
    let tile = match (x, y) {
        (_, 19) | (0 | 35, _) => "rangerCut",
        (1, _) => "rangerLeft",
        (34, _) => "rangerRight",
        (_, 18) => "rangerSill",
        (_, 0..=1) if block == 0x43 || block == 0x41 => return None,
        (_, 0..=1) => "keeperBlock",
        (8 | 9 | 24 | 25, 8 | 10) => "rangerWall",
        (8 | 9 | 24 | 25, 9 | 11) => return Some(("deskVolumes", "capitolWalnut")),
        (_, _) if block == 0x44 => return Some(("capitolTile", "capitolStone")),
        _ => return None,
    };
    Some((tile, HARBOR))
}

pub(super) fn register(_: &str, x: usize, y: usize, _: usize, _: u16) -> Option<Finish> {
    match (x, y) {
        (10..=13, 0) => Some((LAKE[x - 10], HARBOR)),
        (10..=13, 1) => Some((base(x), LODGE)),
        (10..=13, 2 | 4) => Some((["archiveVolumesA", "archiveVolumesB"][x % 2], LODGE)),
        (10..=13, 3 | 5) => Some((["archiveFolioA", "archiveFolioB"][x % 2], LODGE)),
        (10..=13, 12) => Some(("rangerSill", LODGE)),
        (10..=13, 13) => Some(("rangerCut", LODGE)),
        _ => None,
    }
}

// The challenge rooms share an approach and crest wall. Keep their different
// terrain, the central staircase and the scripted north gate intact.
pub(super) fn challenge(_: &str, x: usize, y: usize, _: usize, block: u16) -> Option<Finish> {
    let tile = match (x, y) {
        (0..=3 | 6..=9, 2 | 4 | 14) => "leaguePlinth",
        (0..=3 | 6..=9, 15) => "leagueRail",
        (0..=3 | 6..=9, 3) | (0..=1 | 3..=6 | 8..=9, 16) => "leagueStone",
        (0..=1 | 3 | 6 | 8..=9, 17) | (4 | 5, 14 | 15) => "leagueStone",
        (0..=3 | 6..=9, 5) if block == 0x34 || block == 0x15 => "leagueStone",
        _ => return None,
    };
    Some((tile, HARBOR))
}
