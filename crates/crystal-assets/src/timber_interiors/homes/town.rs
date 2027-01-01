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
        "MnNorthShoreSmokehouse" => {
            // Follow the classic stove and fish counter. The two kitchen
            // sections stack down the west wall, facing the aisle at x=1.
            p.paint(0, 2, "kitchenNW");
            p.paint(0, 3, "kitchenSW");
            pair(p, 2, 2, ["leftBenchrillbow", "rightBenchbread"]);
            pair(p, 2, 3, ["leftApronjar", "rightApronmug"]);
        }
        "MnRochesterClerkHouse" => study(p),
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
            pair(p, 1, 3, ["leftBenchrillbow", "rightBenchquill"]);
            pair(p, 1, 4, ["leftApronlog", "rightApronbait"]);
            pair(p, 8, 2, ["displayletters", "lanternShelf"]);
            pair(p, 8, 3, ["ledger", "mixedBooks"]);
            pair(p, 0, 0, ["displayloobit", "displayreel"]);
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
}

fn hearth(p: &mut Plan<'_>, x: usize) {
    pair(p, x, 0, ["hearthNW", "hearthNE"]);
    pair(p, x, 1, ["hearthSW", "hearthSE"]);
}

fn kitchen(p: &mut Plan<'_>, x: usize) {
    pair(p, x, 0, ["kitchenNW", "kitchenNE"]);
    pair(p, x, 1, ["kitchenSW", "kitchenSE"]);
}

// The old northeast corner is solid. Use it for the headboard and lamp
// and leave the tile next to the quilt walkable for getting into bed.
fn berth(p: &mut Plan<'_>, quilt: &'static str) {
    pair(p, 8, 0, ["chandelierNW", "chandelierNE"]);
    p.paint(8, 1, "lanternShelf");
    bed(p, 9, 1, quilt);
}

fn hillside(p: &mut Plan<'_>, name: &str) {
    let fixtures: &[(usize, usize)] = match name {
        "MnDuluthHillHouse" => &[],
        "MnDetroitLakesCanoeCabin" => &[(0, 3), (0, 4), (9, 5)],
        _ => &[(9, 3), (9, 4), (0, 5)],
    };
    wings(p, fixtures);
    hearth(p, 0);
    kitchen(p, 8);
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
            // Use the old desk bay for the bed and lamp. Keep both
            // appliance doors clear all the way to the entrance aisle.
            bed(p, 6, 0, "bedSpread4");
            p.paint(7, 0, "displayclock");
            p.paint(7, 1, "lanternShelf");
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
        &[(9, 4), (9, 5)]
    } else {
        &[(0, 4), (9, 2)]
    };
    wings(p, fixtures);
    // Retain the ranger's narrow service counter at (2,2)..(2,3).
    for y in 3..7 {
        p.paint(7, y, plank(7, y));
    }
    p.paint(2, 6, "oakBoard");
    if name == "MnRainyRiverWarmingHut" {
        hearth(p, 0);
        kitchen(p, 8);
        pair(p, 6, 1, ["oakShade", "oakShadeJoin"]);
        pair(p, 6, 0, ["displaymitten", "displaythread"]);
        pair(p, 2, 1, ["spools", "displaycloth"]);
        bed(p, 9, 4, "bedSpread3");
    } else {
        // Keep the original hearth on block 2d and face the kitchen into
        // the free west aisle. The service counter remains beside the range.
        kitchen(p, 0);
        hearth(p, 6);
        p.paint(0, 4, "travelChest");
        berth(p, "bedSpread2");
    }
}

fn harbor(p: &mut Plan<'_>) {
    // Leave a full row of boards between the headboard and the fireplace.
    hearth(p, 8);
    p.open(9, 2, "oakEast");
    bed(p, 9, 3, "bedSpread4");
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

fn study(p: &mut Plan<'_>) {
    // A short sorting desk leaves room to pass the freight clerk's
    // sister on her way to the clinic. Parcels sit under the records.
    pair(p, 1, 3, ["ledger", "displaystamp"]);
    p.open(1, 4, "herringboneShade");
    p.open(2, 4, "herringboneShade");
    p.paint(3, 4, "herringbone");
    pair(p, 8, 2, ["galleryfolders", "travelChest"]);
    pair(p, 8, 3, ["books", "mixedBooks"]);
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
