//! Match the 3D model to the resolved illustration. A number of homes
//! share one collision bank or borrow another family's furniture blocks.
use crystal_assets::timber_interiors::{Cell, Interior};
use crystal_render_api::timber::residence::Fitting;
use crystal_render_api::{household, timber};

#[derive(Clone, Copy)]
pub(super) struct Plan<'a> {
    map: &'a str,
    shared: bool,
}

impl<'a> Plan<'a> {
    // Called only after resolve() matched the source dimensions and blocks.
    pub(super) fn for_room(
        map: &'a str,
        bank: &str,
        size: [usize; 2],
        room: &Interior,
    ) -> Option<Self> {
        household::find(map, size)?;
        let shared = match map {
            "MnDuluthWeaverHome"
            | "MnDuluthPrintFlat"
            | "MnDuluthOrchardHouse"
            | "MnDuluthLakeviewFlat"
            | "MnDuluthPilotHouse"
            | "MnDuluthBicycleHouse"
            | "MnDuluthClockmakerHome"
            | "MnDuluthRailFlat"
            | "MnDuluthMusicHouse"
            | "MnDuluthGlassHouse"
            | "MnStCloudCutterHome"
            | "MnStCloudBridgeHouse"
            | "MnStCloudDepotDuplex"
            | "MnStCloudStudentFlat"
                if bank == "house" && room.sheet.is_none() =>
            {
                true
            }
            "MnWinonaNetHouse"
            | "MnWinonaQuiltHouse"
            | "MnWinonaBirdHouse"
            | "MnMankatoMusicHouse"
            | "MnMankatoStoneHouse"
            | "MnMankatoStudentHouse"
            | "MnMankatoRiverHouse"
            | "MnMankatoWeaverHouse"
            | "MnGrandMaraisArtistHouse"
                if bank.starts_with("mn_home_") && room.sheet.is_some() =>
            {
                false
            }
            _ => return None,
        };
        Some(Self { map, shared })
    }

    pub(super) fn fixture(
        self,
        [x, y]: [usize; 2],
        cell: Cell,
        collision: Option<&str>,
    ) -> Option<u16> {
        let classic = cell.classic().name;
        // The hv_ finish is a palette / grain variant, not a new object.
        let name = classic
            .strip_prefix("hv_")
            .and_then(|s| s.split_once('_'))
            .map_or(classic, |(subject, _)| subject);
        let name = match (self.map, x, y, name) {
            ("MnWinonaNetHouse", 0, 0, _) => "displayboat",
            ("MnWinonaNetHouse", 1, 0, _) => "chart",
            ("MnWinonaNetHouse", 11, 6, _) => "displayreel",
            ("MnWinonaNetHouse", 8, 1, _) => "displaylog",
            ("MnWinonaQuiltHouse", 7, 0, _) => "displaymitten",
            ("MnDuluthWeaverHome", 0, 0, _) => "portrait",
            ("MnDuluthWeaverHome", 1, 1, _) => "displayjar",
            ("MnDuluthClockmakerHome", 3, 1, _) => "walnutDrawers",
            ("MnDuluthClockmakerHome", 0, 4, _) => "displaymallet",
            ("MnDuluthBicycleHouse", 8, 0, _) => "chart",
            ("MnDuluthBicycleHouse", 10, 4, _) => "displayboots",
            ("MnDuluthBicycleHouse", 11, 4, _) => "displaymallet",
            ("MnDuluthBicycleHouse", 11, 5, _) => "walnutDrawers",
            ("MnMankatoMusicHouse", 8, 0, _) => "displaysheet",
            ("MnMankatoMusicHouse", 9, 0, _) => "portrait",
            ("MnStCloudStudentFlat", 6, 0, _) => "displaybook",
            ("MnStCloudStudentFlat", 6, 2, _) => "sideboard",
            ("MnStCloudStudentFlat", 6, 1, _) => "books",
            (_, _, 0, "mplsSash") if x % 2 == 0 => "cityView2x0A",
            (_, _, 0, "mplsSash") => "cityView2x0B",
            ("MnDuluthBicycleHouse", 2..=5, 0, _) => [
                "liftView4x0A",
                "liftView4x0B",
                "liftView4x0C",
                "liftView4x0D",
            ][x - 2],
            ("MnDuluthBicycleHouse", 6, 0, _) => "lakeView2x1A",
            ("MnDuluthBicycleHouse", 7, 0, _) => "lakeView2x1B",
            ("MnDuluthOrchardHouse", 6..=9, 0, _) => lake_window(x - 6),
            ("MnDuluthRailFlat", 2..=5, 0, _) => lake_window(x - 2),
            ("MnDuluthWeaverHome", 3..=6, 0, _) => lake_window(x - 3),
            _ => alias(name),
        };
        let floor = if self.shared {
            match self.map {
                "MnDuluthClockmakerHome" | "MnDuluthLakeviewFlat" => "herringbone",
                "MnDuluthRailFlat" | "MnDuluthOrchardHouse" | "MnDuluthWeaverHome" => "ash",
                _ => "oakBoard",
            }
        } else {
            name
        };
        if matches!(
            collision,
            Some("FLOOR" | "WARP_CARPET_DOWN" | "WARP_CARPET_UP" | "DOOR" | "LADDER" | "STAIRCASE")
        ) {
            // Reused border tiles from a donor room must not leave short
            // fragments of brass inlay in the middle of an aisle.
            if !name.contains("Exit")
                && matches!(
                    self.map,
                    "MnWinonaNetHouse"
                        | "MnWinonaQuiltHouse"
                        | "MnWinonaBirdHouse"
                        | "MnGrandMaraisArtistHouse"
                )
            {
                return timber::room_drawing("oakBoard", Some("FLOOR"));
            }
            let tag = timber::room_drawing(name, collision);
            if self.shared
                && tag.and_then(timber::binding).is_none()
                && tag.and_then(timber::flooring).is_none()
            {
                return timber::room_drawing(floor, Some("FLOOR"));
            }
            return tag;
        }
        if self.shared {
            let section = match name {
                "kitchenNW" => Some((0, 0)),
                "kitchenNE" => Some((1, 0)),
                "kitchenSW" | "kitchenRackSW" => Some((0, 1)),
                "kitchenSE" | "kitchenRackSE" => Some((1, 1)),
                _ => None,
            };
            if let Some((col, row)) = section {
                return Fitting::Galley.tag(col, row);
            }
        }
        if let Some(tag) = self.fitted(x, y) {
            return Some(tag);
        }
        // Missing 3D subjects use the original supported drawing. A shared
        // house has no donor, so never expose its unpainted interior blocks.
        timber::room_drawing(name, collision)
            .or_else(|| timber::room_drawing(cell.name, collision))
            .or_else(|| {
                self.shared
                    .then(|| timber::furniture(if y == 0 { "lantern" } else { "sideboard" }))
                    .flatten()
            })
    }

    fn fitted(self, x: usize, y: usize) -> Option<u16> {
        use Fitting::{Bed, Bicycle, Clock, Duet, Easel, Loom, Net, Piano, Quilt, Railway};
        let plots: &[(Fitting, usize, usize)] = match self.map {
            "MnDuluthClockmakerHome" => &[(Clock, 0, 0), (Fitting::Repairs, 2, 4)],
            "MnDuluthWeaverHome" => &[(Loom, 0, 2), (Bed, 8, 2)],
            "MnDuluthRailFlat" => &[(Railway, 0, 4), (Bed, 6, 2)],
            "MnDuluthBicycleHouse" => &[(Bicycle, 6, 4), (Bed, 10, 2)],
            "MnDuluthMusicHouse" => &[(Duet, 8, 2), (Bed, 0, 2)],
            "MnDuluthPilotHouse"
            | "MnDuluthOrchardHouse"
            | "MnDuluthGlassHouse"
            | "MnStCloudCutterHome" => &[(Bed, 0, 2)],
            "MnStCloudBridgeHouse" => &[(Bed, 8, 2)],
            "MnMankatoMusicHouse" => &[(Piano, 3, 3)],
            "MnWinonaNetHouse" => &[(Net, 1, 3)],
            "MnWinonaQuiltHouse" => &[(Quilt, 9, 3)],
            "MnGrandMaraisArtistHouse" => &[(Easel, 1, 3)],
            _ => return None,
        };
        plots
            .iter()
            .find_map(|&(piece, a, b)| piece.tag(x.checked_sub(a)?, y.checked_sub(b)?))
    }
}

fn lake_window(column: usize) -> &'static str {
    [
        "liftView4x1A",
        "liftView4x1B",
        "liftView4x1C",
        "liftView4x1D",
    ][column]
}

fn alias(name: &str) -> &str {
    match name {
        "lakePaneA" | "mplsArchLeft" | "dlLiftC" => "liftView2x0A",
        "lakePaneB" | "mplsArchRight" | "dlLiftD" => "liftView2x0B",
        "dlLiftA" => "lakeView2x1A",
        "dlLiftB" => "lakeView2x1B",
        "dlLiftE" => "lakeView2x0A",
        "dlLiftF" => "lakeView2x0B",
        "shoreBayA" | "shoreGlassA" => "liftView4x0A",
        "shoreBayB" | "shoreGlassB" => "liftView4x0B",
        "shoreBayC" | "shoreGlassC" => "liftView4x0C",
        "shoreBayD" | "shoreGlassD" => "liftView4x0D",
        "cloudBridgeWest" => "riverView4x0A",
        "cloudBridgePier" => "riverView4x0B",
        "cloudBridgeSpan" => "riverView4x0C",
        "cloudBridgeEast" => "riverView4x0D",
        "lakeRangeA" | "mplsKettleLeft" => "kitchenNW",
        "lakeRangeB" | "mplsKettleRight" => "kitchenNE",
        "lakeRangeC" => "kitchenSW",
        "lakeRangeD" => "kitchenSE",
        "dlSupperA" | "lakeToastA" => "leftBenchbread",
        "dlSupperB" | "lakeToastB" => "rightBenchteapot",
        "dlSupperC" | "lakeToastC" => "leftApronmug",
        "dlSupperD" | "lakeToastD" => "rightApronfruit",
        "lakeFabricA" | "mplsShears" => "spools",
        "lakeFabricB" => "displaycloth",
        "capitalTextilesL" => "displaythread",
        "capitalTextilesR" => "sideboard",
        "lakeDrapeWest" | "mplsPier" | "lakePanel" | "workRailLeft" | "timber" => "lantern",
        "lakeDrapeEast" | "cloudShiftCard" => "calendar",
        "lakeCup" | "capitalDishesR" => "displaycup",
        "lakeLeafA" | "lakeBasilB" => "displayleaf",
        "lakeLeafB" | "lakeBasilA" => "displaysprouts",
        "lakeLeafC" | "lakeBasilD" => "potleaf",
        "lakeLeafD" | "lakeBasilC" => "potdaisy",
        "readingLedgerL" | "capitalLogL" | "capitalSchedule" => "ledger",
        "readingLedgerR" | "fieldJournals" | "capitalBinders" => "mixedBooks",
        "readingLamp" => "displaylamp",
        "dlGaugesA" | "railClockLeft" => "displayclock",
        "railClockRight" => "lantern",
        "dlLockerA" | "mplsLocker" | "lakeCloset" => "travelChest",
        "capitalJarsL" | "capitalDishesL" => "displayjar",
        "capitalJarsR" => "pickles",
        "capitalDrawersL" | "capitalDrawersR" => "walnutDrawers",
        "mplsPrint" | "mplsEasel" => "displaycanvas",
        "mplsNote" => "displaysheet",
        "mplsAmp" | "shoreBassA" => "receiver",
        "capitalToolsL" | "planes" => "toolsTable",
        "capitalToolsR" | "dlGaugesB" | "mplsBike" => "displaygear",
        "dlChartA" | "workFossilA" | "shoreProofA" => "leftBenchmap",
        "dlChartB" | "workFossilB" | "shoreProofB" => "rightBenchglass",
        "dlChartC" | "workFossilC" | "shoreProofC" => "leftApronquill",
        "dlChartD" | "workFossilD" | "shoreProofD" => "rightApronbook",
        "cloudViseNW" | "shoreCutA" | "dlSkiffA" => "leftBenchmallet",
        "cloudViseNE" | "shoreCutB" => "rightBenchrock",
        "dlSkiffB" => "rightBenchboat",
        "cloudViseSW" | "shoreCutC" | "dlSkiffC" => "leftApronglass",
        "cloudViseSE" | "shoreCutD" | "dlSkiffD" => "rightApronbox",
        "workPaintA" => "leftBenchpaint",
        "workPaintB" => "rightBenchbrushes",
        "workPaintC" => "leftAproncanvas",
        "workPaintD" => "rightApronjar",
        _ => name,
    }
}
