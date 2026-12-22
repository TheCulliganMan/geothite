//! Twelve-square homes. Existing tables, cabinets and shadow margins can
//! change use. A previously walkable tile must remain a safe arrival.
use super::Plan;

pub(super) fn furnish(name: &str, p: &mut Plan<'_>) {
    if p.width != 12 {
        return;
    }
    match (name, p.height) {
        ("MnBemidjiNorthHouse", 8) => {
            // A reading nook beside the owl rug and the child's notebook.
            pair(p, 1, 1, ["displaylamp", "mixedBooks"]);
            bed(p, 1, 2, "bedSpread3");
            p.open(7, 2, "oakShadeJoin");
            p.paint(9, 1, "pitcher");
            p.paint(1, 4, "travelChest");
            p.paint(9, 6, "potleaf");
            return_lane(p, 6, 3, 8);
        }
        ("MnBemidjiShelfHouse", 8) => {
            // The shelf wraps into a small writing desk by the window.
            p.open(5, 2, "oakShadeJoin");
            p.paint(10, 1, "displaystack");
            p.paint(10, 2, "books");
            bed(p, 10, 3, "bedSpread5");
            pair(p, 0, 4, ["leftBenchletters", "rightBenchbook"]);
            pair(p, 0, 5, ["leftApronquill", "rightApronmug"]);
            return_lane(p, 6, 4, 9);
        }
        ("MnDuluthFisherCottage", 12) => {
            // Two berths with a shared lamp and a drying rack. Keep the
            // fishing notes and the grandchild's side of the table clear.
            p.paint(1, 4, "displaylamp");
            p.paint(1, 5, "travelChest");
            pair(p, 9, 2, ["displayreel", "displaytrout"]);
            p.paint(10, 3, "nets");
            p.paint(10, 4, "displaybait");
            side_lane(p, 6, 9);
            return_lane(p, 10, 3, 9);
        }
        ("MnDuluthForemanHome", 12) => {
            // Shift clock, boots and a bunk set back from the work table.
            p.paint(10, 5, "displayclock");
            bed(p, 10, 6, "bedSpread4");
            p.paint(10, 8, "displayboots");
            p.open(8, 6, "oakBoard");
            p.open(8, 7, "oakJoin");
            pair(p, 1, 6, ["displaylog", "oakWest"]);
            p.paint(1, 7, "ledger");
            return_lane(p, 10, 4, 8);
        }
        ("MnDuluthHillGardenHouse", 12) => {
            // A greenhouse aisle between the seed racks, with a clear turn
            // below the flower beds rather than a dead end behind the pots.
            p.open(3, 6, "oakShade");
            p.open(3, 7, "oakBoard");
            p.open(8, 6, "oakShadeJoin");
            p.paint(2, 7, "displayspade");
            p.paint(2, 8, "potiris");
            p.paint(9, 8, "displaysprouts");
            return_lane(p, 10, 3, 8);
        }
        ("MnDuluthLakesideHome", 12) => {
            // The shore log at (8,7) stays readable from the south and west.
            pair(p, 0, 4, ["leftBenchmap", "rightBenchglass"]);
            pair(p, 0, 5, ["leftApronquill", "rightApronlog"]);
            clear_table(p, 3, 7);
            bed(p, 1, 7, "bedSpread2");
            p.paint(1, 6, "lantern");
            p.paint(1, 9, "displayboots");
            p.paint(9, 3, "displaypaddle");
        }
        ("MnDuluthPointGardenHome", 12) => {
            // Preserve the seedling interaction and open a cross aisle to
            // the two isolated squares behind the garden.
            p.open(8, 8, "oakShadeJoin");
            p.open(8, 9, "joistsSW");
            p.paint(9, 7, "potrose");
            pair(p, 1, 6, ["potleaf", "oakWest"]);
            p.paint(1, 7, "displayfruit");
            p.paint(1, 8, "pickles");
            p.paint(1, 9, "displayjar");
            return_lane(p, 10, 5, 9);
        }
        ("MnDuluthPotteryHouse", 12) => {
            // Glaze shelves alongside the kiln. The apprentice can reach
            // the paint bench and the signed bowl from either aisle.
            p.paint(1, 3, "displayjar");
            p.paint(1, 4, "displaybowl");
            p.paint(1, 5, "displaypaint");
            p.paint(2, 8, "displaycrock");
            p.paint(2, 9, "sideboard");
            side_lane(p, 5, 9);
            return_lane(p, 10, 2, 9);
        }
        ("MnDuluthSandHouse", 12) => {
            // Keep both sleeping places. Set the rock-sorting table in
            // the south alcove, away from the two residents.
            pair(p, 3, 10, ["leftBenchjar", "rightBenchglass"]);
            pair(p, 3, 11, ["leftApronrock", "rightApronbook"]);
            p.paint(1, 6, "displaylamp");
            p.paint(1, 7, "travelChest");
            p.paint(10, 6, "displayrock");
            p.paint(10, 7, "displayjar");
            return_lane(p, 10, 5, 9);
        }
        ("MnDuluthSlipHouse", 12) => {
            // Supper by the lift bridge, a bunk and the ship log below.
            pair(p, 0, 5, ["leftBenchbread", "rightBenchmug"]);
            pair(p, 0, 6, ["leftApronbook", "rightApronkettle"]);
            clear_table(p, 3, 7);
            p.paint(1, 7, "lantern");
            bed(p, 1, 8, "bedSpread7");
            p.paint(9, 9, "nets");
            return_lane(p, 10, 2, 7);
        }
        ("MnDuluthTerraceHome", 12) => {
            // Baking supplies by the hearth and a family pie at the table.
            p.paint(1, 3, "flourBin");
            p.paint(1, 4, "displaybread");
            p.paint(1, 5, "pickles");
            p.paint(1, 6, "sideboard");
            bed(p, 10, 5, "bedSpread3");
            p.paint(10, 7, "displaylamp");
            return_lane(p, 10, 2, 9);
        }
        ("MnMinneapolisMillWorkersHouse", 8) => {
            // Keep the wheat sample on the original workbench at (9,5).
            pair(p, 8, 0, ["displaywheat", "displayclock"]);
            pair(p, 10, 0, ["displaybread", "displaylamp"]);
            pair(p, 8, 1, ["flourBin", "pickles"]);
            pair(p, 10, 1, ["ledger", "sideboard"]);
            p.paint(11, 2, "displayboots");
            p.paint(11, 3, "travelChest");
            p.paint(0, 6, "displaykettle");
            floor(p, 3, 3, 2, 2);
            p.paint(7, 6, "oakJoin");
        }
        ("MnMinneapolisNortheastHome", 8) => {
            // Remove the half table in front of the loom. Keep the
            // teapot conversation at the complete table on the right.
            p.open(3, 3, "oakJoin");
            p.open(4, 3, "oakBoard");
            pair(p, 3, 4, ["oakBoard", "oakJoin"]);
            floor(p, 8, 2, 2, 2);
            pair(p, 8, 0, ["displaythread", "displaycloth"]);
            pair(p, 10, 0, ["displayloom", "lantern"]);
            pair(p, 8, 1, ["spools", "loom"]);
            bed(p, 11, 2, "bedSpread5");
            p.paint(7, 6, "oakJoin");
        }
        ("MnMinneapolisRiverFamilyHome", 8) => {
            floor(p, 8, 2, 4, 4);
            p.paint(7, 6, "oakJoin");
            // Work on the model boat. The lamp and chest stay in the
            // riverside corner where the family's keepsake is examined.
            pair(p, 3, 3, ["leftBenchboat", "rightBenchpaddle"]);
            pair(p, 3, 4, ["leftAprongear", "rightApronmallet"]);
            bed(p, 11, 6, "bedSpread2");
            p.paint(0, 6, "displayloon");
        }
        ("MnStPaulStreetGardenHouse", 8) => {
            // Keep the established path to the window and the modeled furniture.
            p.open(8, 2, "oakShade");
            p.open(8, 3, "oakBoard");
            p.paint(8, 5, "displaysprouts");
            p.paint(11, 2, "potrose");
            p.paint(11, 3, "potiris");
            p.paint(11, 4, "potleaf");
            p.paint(11, 5, "displayspade");
            p.paint(0, 6, "displayrose");
            floor(p, 3, 3, 2, 2);
            floor(p, 8, 6, 2, 2);
            p.paint(7, 6, "oakJoin");
            garden_house(p);
        }
        ("MnR01Farmhouse", 10) => {
            // Nelson's kitchen. Preserve the calendar, item, farmer and
            // child's route around the table. Keep its quilt underfoot.
            p.paint(0, 2, "farmSheaf");
            p.paint(0, 3, "farmPail");
            p.paint(0, 4, "stove");
            p.paint(0, 5, "displaykettle");
            p.paint(0, 6, "flourBin");
            bed(p, 0, 7, "bedSpread3");
            p.paint(11, 2, "potdaisy");
            p.paint(11, 3, "displaysprouts");
            p.paint(11, 4, "farmApples");
            p.paint(11, 5, "pickles");
            p.paint(11, 6, "farmCups");
            p.paint(11, 7, "sideboard");
            p.paint(11, 8, "displayboots");
        }
        _ => {}
    }
}

// The expanded garden flat repeats the former south wall and part of a
// carpet in the middle of the room. Lay the boards by walking square, with
// a single hemmed rug between the two residents and the entrance.
fn garden_house(p: &mut Plan<'_>) {
    for y in 1..8 {
        for x in 0..12 {
            let tile = match (x, y) {
                (0, 1) => "books",
                (1, 1) => "orchidShelf",
                (2, 1) => "screen",
                (7 | 11, 1) => "receiver",
                (_, 1) if x % 2 == 0 => "oakShade",
                (_, 1) => "oakShadeJoin",
                (0, 6) => "potrose",
                (0, 7) => "travelChest",
                (0, _) => "oakWest",
                (2, 7) => "spruceExitL",
                (3, 7) => "spruceExitR",
                (11, 7) => "sideboard",
                (_, 7) => "gardenSill",
                (4, 4) => "wovenrose2A",
                (5, 4) => "wovenrose2B",
                (4, 5) => "wovenrose2C",
                (5, 5) => "wovenrose2D",
                // The pea pods are read at (8,4). Both halves of their
                // planter sit on the two remaining solid squares.
                (8, 4) => "peaTrellis",
                (8, 5) => "peaBox",
                (11, 2) => "troughpotleaf",
                (11, 3) => "troughpotiris",
                (11, 4) => "gardenTools",
                (11, 5) => "walnutDrawers",
                (11, 6) => "troughpotleaf",
                _ => board(x, y),
            };
            p.classic(x, y, tile);
        }
    }
    // The bottle shelf covers the other two panels of this window.
    p.classic(4, 0, "cityView2x1A");
    p.classic(5, 0, "cityView2x1B");
}

fn pair(p: &mut Plan<'_>, x: usize, y: usize, [left, right]: [&'static str; 2]) {
    p.paint(x, y, left);
    p.paint(x + 1, y, right);
}

fn bed(p: &mut Plan<'_>, x: usize, y: usize, quilt: &'static str) {
    p.paint(x, y, "pillow");
    p.paint(x, y + 1, quilt);
}

fn floor(p: &mut Plan<'_>, x: usize, y: usize, width: usize, height: usize) {
    for row in y..y + height {
        for col in x..x + width {
            p.paint(col, row, board(col, row));
        }
    }
}

fn board(x: usize, y: usize) -> &'static str {
    if (x + y) % 2 == 0 {
        "oakBoard"
    } else {
        "oakJoin"
    }
}

fn clear_table(p: &mut Plan<'_>, x: usize, y: usize) {
    for row in y..y + 2 {
        for col in x..x + 2 {
            p.open(col, row, board(col, row));
        }
    }
}

fn side_lane(p: &mut Plan<'_>, top: usize, bottom: usize) {
    for y in top..=bottom {
        p.paint(9, y, board(9, y));
        p.open(10, y, "oakEast");
    }
}

fn return_lane(p: &mut Plan<'_>, y: usize, left: usize, right: usize) {
    for x in left..=right {
        if x == 6 || x == 7 {
            p.paint(x, y, board(x, y));
        } else {
            p.open(
                x,
                y,
                if x == left {
                    "oakWestCorner"
                } else if x == right {
                    "oakEastCorner"
                } else if x % 2 == 0 {
                    "joistsSW"
                } else {
                    "joistsSE"
                },
            );
        }
        if matches!(
            p.tile(x, y - 1),
            "oakWestCorner" | "oakEastCorner" | "joistsSW" | "joistsSE"
        ) {
            p.paint(x, y - 1, board(x, y - 1));
        }
    }
}
