//! Farm kitchens are drawn by walk square. The source blocks include pieces
//! of other rugs and wall posts, so finish the entire floor in one material.

use super::{Finish, Picture};

const BOARDS: [&str; 6] = [
    "farmPlank0", "farmPlank1", "farmPlank2", "farmPlank3", "farmPlank4", "farmPlank5",
];
const BED: [&str; 3] = ["farmBedA", "farmBedB", "farmBedC"];
const DINING: [[&str; 4]; 4] = [
    ["farmDiningA", "farmDiningB", "farmDiningC", "farmDiningD"],
    ["farmDiningE", "farmDiningF", "farmDiningG", "farmDiningH"],
    ["farmDiningI", "farmDiningJ", "farmDiningK", "farmDiningL"],
    ["farmDiningM", "farmDiningN", "farmDiningO", "farmDiningP"],
];
const RUNNER: [&str; 6] = [
    "farmRunnerA", "farmRunnerB", "farmRunnerC", "farmRunnerD", "farmRunnerE", "farmRunnerF",
];
const SEEDS: Picture = ["farmSeedsA", "farmSeedsB", "farmSeedsC", "farmSeedsD"];
const SUN_ON_OAK: [&str; 6] = [
    "farmLightA", "farmLightB", "farmLightC", "farmLightD", "farmLightE", "farmLightF",
];
const SUN_ON_STONE: [&str; 6] = [
    "farmWarmA", "farmWarmB", "farmWarmC", "farmWarmD", "farmWarmE", "farmWarmF",
];

pub(super) fn kitchen(map: &str, x: usize, y: usize, cols: usize, _: u16) -> Option<Finish> {
    let nelson = map == "MnR01Farmhouse";
    let hearth_end = if nelson { 2 } else { 3 };
    let tile = match (x, y) {
        // Both households have a working map, two windows and a radio.
        (0 | 1, 0) => ["farmSinkA", "farmSinkB"][x],
        (5, 0) => "farmWallMap",
        (10 | 11, 0) => ["farmRestA", "farmRestB"][x - 10],
        (8 | 9, 0) if !nelson => ["farmBasketsA", "farmBasketsB"][x - 8],
        (_, 0) if x == 2 || x == 3 || x >= cols - 4 => ["farmWindowA", "farmWindowB"][x % 2],
        (_, 0) => "farmPine",
        (_, 1) if x == cols - 1 => "farmRadio",
        (0, 1) => "farmTrimTopL",

        // The stone under the sink and beside the stove is still walking space.
        (0, 2..=4) => ["farmStoveA", "farmStoveB", "farmStoveC"][y - 2],
        (2 | 3, 1..=3) if !nelson => SUN_ON_STONE[(y - 1) * 2 + x - 2],
        (8 | 9, 1..=3) if nelson => SUN_ON_OAK[(y - 1) * 2 + x - 8],
        (_, 1..=4) if x <= hearth_end => {
            let row = match y {
                1 => ["farmHearthTop", "farmHearthTopEnd"],
                4 => ["farmHearthFoot", "farmHearthFootEnd"],
                _ => ["farmHearth", "farmHearthEnd"],
            };
            row[usize::from(x == hearth_end)]
        }
        (_, 1) => "farmTrimTop",

        // Only the middle four squares of the braided rug are solid.
        (4..=7, 4..=7) if nelson => DINING[y - 4][x - 4],
        (0, 5 | 6) if nelson => ["farmLogsA", "farmLogsB"][y - 5],
        (0, 7) if nelson => "farmBucket",
        (11, 2..=4) => ["farmHutchA", "farmHutchB", "farmHutchC"][y - 2],
        (11, 5) => "farmLamp",
        (11, 6..=8) => BED[y - 6],
        (0, 9) if nelson => "farmBeamLFoot",
        (11, 9) => "farmBeamRFoot",
        (0, _) if nelson => "farmBeamL",

        // Lind's bed ends where the side walls open up. Keep the lower
        // workroom clear and tuck the stool inside the bean bench footprint.
        (9, 2..=4) if !nelson => BED[y - 2],
        (7 | 8, 2..=4) if !nelson => RUNNER[(y - 2) * 2 + x - 7],
        (3 | 4, 5 | 6) if !nelson => SEEDS[(y - 5) * 2 + x - 3],
        (0, 9) => "farmTrimBottomL",
        (9, 9) if !nelson => "farmTrimBottomR",
        (4 | 5, 9) => ["farmDoorA", "farmDoorB"][x - 4],
        (_, 9) => "farmTrimBottom",
        (0, _) => "farmTrimL",
        (9, _) if !nelson => "farmTrimR",
        _ => BOARDS[(x + 2 * y) % BOARDS.len()],
    };
    Some((tile, if nelson { "nelsonOak" } else { "lindOak" }))
}
