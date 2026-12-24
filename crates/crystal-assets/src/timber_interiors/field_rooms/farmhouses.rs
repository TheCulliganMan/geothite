//! Farm kitchens are drawn by walk square. The source blocks include pieces
//! of other rugs and wall posts, so finish the entire floor in one material.

use super::{Finish, Picture};

const BOARDS: [&str; 6] = [
    "farmPlank0", "farmPlank1", "farmPlank2", "farmPlank3", "farmPlank4", "farmPlank5",
];
const QUILT: [&str; 8] = [
    "farmLoomA", "farmLoomB", "farmLoomC", "farmLoomD",
    "farmLoomE", "farmLoomF", "farmLoomG", "farmLoomH",
];
const HARVEST: [&str; 8] = [
    "farmLoomA", "farmHarvestB", "farmHarvestC", "farmLoomD",
    "farmLoomE", "farmHarvestF", "farmHarvestG", "farmLoomH",
];
const BAKE: Picture = ["farmBakeA", "farmBakeB", "farmBakeC", "farmBakeD"];
const SEEDS: Picture = ["farmSeedsA", "farmSeedsB", "farmSeedsC", "farmSeedsD"];

pub(super) fn kitchen(map: &str, x: usize, y: usize, cols: usize, _: u16) -> Option<Finish> {
    let nelson = map == "MnR01Farmhouse";
    let last = cols - 1;
    let tile = match (x, y) {
        // The calendar and map stay together, between the two window reads.
        (0 | 1, 0) if !nelson => ["farmDishesA", "farmDishesB"][x],
        (4 | 5, 0) => ["farmNoticeA", "farmNoticeB"][x - 4],
        (_, 0) if x < 2 || x >= cols - 2 => ["farmCabinetA", "farmCabinetB"][x % 2],
        (_, 0) if x < 4 || x >= cols - 4 => ["farmWindowA", "farmWindowB"][x % 2],
        (_, 0) => ["farmRailA", "farmRailB"][x - 6],
        (0, 1) => "farmTrimTopL",
        (_, 1) if x == last => "farmRadio",
        (_, 1) => "farmTrimTop",
        (0, 2..=4) => ["farmStoveA", "farmStoveB", "farmStoveC"][y - 2],
        (_, 2..=4) if x == last => ["farmHutchA", "farmHutchB", "farmHutchC"][y - 2],

        // Only Nelson's side walls are solid all the way to the front.
        (0, 5 | 6) if nelson => ["farmLogsA", "farmLogsB"][y - 5],
        (11, 6..=8) => ["farmBedA", "farmBedB", "farmBedC"][y - 6],
        (0, 9) if nelson => "farmBeamLFoot",
        (11, 9) => "farmBeamRFoot",
        (0, _) if nelson => "farmBeamL",
        (11, _) => "farmBeamR",
        (0, 9) => "farmTrimBottomL",
        (9, 9) if !nelson => "farmTrimBottomR",
        (4 | 5, 9) => ["farmDoorA", "farmDoorB"][x - 4],
        (_, 9) => "farmTrimBottom",
        (0, _) => "farmTrimL",
        (9, _) if !nelson => "farmTrimR",

        (4..=7, 2 | 3) if nelson => QUILT[(y - 2) * 4 + x - 4],
        (3..=6, 2 | 3) if !nelson => HARVEST[(y - 2) * 4 + x - 3],
        (5 | 6, 5 | 6) if nelson => BAKE[(y - 5) * 2 + x - 5],
        (3 | 4, 5 | 6) if !nelson => SEEDS[(y - 5) * 2 + x - 3],
        _ => BOARDS[(x + 2 * y) % BOARDS.len()],
    };
    Some((tile, if nelson { "nelsonOak" } else { "lindOak" }))
}
