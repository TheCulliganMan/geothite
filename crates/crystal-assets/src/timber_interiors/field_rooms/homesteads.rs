//! Use the north elevation for views. Leave interactive charts and radios
//! on their actual tiles, and finish solid side runs as edge-on posts.

use super::{BARN, CANOE, CHART, FIELD, Finish, LAKE, LODGE, PINE, base, boards};

pub(super) fn fits(map: &str, cols: usize, rows: usize) -> bool {
    matches!(
        (map, cols, rows),
        ("MnBemidjiHeritageHouse", 16, 12)
            | (
                "MnBemidjiNorthHouse" | "MnBemidjiShelfHouse" | "MnBrainerdOutfitter",
                12,
                8
            )
            | ("MnR12RangerHut" | "MnR01Farmhouse", 12, 10)
            | ("MnR02Farmhouse", 10, 10)
            | (
                "MnR02ToolShed"
                    | "MnBoundaryRootBeerCabin"
                    | "MnDetroitLakesCanoeCabin"
                    | "MnDetroitLakesRangerCabin"
                    | "MnR17RangerHut"
                    | "MnR15LakeCabin"
                    | "MnLeechLakeFisherHouse"
                    | "MnRainyRiverWarmingHut"
                    | "MnR06NeedleCabin"
                    | "MnRochesterClerkHouse"
                    | "MnRochesterPatientHouse",
                10,
                8
            )
            | (
                "MnGrandMaraisArtistHouse"
                    | "MnGrandMaraisFisherHouse"
                    | "MnDriftlessFishingGuruHouse"
                    | "MnPineCountryFishingGuruHouse"
                    | "MnRiverValleyFishingGuruHouse",
                8,
                8
            )
    )
}

pub(super) fn home(map: &str, x: usize, y: usize, cols: usize, _: u16) -> Option<Finish> {
    let trout = ["workTroutA", "workTroutB", "workTroutC", "workTroutD"];
    let bread = ["workBreadA", "workBreadB", "workBreadC", "workBreadD"];
    let paint = ["workPaintA", "workPaintB", "workPaintC", "workPaintD"];
    let tile = match (map, x, y) {
        ("MnR01Farmhouse", 5 | 6, 5 | 6) => bread[(y - 5) * 2 + x - 5],
        ("MnR02Farmhouse", 3 | 4, 5 | 6) => bread[(y - 5) * 2 + x - 3],
        ("MnR01Farmhouse" | "MnR02Farmhouse", 0 | 1, 0) => "rangerWall",
        ("MnR01Farmhouse", 0, 2..=9) | ("MnR02Farmhouse", 0, 2..=4) => "rangerLeft",
        ("MnR01Farmhouse", 11, 2..=9) | ("MnR02Farmhouse", 9, 2..=4) => "rangerRight",
        ("MnR01Farmhouse", 7..=10, 0) => FIELD[x - 7],
        ("MnR02ToolShed", 0 | 1, 2) => return Some(("gardenTools", "capitolWalnut")),
        ("MnR02ToolShed", 0 | 1, 3) => base(x),
        ("MnR02ToolShed", 0 | 1, 4..=7) => {
            if x == 0 {
                "rangerCut"
            } else {
                "rangerLeft"
            }
        }
        ("MnR02ToolShed", 8 | 9, 2..=5) => {
            if x == 9 {
                "rangerCut"
            } else {
                "rangerRight"
            }
        }
        ("MnR02ToolShed", 8 | 9, 6) => ["fairStrawA", "fairStrawB"][x - 8],
        ("MnR02ToolShed", 8 | 9, 7) => base(x),
        ("MnR02ToolShed", 0..=3 | 6..=9, 0) => "rangerWall",
        ("MnR12RangerHut", 2 | 3, 2) => ["portageMapA", "portageMapB"][x - 2],
        ("MnR12RangerHut", 2 | 3, 3) => return Some(("fieldJournals", "capitolWalnut")),
        ("MnR12RangerHut", 8, 2 | 3) => ["rangerStoveA", "rangerStoveB"][y - 2],
        ("MnR12RangerHut", 3 | 4, 4) => "rangerCounter",
        ("MnR12RangerHut", 8 | 9, 6) => "rangerWall",
        ("MnR12RangerHut", 5..=8, 0) => PINE[x - 5],
        ("MnR17RangerHut", 9, 2 | 3) | ("MnRainyRiverWarmingHut", 9, 4 | 5) => {
            ["rangerStoveA", "rangerStoveB"][y % 2]
        }
        ("MnR17RangerHut" | "MnRainyRiverWarmingHut", 2, 2 | 3) => "rangerReturn",
        ("MnR17RangerHut" | "MnRainyRiverWarmingHut", 4..=7, 0) => PINE[x - 4],
        ("MnR17RangerHut" | "MnRainyRiverWarmingHut", 0 | 1 | 8 | 9, 0) => "rangerWall",
        ("MnBoundaryRootBeerCabin", 4, 3 | 4) => "rangerReturn",
        ("MnBoundaryRootBeerCabin", 1 | 2, 3) => "rangerCounter",
        ("MnDetroitLakesCanoeCabin", 2..=5, 0) => CANOE[x - 2],
        ("MnDetroitLakesRangerCabin", 2..=5, 0) => PINE[x - 2],
        ("MnDetroitLakesCanoeCabin" | "MnDetroitLakesRangerCabin", 0 | 1 | 8 | 9, 1) => base(x),
        ("MnLeechLakeFisherHouse" | "MnR15LakeCabin", 1 | 2, 3 | 4) => CHART[(y - 3) * 2 + x - 1],
        ("MnGrandMaraisArtistHouse", 1 | 2, 3 | 4) => paint[(y - 3) * 2 + x - 1],
        ("MnGrandMaraisFisherHouse", 1 | 2, 3 | 4) => trout[(y - 3) * 2 + x - 1],
        ("MnDriftlessFishingGuruHouse", 3 | 4, 3 | 4) => trout[(y - 3) * 2 + x - 3],
        ("MnDriftlessFishingGuruHouse" | "MnPineCountryFishingGuruHouse", 2..=5, 0) => LAKE[x - 2],
        ("MnRiverValleyFishingGuruHouse", 0..=3, 0) => LAKE[x],
        ("MnBrainerdOutfitter", 5 | 6, 3 | 4) => CHART[(y - 3) * 2 + x - 5],
        ("MnBrainerdOutfitter", 2..=5, 6) | ("MnBrainerdOutfitter", 8..=9, 6) => "rangerSill",
        ("MnBemidjiHeritageHouse", 5 | 6, 7 | 8) => CHART[(y - 7) * 2 + x - 5],
        ("MnBemidjiHeritageHouse", 2..=5 | 10..=13, 2) => "rangerWall",
        ("MnBemidjiHeritageHouse", 6..=9, 0) => PINE[x - 6],
        ("MnBemidjiShelfHouse" | "MnBemidjiNorthHouse", 4..=7, 0) => PINE[x - 4],
        (
            "MnR06NeedleCabin"
            | "MnRochesterClerkHouse"
            | "MnRochesterPatientHouse"
            | "MnBoundaryRootBeerCabin"
            | "MnLeechLakeFisherHouse",
            2..=5,
            0,
        ) => PINE[x - 2],
        ("MnR02ToolShed", 2..=7, 2..=6) => boards(x, y),
        (_, 0 | 1, 0) if cols == 10 => "rangerWall",
        (_, 8 | 9, 0) if cols == 10 && map != "MnR02Farmhouse" => "rangerWall",
        _ => return None,
    };
    Some((tile, if map == "MnR02ToolShed" { BARN } else { LODGE }))
}
