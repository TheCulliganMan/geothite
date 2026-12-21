//! Small homes, in movement cells. Reuse blocked furniture footprints or
//! expand into the old black surround. Never take an aisle away from a save.
use super::Plan;

pub(super) fn furnish(name: &str, p: &mut Plan<'_>) {
    if p.width != 10 {
        return;
    }
    if name == "MnR02Farmhouse" && p.height == 10 {
        farmhouse(p);
        return;
    }
    if p.height != 8 {
        return;
    }
    match name {
        "MnDuluthHillHouse" | "MnDetroitLakesCanoeCabin" | "MnDetroitLakesRangerCabin" => {
            hillside(p, name);
        }
        "MnR17RangerHut" | "MnRainyRiverWarmingHut" => hut(p, name),
        "MnDuluthHarborHouse" => harbor(p),
        "MnMinneapolisAnglerHome" | "MnMinneapolisToolFlat" | "MnMinneapolisCooperativeFlat"
        | "MnMinneapolisMillForemanHome" => apartment(p, name),
        "MnRochesterClerkHouse" | "MnMinneapolisDispatcherHouse" => study(p, name),
        "MnRochesterPatientHouse" => {
            // A bedside tea tray, with room to visit from either side.
            bed(p, 1, 3, "bedSpread3");
            p.paint(2, 3, "displayteapot");
            p.open(2, 4, "oakShade");
            pair(p, 8, 2, ["orchidShelf", "displayrose"]);
            pair(p, 8, 3, ["mixedBooks", "books"]);
        }
        "MnLeechLakeFisherHouse" => {
            // Family log and tackle share the desk. The records stay in the
            // bookcase across the room, clear of the fisher's approach.
            pair(p, 1, 3, ["leftBenchtrout", "rightBenchquill"]);
            pair(p, 1, 4, ["leftApronlog", "rightApronbait"]);
            pair(p, 8, 2, ["displayletters", "lanternShelf"]);
            pair(p, 8, 3, ["ledger", "mixedBooks"]);
            pair(p, 0, 0, ["displayloon", "displayreel"]);
            lake_window(p, 2);
        }
        "MnR06NeedleCabin" => {
            // The rest stop has a made-up cot beside a kettle, away from
            // the pickup and the two people on the opposite side.
            bed(p, 1, 3, "bedSpread2");
            p.paint(2, 3, "displaykettle");
            p.open(2, 4, "oakShadeJoin");
            pair(p, 8, 4, ["spools", "displaycloth"]);
            pair(p, 8, 5, ["mixedBooks", "hymnals"]);
        }
        "MnR15LakeCabin" => {
            // Preserve the readable wall chart at (4, 0).
            pair(p, 2, 0, ["lakeView2x0A", "lakeView2x0B"]);
            p.paint(7, 0, "displayboat");
            pair(p, 8, 4, ["canoeRackLeft", "canoeRackRight"]);
            pair(p, 8, 5, ["ledger", "nets"]);
            pair(p, 1, 3, ["leftBenchmap", "rightBenchpaddle"]);
            pair(p, 1, 4, ["leftApronreel", "rightApronmug"]);
        }
        "MnRyansHouse" => {
            // The custom river cabin has a woven rug in front of its sofa.
            // The rug was still using the original table's solid apron.
            p.open(1, 4, "runnerWestNE");
            p.open(2, 4, "runnerEastNW");
            p.paint(2, 5, "runnerEastSW");
        }
        "MnBoundaryRootBeerCabin" => {
            // Dorothy serves across the four existing counter cells. Keep
            // their across-counter reach, and clear the queue on the left.
            p.paint(4, 2, "pitcher");
            p.paint(4, 3, "displaymug");
            p.paint(4, 4, "displaybottle");
            p.paint(4, 5, "pitcher");
            pair(p, 1, 3, ["pickles", "flourBin"]);
            p.open(1, 4, "oakShade");
            p.open(2, 4, "oakShadeJoin");
            pair(p, 0, 1, ["displayfloat", "mixedBooks"]);
        }
        _ => {}
    }
}

fn pair(p: &mut Plan<'_>, x: usize, y: usize, [left, right]: [&'static str; 2]) {
    p.paint(x, y, left);
    p.paint(x + 1, y, right);
}

fn bed(p: &mut Plan<'_>, x: usize, y: usize, quilt: &'static str) {
    p.paint(x, y, "pillow");
    p.paint(x, y + 1, quilt);
}

fn lake_window(p: &mut Plan<'_>, x: usize) {
    pair(p, x, 0, ["lakeView3x0A", "lakeView3x0B"]);
    p.paint(x + 2, 0, "lakeView3x0C");
}

fn plank(x: usize, y: usize) -> &'static str {
    match x {
        0 => "oakWest",
        9 => "oakEast",
        _ if (x + y).is_multiple_of(2) => "oakBoard",
        _ => "oakJoin",
    }
}

// The old six-cell cottages have two unused columns on either side. Move
// their side trim out to the new perimeter and retain the original exit mat.
fn wings(p: &mut Plan<'_>, fixtures: &[(usize, usize)]) {
    for y in 2..7 {
        for x in [0, 1, 8, 9] {
            if !fixtures.contains(&(x, y)) {
                p.open(x, y, plank(x, y));
            }
        }
    }
    for x in [0, 1, 2, 6, 7, 8, 9] {
        let rail = match x {
            0 => "oakWestCorner",
            9 => "oakEastCorner",
            2 | 6 | 8 => "joistsSW",
            _ => "joistsSE",
        };
        p.open(x, 7, rail);
    }
    pair(p, 0, 0, ["hearthNW", "hearthNE"]);
    pair(p, 0, 1, ["hearthSW", "hearthSE"]);
    pair(p, 8, 0, ["kitchenNW", "kitchenNE"]);
    pair(p, 8, 1, ["kitchenSW", "kitchenSE"]);
}

fn hillside(p: &mut Plan<'_>, name: &str) {
    let fixtures: &[(usize, usize)] = match name {
        "MnDuluthHillHouse" => &[(9, 2), (9, 3), (8, 2)],
        "MnDetroitLakesCanoeCabin" => &[(0, 3), (0, 4), (9, 5)],
        _ => &[(9, 3), (9, 4), (0, 5)],
    };
    wings(p, fixtures);
    // The bed leaves the centre. The woven rug still lines up with the
    // original two-cell door at x=3,4. Both side aisles reach the back.
    for y in 2..4 {
        for x in 2..8 {
            p.open(x, y, plank(x, y));
        }
    }
    for y in 4..6 {
        for x in [2, 7] {
            p.paint(x, y, plank(x, y));
        }
    }
    for x in 2..8 {
        p.open(x, 6, plank(x, 6));
    }
    p.open(5, 7, "joistsSE");
    pair(p, 4, 1, ["morningLightSW", "morningLightSE"]);
    match name {
        "MnDuluthHillHouse" => {
            pair(p, 2, 0, ["displayhouse", "liftView3x0A"]);
            pair(p, 4, 0, ["liftView3x0B", "liftView3x0C"]);
            pair(p, 2, 1, ["orchidShelf", "displayteapot"]);
            bed(p, 9, 2, "bedSpread4");
            p.paint(8, 2, "lanternShelf");
        }
        "MnDetroitLakesCanoeCabin" => {
            pair(p, 2, 0, ["canoeRackLeft", "canoeRackRight"]);
            lake_window(p, 4);
            p.paint(7, 0, "displaypaddle");
            pair(p, 2, 1, ["nets", "displaybait"]);
            pair(p, 6, 1, ["ledger", "mixedBooks"]);
            bed(p, 0, 3, "bedSpread4");
            p.paint(9, 5, "travelChest");
        }
        _ => {
            pair(p, 2, 0, ["displaytent", "chart"]);
            pair(p, 4, 0, ["woodView3x0A", "woodView3x0B"]);
            pair(p, 6, 0, ["woodView3x0C", "displaypine"]);
            pair(p, 2, 1, ["folio", "mixedBooks"]);
            bed(p, 9, 3, "bedSpread2");
            p.paint(0, 5, "displayboots");
        }
    }
}

fn hut(p: &mut Plan<'_>, name: &str) {
    let fixtures: &[(usize, usize)] = if name == "MnRainyRiverWarmingHut" {
        &[(0, 2), (1, 2), (9, 4), (9, 5)]
    } else {
        &[(0, 4), (9, 2), (9, 3)]
    };
    wings(p, fixtures);
    // Retain the ranger's narrow service counter at (2,2)..(2,3).
    for y in 3..7 {
        p.paint(7, y, plank(7, y));
    }
    p.paint(2, 6, "oakBoard");
    pair(p, 6, 1, ["oakShade", "oakShadeJoin"]);
    if name == "MnRainyRiverWarmingHut" {
        pair(p, 6, 0, ["displaymitten", "displaythread"]);
        pair(p, 0, 2, ["spools", "displaycloth"]);
        bed(p, 9, 4, "bedSpread3");
    } else {
        pair(p, 4, 0, ["woodView3x0A", "woodView3x0B"]);
        pair(p, 6, 0, ["woodView3x0C", "displaymap"]);
        p.paint(0, 4, "travelChest");
        bed(p, 9, 2, "bedSpread2");
    }
}

fn harbor(p: &mut Plan<'_>) {
    // Extend the house east of the radio. Keep the lift bridge visible above
    // the chart table and hang the fog lantern at the foot of the berth.
    pair(p, 8, 0, ["hearthNW", "hearthNE"]);
    pair(p, 8, 1, ["hearthSW", "hearthSE"]);
    bed(p, 9, 2, "bedSpread4");
    p.paint(9, 4, "lanternShelf");
    for y in 2..7 {
        p.open(8, y, plank(8, y));
        if y >= 5 {
            p.open(9, y, "oakEast");
        }
        if y >= 4 {
            p.open(7, y, plank(7, y));
        }
    }
    p.open(7, 7, "joistsSE");
    p.open(8, 7, "joistsSW");
    p.open(9, 7, "oakEastCorner");
    pair(p, 3, 3, ["leftBenchmap", "rightBenchlamp"]);
    pair(p, 3, 4, ["leftApronlog", "rightApronmug"]);
    // A second way around the table when the host stands in the west aisle.
    p.open(0, 6, "oakWest");
    p.open(0, 7, "oakWestCorner");
}

fn apartment(p: &mut Plan<'_>, name: &str) {
    // A former outside wall at x=7 split the tenants' rooms from their
    // displays. Carry the boards through to the actual east wall.
    for y in 2..7 {
        for x in 7..9 {
            p.paint(x, y, plank(x, y));
        }
    }
    pair(p, 7, 7, ["joistsSE", "joistsSW"]);
    match name {
        "MnMinneapolisAnglerHome" => {
            pair(p, 3, 3, ["oakBoard", "oakJoin"]);
            pair(p, 3, 4, ["oakJoin", "oakBoard"]);
            bed(p, 9, 2, "bedSpread4");
            // The child's crayon picture of Dad fishing is read at (9,5).
            p.paint(9, 4, "displayreel");
            p.paint(9, 5, "portrait");
            p.open(9, 6, "oakEast");
            p.open(9, 7, "oakEastCorner");
            p.paint(0, 6, "displayboots");
        }
        "MnMinneapolisCooperativeFlat" => {
            // The shared meal stays beside the spare bedding and its note.
            bed(p, 9, 2, "bedSpread3");
            p.paint(9, 4, "displaycloth");
            p.paint(9, 5, "travelChest");
            p.paint(9, 6, "oakEast");
            p.paint(9, 7, "oakEastCorner");
            pair(p, 3, 3, ["leftBenchpie", "rightBenchbread"]);
            pair(p, 3, 4, ["leftApronfruit", "rightAproncrock"]);
            p.open(0, 6, "oakWest");
            p.open(0, 7, "oakWestCorner");
        }
        "MnMinneapolisMillForemanHome" => {
            // Keep the roll of names at (4,3). The foreman's new east
            // passage is walkable all the way to the reading nook.
            pair(p, 3, 3, ["displayclock", "ledger"]);
            pair(p, 3, 4, ["oakShadeJoin", "oakShade"]);
            for y in 2..6 {
                p.paint(9, y, "oakEast");
            }
            p.paint(9, 6, "mixedBooks");
            p.paint(9, 7, "displaylamp");
            pair(p, 8, 1, ["folio", "books"]);
            p.paint(0, 6, "displayhouse");
        }
        _ => {
            // The bench over the five broomsticks is still at (3,4).
            pair(p, 3, 3, ["oakBoard", "oakJoin"]);
            pair(p, 3, 4, ["toolsTable", "travelChest"]);
            p.paint(9, 2, "planes");
            p.paint(9, 3, "spools");
            for y in 4..7 {
                p.open(9, y, "oakEast");
            }
            p.open(9, 7, "oakEastCorner");
            pair(p, 8, 0, ["displaymallet", "displaythread"]);
        }
    }
}

fn study(p: &mut Plan<'_>, name: &str) {
    if name == "MnRochesterClerkHouse" {
        // A short sorting desk leaves room to pass the freight clerk's
        // sister on her way to the clinic. Parcels sit under the records.
        pair(p, 1, 3, ["ledger", "displaystamp"]);
        p.open(1, 4, "herringboneShade");
        p.open(2, 4, "herringboneShade");
        p.paint(3, 4, "herringbone");
        pair(p, 8, 2, ["galleryfolders", "travelChest"]);
        pair(p, 8, 3, ["books", "mixedBooks"]);
    } else {
        // The missing dispatcher's family keeps the rail timetable on the
        // desk and the letters under the clock at the opposite end.
        pair(p, 1, 3, ["leftBenchtrain", "rightBenchticket"]);
        pair(p, 1, 4, ["leftApronlog", "rightApronstamp"]);
        pair(p, 8, 0, ["railClockLeft", "railClockRight"]);
        pair(p, 8, 1, ["gallerydispatch", "mixedBooks"]);
        pair(p, 8, 2, ["displayletters", "galleryclockwork"]);
        pair(p, 8, 3, ["ledger", "books"]);
    }
}

fn farmhouse(p: &mut Plan<'_>) {
    // Nursery kitchen, with separate bread and seed stores. Preserve the
    // farmer, the berry pickup, and the map pinned between both windows.
    pair(p, 3, 5, ["leftBenchfruit", "rightBenchbread"]);
    pair(p, 3, 6, ["leftApronpie", "rightAproncrock"]);
    p.paint(0, 2, "displaywheat");
    p.paint(0, 3, "flourBin");
    p.paint(0, 4, "pickles");
    p.paint(9, 2, "displaysprouts");
    p.paint(9, 3, "potleaf");
    p.paint(9, 4, "displayspade");
    for y in 5..9 {
        p.open(0, y, "oakWest");
        p.open(9, y, "oakEast");
    }
    p.open(0, 9, "oakWestCorner");
    p.open(9, 9, "oakEastCorner");
}
