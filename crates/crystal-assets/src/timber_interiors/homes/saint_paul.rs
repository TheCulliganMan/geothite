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
            // The screwdriver stays with the two-square repair bench.
            worktable(p, 9, 3, &["capitalToolsL", "capitalToolsR"]);
            fixture(p, 0, 1, &["capitalKitsL", "capitalKitsR"]);
            p.classic(13, 2, "nets");
            fixture(p, 13, 3, &["capitalBag"]);
            fixture(p, 13, 4, &["capitalBag"]);
            fixture(p, 13, 5, &["capitalDrawer"]);
        }
        "FairCraftHouse" => {
            fixture(p, 1, 0, PANELS);
            fixture(p, 8, 0, PANELS);
            row(p, 10, 0, &["displaycloth", "lantern"]);
            row(p, 8, 1, &["loom", "spools"]);
            // The left island has just two solid squares. Keep the full
            // four-square weaving table for the hat at (9,4).
            fixture(p, 3, 4, &["capitalTextilesL", "capitalTextilesR"]);
            worktable(p, 9, 3, &["capitalKnitL", "capitalKnitR"]);
            fixture(p, 10, 1, DRAWERS);
        }
        "FairInfoHouse" => {
            row(p, 1, 0, &["hallchandelierNW", "hallchandelierNE"]);
            row(p, 8, 0, &FAIR);
            fixture(p, 8, 1, MANUSCRIPTS);
            fixture(p, 10, 1, DRAWERS);
            fixture(p, 11, 2, &["capitalSchedule"]);
            fixture(p, 11, 3, &["capitalBinders"]);
            fixture(p, 11, 6, &["capitalBinders"]);
            fixture(p, 11, 7, &["capitalDrawer"]);
            column(p, 8, 2, &["displayticket", "chart"]);
            p.classic(8, 6, "displaymap");
            fixture(p, 8, 7, &["capitalDrawer"]);
        }
        "FairQuizPavilion" => {
            row(p, 1, 0, &["hallchandelierNW", "hallchandelierNE"]);
            row(p, 8, 0, &["railClockLeft", "railClockRight"]);
            row(p, 10, 0, &FAIR);
            fixture(p, 8, 1, MANUSCRIPTS);
            fixture(p, 10, 1, DRAWERS);
            fixture(p, 12, 1, BOXES);
            // Two independent counters. No apron projects into either aisle.
            fixture(p, 9, 3, &["capitalBuzzerL", "capitalBuzzerR"]);
            fixture(p, 9, 7, &["capitalPrizeL", "capitalPrizeR"]);
            p.classic(13, 2, "displaycup");
            fixture(p, 13, 3, &["capitalSchedule"]);
            fixture(p, 13, 4, &["capitalBinders"]);
            fixture(p, 13, 5, &["capitalDrawer"]);
        }
        "SummitMoveStudyHouse" => {
            fixture(p, 1, 0, PANELS);
            fixture(p, 8, 0, PANELS);
            row(p, 10, 0, &["workRailLeft", "workRailRight"]);
            fixture(p, 8, 1, TITLES);
            fixture(p, 10, 1, DRAWERS);
            worktable(p, 9, 5, &["capitalLogL", "capitalLogR"]);
        }
        "SummitPressHouse" => {
            row(p, 1, 0, &["hallchandelierNW", "hallchandelierNE"]);
            fixture(p, 8, 0, PANELS);
            row(p, 10, 0, &CITY);
            fixture(p, 8, 1, MANUSCRIPTS);
            fixture(p, 10, 1, DRAWERS);
            fixture(p, 12, 1, FILES);
            worktable(p, 3, 3, &["capitalPressL", "capitalPressR"]);
            worktable(p, 9, 5, CHART);
            p.classic(13, 2, "press");
            fixture(p, 13, 3, &["capitalBinders"]);
            fixture(p, 13, 4, &["capitalDrawer"]);
            fixture(p, 13, 5, &["capitalDrawer"]);
        }
        "TransitHeritageHouse" => {
            // The Rails, Clock and Press wall panels are added by the
            // classic residence layer. Keep one complete skyline between.
            row(p, 12, 0, &["railClockLeft", "railClockRight"]);
            fixture(p, 8, 1, DRAWERS);
            fixture(p, 10, 1, FILES);
            fixture(p, 12, 1, DRAWERS);
            p.classic(8, 2, "displaytrain");
            p.classic(13, 2, "displayclock");
            for x in [8, 13] {
                fixture(p, x, 3, &["capitalSchedule"]);
                fixture(p, x, 4, &["capitalSchedule"]);
                fixture(p, x, 5, &["capitalBinders"]);
            }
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

fn finish_row(p: &mut Plan<'_>, x: usize, y: usize, names: &[&'static str], palette: &str) {
    for (dx, &name) in names.iter().enumerate() {
        let cell = &mut p.cells[y * p.width + x + dx];
        if cell
            .as_mut()
            .and_then(|c| c.set_classic(p.art, name, palette))
            .is_none()
        {
            p.missing = Some(name);
        }
    }
}

fn produce(p: &mut Plan<'_>, x: usize, y: usize, names: &[&'static str]) {
    finish_row(p, x, y, names, "fairHorticulture");
}

fn fixture(p: &mut Plan<'_>, x: usize, y: usize, names: &[&'static str]) {
    finish_row(p, x, y, names, "capitalOak");
}

// The work surface and its base occupy exactly the four solid squares.
// Keep the object on the table in the same column as its event.
fn worktable(p: &mut Plan<'_>, x: usize, y: usize, top: &[&'static str; 2]) {
    fixture(p, x, y, top);
    fixture(p, x, y + 1, DRAWERS);
}

const DRAWERS: &[&str; 2] = &["capitalDrawersL", "capitalDrawersR"];
const PANELS: &[&str; 2] = &["capitalPanelsL", "capitalPanelsR"];
const BOXES: &[&str; 2] = &["capitalBoxesL", "capitalBoxesR"];
const MANUSCRIPTS: &[&str; 2] = &["capitalManuscriptsL", "capitalManuscriptsR"];
const TITLES: &[&str; 2] = &["capitalTitlesL", "capitalTitlesR"];
const FILES: &[&str; 2] = &["capitalFilesL", "capitalFilesR"];
const CHART: &[&str; 2] = &["capitalChartL", "capitalChartR"];
const SEATS: &[&str; 2] = &["capitalSeatsL", "capitalSeatsR"];
const SOUP: &[&str; 2] = &["capitalSoupL", "capitalSoupR"];

fn side_rail(p: &mut Plan<'_>) {
    for y in 2..8 {
        let name = match y {
            2 => "capitalCap",
            7 => "capitalFoot",
            _ => "capitalRail",
        };
        fixture(p, 15, y, &[name]);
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

// Leave a solid mullion between view pairs. Each WINDOW event still sits
// on the right sash, including the two east windows of the waterfront.
fn city_wall(p: &mut Plan<'_>) {
    fixture(p, 0, 0, PANELS);
    row(p, 2, 0, &["cityView2x1A", "cityView2x1B"]);
    fixture(p, 4, 0, PANELS);
    row(p, 6, 0, &["cityView2x0A", "cityView2x0B"]);
}

fn archive_case(
    p: &mut Plan<'_>,
    x: usize,
    y: usize,
    stock: &[&str; 2],
    base: &[&str; 2],
    role: usize,
    phase: usize,
) {
    let Some(palette) = p.art.palettes.get("capitalOak") else {
        p.missing = Some("capitalOak");
        return;
    };
    // Both halves of both existing native rows must be present. Partial
    // or differently furnished cases keep their previous authentic art.
    for q in 0..4 {
        let old = p.cells[(y + q / 2) * p.width + x + q % 2].map(|c| c.classic());
        let expected = if q / 2 == 0 { stock[q % 2] } else { base[q % 2] };
        if !old.is_some_and(|c| c.name == expected && std::ptr::eq(c.palette, palette)) {
            return;
        }
    }
    for q in 0..4 {
        let name = format!("capitol_archive_{role}_{phase}_{q}");
        let cell = p.cells[(y + q / 2) * p.width + x + q % 2].as_mut().unwrap();
        if cell.set_finish(p.art, &name, palette).is_none() {
            p.missing = Some("capitol archive cabinet drawing");
        }
    }
}

fn records(p: &mut Plan<'_>, stacks: &[(usize, usize)], lending: bool, archive: Option<usize>) {
    fixture(p, 0, 1, MANUSCRIPTS);
    fixture(p, 8, 0, PANELS);
    fixture(p, 8, 1, TITLES);
    fixture(p, 10, 1, DRAWERS);
    fixture(p, 12, 0, PANELS);
    row(p, 14, 0, &["cityView2x1A", "cityView2x1B"]);
    fixture(p, 12, 1, if lending { TITLES } else { FILES });
    for (i, &(x, y)) in stacks.iter().enumerate() {
        let stock = if lending {
            TITLES
        } else if y == 4 || x == 14 {
            FILES
        } else {
            BOXES
        };
        let base = if y == 4 { MANUSCRIPTS } else { DRAWERS };
        fixture(p, x, y, stock);
        fixture(p, x, y + 1, base);
        if let Some(role) = archive {
            archive_case(p, x, y, stock, base, role, (i + role) % 4);
        }
    }
}

fn hall(place: &str, p: &mut Plan<'_>) {
    match place {
        "AnglerHouse" => {
            row(p, 2, 0, &["lakeView2x0A", "lakeView2x0B"]);
            fixture(p, 4, 0, PANELS);
            row(p, 6, 0, &["lakeView2x1A", "lakeView2x1B"]);
            fixture(p, 8, 0, PANELS);
            row(p, 10, 0, &["lakeView2x0A", "lakeView2x0B"]);
            row(p, 14, 0, &["lakeView2x1A", "lakeView2x1B"]);
            worktable(p, 5, 5, &["capitalCanoeL", "capitalCanoeR"]);
            row(p, 10, 2, &["canoeRackLeft", "canoeRackRight"]);
            fixture(p, 10, 3, DRAWERS);
            fixture(p, 10, 8, SEATS);
            fixture(p, 14, 4, &["capitalKitsL", "capitalKitsR"]);
            fixture(p, 14, 5, DRAWERS);
        }
        "ArchiveAnnex" => {
            city_wall(p);
            records(
                p,
                &[
                    (2, 4),
                    (6, 4),
                    (12, 4),
                    (14, 4),
                    (12, 6),
                    (14, 6),
                    (6, 8),
                    (14, 8),
                ],
                false,
                Some(0),
            );
        }
        "EastWorkshop" => {
            city_wall(p);
            fixture(p, 0, 1, DRAWERS);
            fixture(p, 8, 1, BOXES);
            fixture(p, 10, 1, DRAWERS);
            fixture(p, 12, 1, BOXES);
            row(p, 10, 2, &["workRailLeft", "workRailRight"]);
            fixture(p, 12, 2, DRAWERS);
            fixture(p, 4, 6, &["capitalKitsL", "capitalKitsR"]);
            worktable(p, 11, 9, &["capitalToolsL", "capitalToolsR"]);
            side_rail(p);
        }
        "WestsideCommunity" => {
            city_wall(p);
            fixture(p, 8, 0, PANELS);
            row(p, 10, 0, &["cityView2x1A", "cityView2x1B"]);
            fixture(p, 12, 0, PANELS);
            fixture(p, 0, 1, BOXES);
            fixture(p, 2, 4, SEATS);
            worktable(p, 11, 3, SOUP);
            worktable(p, 7, 9, &["capitalDishesL", "capitalDishesR"]);
            fixture(p, 14, 4, &["capitalJarsL", "capitalJarsR"]);
            fixture(p, 14, 5, DRAWERS);
        }
        "CapitolArchive" => {
            records(
                p,
                &[
                    (6, 4),
                    (10, 4),
                    (14, 4),
                    (6, 6),
                    (10, 6),
                    (14, 6),
                    (14, 8),
                    (10, 10),
                    (12, 10),
                    (14, 10),
                ],
                false,
                Some(1),
            );
            row(p, 1, 0, &CAPITOL);
            p.classic(0, 0, "displayclock");
            p.classic(5, 0, "lantern");
            row(p, 6, 0, &["cityView2x0A", "cityView2x0B"]);
        }
        "CivicMuseum" => {
            row(p, 1, 0, &CAPITOL);
            p.classic(5, 0, "lantern");
            row(p, 6, 0, &["cityView2x0A", "cityView2x0B"]);
            fixture(p, 8, 0, PANELS);
            row(p, 10, 0, &["cityView2x1A", "cityView2x1B"]);
            fixture(p, 12, 0, PANELS);
            fixture(p, 14, 0, PANELS);
            fixture(p, 12, 1, MANUSCRIPTS);
            fixture(p, 0, 1, DRAWERS);
            // Put the river chart among the artifacts on the east plinth.
            worktable(p, 12, 6, CHART);
        }
        "CommunityHall" | "FreightOffice" => {
            row(p, 3, 2, &CITY);
            row(p, 7, 2, &["cityView2x1A", "cityView2x1B"]);
            if place == "CommunityHall" {
                entrance(p, Finish::Oak);
                worktable(p, 5, 7, SOUP);
                for y in [4, 6] {
                    fixture(p, 12, y, &["capitalCoatsL", "capitalCoatsR"]);
                }
                fixture(p, 12, 5, &["capitalTextilesL", "capitalTextilesR"]);
                fixture(p, 12, 7, DRAWERS);
            } else {
                entrance(p, Finish::Pine);
                fixture(p, 2, 4, &["capitalPostL", "capitalPostR"]);
                fixture(p, 2, 5, FILES);
                fixture(p, 2, 6, BOXES);
                fixture(p, 2, 7, DRAWERS);
                worktable(p, 9, 7, &["capitalScaleL", "capitalScaleR"]);
            }
            fixture(p, 9, 2, PANELS);
            row(p, 11, 2, &["cityView3x1A", "cityView3x1B", "cityView3x1C"]);
        }
        "SouthLandingInn" => {
            entrance(p, Finish::Oak);
            // The lettered register stays on the wall at (2,3). Use one
            // low reception desk in the centre with the bell on its top.
            row(p, 5, 7, &["landingLedger", "landingBell"]);
            row(p, 5, 8, &["landingCaseL", "landingCaseR"]);
            row(p, 3, 2, &RIVER);
            row(p, 7, 2, &["lakeView2x0A", "lakeView2x0B"]);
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
            row(
                p,
                5,
                0,
                &["fieldView3x0A", "fieldView3x0B", "fieldView3x0C"],
            );
            fixture(p, 8, 0, PANELS);
            row(
                p,
                10,
                0,
                &["fieldView3x0A", "fieldView3x0B", "fieldView3x0C"],
            );
            for (x, y) in [(2, 4), (14, 4), (14, 6)] {
                fixture(p, x, y, &["capitalHayL", "capitalHayR"]);
                fixture(p, x, y + 1, &["capitalGateL", "capitalGateR"]);
            }
            worktable(p, 11, 3, &["capitalGroomL", "capitalGroomR"]);
            fixture(p, 10, 8, &["capitalBag"]);
            p.classic(11, 8, "fodder");
            fixture(p, 12, 8, &["capitalHayL", "capitalHayR"]);
            produce(p, 11, 9, &["fairCrateLeft", "fairCrateRight"]);
            p.classic(13, 9, "fodder");
        }
        "FairExhibitionHall" => {
            entrance(p, Finish::Parquet);
            fixture(p, 8, 3, MANUSCRIPTS);
            fixture(p, 10, 3, DRAWERS);
            worktable(p, 3, 5, &["capitalPrizeL", "capitalPrizeR"]);
            fixture(p, 8, 8, FILES);
            fixture(p, 8, 9, DRAWERS);
            row(p, 8, 2, &["woodView2x1A", "woodView2x1B"]);
            row(p, 12, 2, &["woodView2x0A", "woodView2x0B"]);
        }
        "SouthLandingSurvey" => {
            entrance(p, Finish::Pine);
            fixture(p, 8, 2, PANELS);
            p.classic(10, 2, "displayclock");
            fixture(p, 8, 3, MANUSCRIPTS);
            fixture(p, 12, 3, DRAWERS);
            fixture(p, 12, 8, BOXES);
            fixture(p, 12, 9, DRAWERS);
            worktable(p, 11, 5, CHART);
        }
        "SummitExhibitionClub" => {
            row(p, 1, 0, &CAPITOL);
            p.classic(5, 0, "lantern");
            row(p, 6, 0, &["cityView2x0A", "cityView2x0B"]);
            p.classic(12, 0, "lantern");
            fixture(p, 8, 0, PANELS);
            row(p, 10, 0, &["cityView2x1A", "cityView2x1B"]);
            row(p, 13, 0, &["cityView3x1A", "cityView3x1B", "cityView3x1C"]);
            fixture(p, 4, 6, SEATS);
            worktable(p, 11, 3, &["capitalPrizeL", "capitalPrizeR"]);
            fixture(p, 8, 10, &["capitalKitsL", "capitalKitsR"]);
            fixture(p, 8, 11, DRAWERS);
            side_rail(p);
        }
        "WestSeventhBooks" => {
            city_wall(p);
            records(
                p,
                &[(8, 4), (8, 6), (12, 4), (14, 4), (12, 6), (14, 6), (14, 8)],
                true,
                None,
            );
            worktable(p, 5, 9, &["capitalFolioL", "capitalFolioR"]);
            row(p, 5, 1, &["oakShade", "oakShadeJoin"]);
        }
        "WestsideArena" => {
            // Frame the native ARENA sign with plain boarding.
            for x in (0..6).chain(10..16) {
                fixture(p, x, 0, &["capitalBoards"]);
            }
            fixture(p, 0, 1, DRAWERS);
            for x in [3, 7, 11] {
                p.classic(x, 1, "paversShade");
            }
            fixture(p, 0, 10, &["capitalBag"]);
            fixture(p, 0, 11, &["capitalDrawer"]);
            fixture(p, 15, 10, &["capitalBag"]);
            fixture(p, 15, 11, &["capitalDrawer"]);
            fixture(p, 10, 2, SEATS);
            fixture(p, 12, 2, SEATS);
            fixture(p, 4, 6, SEATS);
            fixture(p, 12, 6, SEATS);
            side_rail(p);
            // Keep a small chalk mark between the benches. Carry the
            // paving over the former prize rug, right up to the east rail.
            for y in [8, 9] {
                row(p, 11, y, &["pavers"; 4]);
            }
            row(p, 8, 5, &["capitalRing00", "capitalRing01"]);
            row(p, 8, 6, &["capitalRing10", "capitalRing11"]);
        }
        _ => {}
    }
}

#[cfg(test)]
mod archive_art_tests {
    use super::*;
    use anyhow::Result;
    #[test]
    fn capitol_archives_replace_only_complete_original_case_pairs() -> Result<()> {
        let art = super::super::super::drawings()?;
        for role in 0..2 {
            for phase in 0..4 {
                let original = art.cell("cardFile", 0x1a, "hallPrint").unwrap();
                let mut cells = vec![Some(original); 4];
                let mut p = Plan { width: 2, height: 2, cells: &mut cells, art, openings: vec![0], missing: None, changed: false };
                fixture(&mut p, 0, 0, FILES);
                fixture(&mut p, 0, 1, DRAWERS);
                archive_case(&mut p, 0, 0, FILES, DRAWERS, role, phase);
                assert!(p.missing.is_none());
                for q in 0..4 {
                    let cell = p.cells[q].unwrap();
                    assert_eq!(cell.name, original.name);
                    assert_eq!(cell.block, original.block);
                    assert!(cell.glyphs() == original.glyphs());
                    assert_eq!(cell.classic().name, format!("capitol_archive_{role}_{phase}_{q}"));
                }
                assert_eq!(p.openings, [0]);
                // One different source owner stops the entire drawing pair.
                fixture(&mut p, 0, 0, FILES);
                fixture(&mut p, 0, 1, BOXES);
                archive_case(&mut p, 0, 0, FILES, DRAWERS, role, phase);
                assert_eq!(p.cells[0].unwrap().classic().name, FILES[0]);
                assert_eq!(p.cells[2].unwrap().classic().name, BOXES[0]);
            }
        }
        Ok(())
    }
}
