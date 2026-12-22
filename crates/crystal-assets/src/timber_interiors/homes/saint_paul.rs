//! Saint Paul interiors in classic view. The expanded venues reuse the
//! old south rail, west trim and carpet splits in the middle of the room.
use super::Plan;

fn row(p: &mut Plan<'_>, x: usize, y: usize, names: &[&'static str]) {
    for (offset, &name) in names.iter().enumerate() {
        p.classic(x + offset, y, name);
    }
}

fn column(p: &mut Plan<'_>, x: usize, y: usize, names: &[&'static str]) {
    for (offset, &name) in names.iter().enumerate() {
        p.classic(x, y + offset, name);
    }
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
const FAIR: [&str; 4] = [
    "fieldView4x0A",
    "fieldView4x0B",
    "fieldView4x0C",
    "fieldView4x0D",
];
const CAPITOL: [&str; 4] = [
    "domeView4x0A",
    "domeView4x0B",
    "domeView4x0C",
    "domeView4x0D",
];

pub(super) fn furnish(name: &str, p: &mut Plan<'_>) {
    if name == "MnIcemythServicePassage" && (p.width, p.height) == (14, 14) {
        // The demonstration case and its maintenance console frame a clear
        // central aisle. The lower cabinet ends just above the return stair.
        row(p, 2, 2, &["lakeView2x0A", "lakeView2x0B"]);
        row(p, 10, 2, &["lakeView2x1A", "lakeView2x1B"]);
        row(p, 4, 4, &["casegearA", "casegearB"]);
        row(p, 4, 5, &["casegearC", "casegearD"]);
        row(p, 10, 6, &["screen", "grille"]);
        row(p, 2, 8, &["workRailLeft", "workRailRight"]);
        row(p, 2, 9, &["galleryplanes", "galleryfolders"]);
        p.classic(3, 11, "hallRail");
        return;
    }
    let Some(place) = name.strip_prefix("MnStPaul") else {
        return;
    };
    match (p.width, p.height) {
        (12, 8) | (14, 8) => extended(place, p),
        (16, 12) => hall(place, p),
        _ => {}
    }
}

#[derive(Clone, Copy)]
enum Finish {
    Oak,
    Pine,
    Parquet,
    Pavers,
}

impl Finish {
    fn plank(self, x: usize, y: usize, width: usize) -> &'static str {
        let oak = matches!(self, Self::Oak);
        if y == 7 {
            return match (oak, x + 1 == width, x % 2) {
                (true, true, _) => "oakEastCorner",
                (true, _, 0) => "joistsSW",
                (true, _, _) => "joistsSE",
                (false, true, _) => "galleryEastCorner",
                _ => "hallRail",
            };
        }
        if x == 0 {
            return if oak { "oakWest" } else { "galleryWest" };
        }
        if x + 1 == width {
            return if oak { "oakEast" } else { "galleryEast" };
        }
        let even = (x + y).is_multiple_of(2);
        match (self, even, y) {
            (Self::Oak, true, 1) => "oakShade",
            (Self::Oak, false, 1) => "oakShadeJoin",
            (Self::Oak, true, _) => "oakBoard",
            (Self::Oak, false, _) => "oakJoin",
            (Self::Pine, true, 1) => "ashShade",
            (Self::Pine, false, 1) => "pineShade",
            (Self::Pine, true, _) => "ash",
            (Self::Pine, false, _) => "pine",
            (Self::Parquet, _, 1) => "herringboneShade",
            (Self::Parquet, _, _) => "herringbone",
            (Self::Pavers, _, 1) => "paversShade",
            (Self::Pavers, _, _) => "pavers",
        }
    }
}

// Reuse the four quadrants of each room's own textile. Leave the center of
// the entrance, the actor positions and the little floor inlays unobscured.
fn extended(place: &str, p: &mut Plan<'_>) {
    let (finish, rug_x) = match (place, p.width) {
        ("BoatCoop", 14) => (Finish::Oak, 5),
        ("FairCraftHouse", 12) => (Finish::Oak, 5),
        ("FairInfoHouse", 12) | ("FairQuizPavilion", 14) => (Finish::Pavers, 4),
        ("SummitMoveStudyHouse", 12) => (Finish::Parquet, 3),
        ("SummitPressHouse", 14) => (Finish::Parquet, 6),
        ("TransitHeritageHouse", 14) => (Finish::Pine, 5),
        _ => return,
    };
    if !p.tile(0, 2).starts_with("woven") {
        return;
    }
    for y in 1..8 {
        for x in 0..p.width {
            let tile = p.tile(x, y);
            if tile.starts_with("woven")
                || tile.starts_with("oak")
                || tile.starts_with("joists")
                || tile.starts_with("pine")
                || tile.starts_with("ash")
                || tile.starts_with("pavers")
                || tile.starts_with("herringbone")
                || matches!(
                    tile,
                    "hallRail" | "galleryWest" | "galleryEast" | "galleryEastShade"
                )
            {
                p.classic(x, y, finish.plank(x, y, p.width));
            }
        }
    }
    for y in 0..2 {
        for x in 0..2 {
            p.classic(rug_x + x, 4 + y, p.tile(x, 2 + y));
        }
    }
    match place {
        "BoatCoop" => {
            row(p, 1, 0, &["loftLightLeft", "loftLightRight"]);
            row(p, 8, 0, &RIVER);
            row(p, 12, 0, &["canoeRackLeft", "canoeRackRight"]);
            row(p, 12, 1, &["nets", "sideboard"]);
            // The engraved screwdriver is on the front of the boat bench.
            row(p, 9, 4, &["leftAprongear", "rightApronmallet"]);
            column(
                p,
                13,
                2,
                &["displayreel", "nets", "displaypaddle", "travelChest"],
            );
        }
        "FairCraftHouse" => {
            p.classic(2, 0, "lantern");
            row(
                p,
                8,
                0,
                &["displayloom", "displaythread", "displaycloth", "lantern"],
            );
            row(p, 8, 1, &["loom", "spools", "books", "sideboard"]);
            // The left island has just two solid squares. Keep the full
            // four-square weaving table for the hat at (9,4).
            row(p, 3, 4, &["spools", "loom"]);
        }
        "FairInfoHouse" => {
            row(p, 1, 0, &["hallchandelierNW", "hallchandelierNE"]);
            row(p, 8, 0, &FAIR);
            row(p, 8, 1, &["galleryfolders", "ledger", "paper", "sideboard"]);
            column(p, 8, 2, &["displayticket", "chart"]);
            column(p, 8, 6, &["displaymap", "gallerydispatch"]);
        }
        "FairQuizPavilion" => {
            row(p, 1, 0, &["hallchandelierNW", "hallchandelierNE"]);
            row(p, 8, 0, &["railClockLeft", "railClockRight"]);
            row(p, 10, 0, &FAIR);
            row(p, 8, 1, &["paper", "ledger", "books", "galleryhymnals"]);
            // Two independent counters. No apron projects into either aisle.
            row(p, 9, 3, &["displaysheet", "displaybell"]);
            row(p, 9, 7, &["displayticket", "displayprize"]);
            column(
                p,
                13,
                2,
                &[
                    "displaycup",
                    "gallerylanternShelf",
                    "displayprize",
                    "sideboard",
                ],
            );
        }
        "SummitMoveStudyHouse" => {
            row(p, 1, 0, &["hallchandelierNW", "hallchandelierNE"]);
            row(
                p,
                8,
                0,
                &[
                    "displaybook",
                    "displaygear",
                    "workRailLeft",
                    "workRailRight",
                ],
            );
            row(
                p,
                8,
                1,
                &["books", "galleryfolders", "mixedBooks", "sideboard"],
            );
            p.classic(9, 5, "leftBenchlog");
        }
        "SummitPressHouse" => {
            row(p, 1, 0, &["hallchandelierNW", "hallchandelierNE"]);
            row(p, 10, 0, &CITY);
            row(
                p,
                8,
                1,
                &["galleryfolders", "ledger", "mixedBooks", "books"],
            );
            row(p, 9, 5, &["leftBenchmap", "rightBenchglass"]);
            row(p, 9, 6, &["leftApronsheet", "rightApronquill"]);
            column(
                p,
                13,
                2,
                &["displaystack", "press", "paper", "gallerydispatch"],
            );
        }
        "TransitHeritageHouse" => {
            // The Rails, Clock and Press wall panels are added by the
            // classic residence layer. Keep one complete skyline between.
            row(p, 12, 0, &["railClockLeft", "railClockRight"]);
            row(
                p,
                8,
                1,
                &["ledger", "gallerydispatch", "galleryclockwork", "sideboard"],
            );
            column(
                p,
                8,
                2,
                &["displaytrain", "gallerydispatch", "ledger", "sideboard"],
            );
            column(
                p,
                13,
                2,
                &[
                    "displayclock",
                    "gallerylanternShelf",
                    "displaymap",
                    "ledger",
                ],
            );
        }
        _ => {}
    }
}

// Six halls have a two-square vestibule inside the solid surround.
// Face that wall toward the street and carry the floor up to its sill.
fn entrance(p: &mut Plan<'_>, finish: Finish) {
    for x in 4..14 {
        if matches!(p.tile(x, 9), "hallRail" | "joistsSW" | "joistsSE") {
            p.classic(x, 9, finish.plank(x, 5, p.width));
        }
        if p.tile(x, 10) != "shadow" || p.tile(x, 11) != "shadow" {
            continue;
        }
        let panel = match x {
            4 => "fairJamb",
            13 => "fairPost",
            _ => "fairPanel",
        };
        p.classic(x, 10, panel);
        p.classic(x, 11, "saintPaulCornice");
    }
}

fn produce(p: &mut Plan<'_>, x: usize, y: usize, names: &[&'static str]) {
    for (dx, &name) in names.iter().enumerate() {
        let cell = &mut p.cells[y * p.width + x + dx];
        if cell
            .as_mut()
            .and_then(|c| c.set_classic(p.art, name, "fairHorticulture"))
            .is_none()
        {
            p.missing = Some(name);
        }
    }
}

fn agriculture(p: &mut Plan<'_>) {
    entrance(p, Finish::Pavers);
    row(p, 3, 2, &FAIR);
    row(
        p,
        8,
        2,
        &["fieldView3x0A", "fieldView3x0B", "fieldView3x0C"],
    );
    row(p, 11, 2, &["displaywheat", "woodView2x0A", "woodView2x0B"]);
    // The host describes a pumpkin that split the table. Its broken planks
    // sit over the two left display squares, well clear of the aisle.
    produce(p, 2, 4, &["fairPumpkinNW", "fairPumpkinNE"]);
    produce(p, 2, 5, &["fairPumpkinSW", "fairPumpkinSE"]);
    column(p, 2, 6, &["galleryorchidShelf", "sideboard"]);
    // The interactable seedling trial at (8,4) has dissimilar soils.
    // Keep (8,5) open. The watering supplies are on the right-hand return.
    produce(p, 8, 4, &["fairSand", "fairClay"]);
    p.classic(8, 5, "paversShade");
    column(p, 9, 5, &["galleryfolders", "gardenTools", "travelChest"]);
    // Opposite the pumpkin, a blue ribbon for the neighbors' tomato and
    // bean harvest. The final low crate leaves the entry and register clear.
    produce(p, 12, 4, &["fairPrize"]);
    p.classic(13, 4, "displaywheat");
    produce(p, 12, 5, &["fairCrateLeft", "fairCrateRight"]);
    column(p, 12, 6, &["galleryflourBin", "sideboard"]);
    produce(p, 4, 8, &["fairCrateLeft", "fairCrateRight"]);
}

// The large rooms already have intact circulation, rugs and cases. Finish
// the interrupted windows and keep bookcases distinct from the wall above.
fn hall(place: &str, p: &mut Plan<'_>) {
    match place {
        "AnglerHouse" => {
            row(p, 2, 0, &["lakeView3x0A", "lakeView3x0B", "lakeView3x0C"]);
            row(
                p,
                9,
                0,
                &["riverView3x0A", "riverView3x0B", "riverView3x0C"],
            );
            row(p, 14, 0, &["lakeView2x1A", "lakeView2x1B"]);
        }
        "ArchiveAnnex" | "EastWorkshop" | "WestsideCommunity" => {
            row(p, 1, 0, &CITY);
        }
        "CapitolArchive" => {
            row(p, 5, 0, &["cityView2x1A", "cityView2x1B"]);
        }
        "CivicMuseum" => {
            row(p, 1, 0, &CAPITOL);
            p.classic(5, 0, "lantern");
            row(p, 9, 0, &["cityView2x1A", "cityView2x1B"]);
            row(p, 13, 0, &["displayrock", "displaybowl", "displaygear"]);
        }
        "CommunityHall" | "FreightOffice" => {
            row(p, 3, 2, &CITY);
            if place == "CommunityHall" {
                entrance(p, Finish::Oak);
                row(p, 12, 4, &["displaymitten", "lantern"]);
            } else {
                entrance(p, Finish::Pine);
                row(p, 2, 4, &["displayletters", "displaystamp"]);
            }
            row(p, 9, 2, &["cityView3x1A", "cityView3x1B", "cityView3x1C"]);
            row(p, 12, 2, &["cityView2x1A", "cityView2x1B"]);
        }
        "SouthLandingInn" => {
            entrance(p, Finish::Oak);
            // The lettered register stays on the wall at (2,3). Use one
            // low reception desk in the centre with the bell on its top.
            row(p, 5, 7, &["landingLedger", "landingBell"]);
            row(p, 5, 8, &["landingCaseL", "landingCaseR"]);
            row(p, 3, 2, &RIVER);
            row(
                p,
                9,
                2,
                &["riverView3x1A", "riverView3x1B", "riverView3x1C"],
            );
            row(p, 12, 2, &["lakeView2x1A", "lakeView2x1B"]);
            // The old hearth feet extended onto two walkable cells.
            row(p, 9, 3, &["oakShade", "oakShadeJoin"]);
        }
        "FairAgricultureHall" => agriculture(p),
        "FairBreederBarn" => {
            row(p, 1, 0, &FAIR);
            row(
                p,
                13,
                0,
                &["fieldView3x0A", "fieldView3x0B", "fieldView3x0C"],
            );
            produce(p, 11, 9, &["fairCrateLeft", "fairCrateRight"]);
            p.classic(13, 9, "fodder");
        }
        "FairExhibitionHall" => {
            entrance(p, Finish::Parquet);
            row(p, 8, 2, &["woodView2x1A", "woodView2x1B"]);
            row(p, 12, 2, &["woodView2x0A", "woodView2x0B"]);
        }
        "SouthLandingSurvey" => {
            entrance(p, Finish::Pine);
            row(p, 8, 2, &["displaymap", "displayquill", "displayclock"]);
        }
        "SummitExhibitionClub" => {
            row(p, 1, 0, &CAPITOL);
            row(p, 13, 0, &["cityView3x1A", "cityView3x1B", "cityView3x1C"]);
        }
        "WestSeventhBooks" => {
            row(p, 1, 0, &CITY);
            row(p, 5, 0, &["cityView2x1A", "cityView2x1B"]);
            row(p, 5, 1, &["oakShade", "oakShadeJoin"]);
        }
        "WestsideArena" => {
            row(
                p,
                0,
                0,
                &[
                    "stageView4x0A",
                    "stageView4x0B",
                    "stageView4x0C",
                    "stageView4x0D",
                ],
            );
            row(
                p,
                12,
                0,
                &[
                    "stageView4x2A",
                    "stageView4x2B",
                    "stageView4x2C",
                    "stageView4x2D",
                ],
            );
            row(
                p,
                10,
                2,
                &["displayticket", "displaycup", "displayprize", "travelChest"],
            );
        }
        _ => {}
    }
}
