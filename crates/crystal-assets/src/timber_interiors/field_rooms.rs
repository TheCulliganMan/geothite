//! Northstar's small, public 2D rooms. Coordinates below are walk squares,
//! including the solid footprints. Preserve each source cell for model views
//! and the block key so a live script change always wins over the drawing.

use anyhow::{Context, Result};

use super::{Collection, Interior};

mod commerce;
mod grand_arenas;
mod farmhouses;
mod homesteads;

const LODGE: &str = "fieldLodge";
const HARBOR: &str = "fieldHarbor";
const BARN: &str = "fieldBarn";

type Finish = (&'static str, &'static str);
type Picture = [&'static str; 4];

const CHART: Picture = [
    "rangerTableA",
    "rangerTableB",
    "rangerTableC",
    "rangerTableD",
];
const RADIO: Picture = [
    "outpostRadioA",
    "outpostRadioB",
    "outpostRadioC",
    "outpostRadioD",
];
const LENS: Picture = ["keeperLensA", "keeperLensB", "keeperLensC", "keeperLensD"];
const CANOE: Picture = ["fieldCanoeA", "fieldCanoeB", "fieldCanoeC", "fieldCanoeD"];
const LAKE: Picture = [
    "fieldSuperiorA",
    "fieldSuperiorB",
    "fieldSuperiorC",
    "fieldSuperiorD",
];
const PINE: Picture = ["fieldPinesA", "fieldPinesB", "fieldPinesC", "fieldPinesD"];
const FIELD: Picture = [
    "fieldPrairieA",
    "fieldPrairieB",
    "fieldPrairieC",
    "fieldPrairieD",
];

pub(super) fn furnish(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    interior: &mut Option<Interior>,
) -> Result<()> {
    if grand_arenas::furnish(art, map, bank, width, blocks, interior)? {
        return Ok(());
    }
    let cols = width * 2;
    let rows = blocks.len() / width * 2;
    let plan: fn(&str, usize, usize, usize, u16) -> Option<Finish> = match (map, bank, cols, rows) {
        ("MnBoundaryWatersSurveyShelter", "mn_echo_shelter", 16, 12)
            if matches!(blocks[14], 0x06 | 0x09) && blocks[44] == 0x2c =>
        {
            shelter
        }
        ("MnR11SplitRockLighthouse", "lighthouse", 12, 10) if blocks[16] == 0x2f => beacon,
        ("MnGrandMaraisLighthouse", "lighthouse", 10, 10) if blocks[12] == 0x46 => beacon,
        ("MnGrandRapidsSurveyDepot", "mn_echo_depot", 24, 20) => depot,
        ("MnGrandMaraisFieldStation", "mn_echo_marais", 10, 8)
        | ("MnRochesterFossilLab", "mn_echo_fossil", 10, 10)
        | ("MnWinonaFieldStation", "mn_echo_survey", 10, 12) => lab,
        (
            "MnItascaGatehouse"
            | "MnTallTaleForestGate"
            | "MnGrandMaraisShoreGate"
            | "MnR19DetroitGate",
            "gate",
            10,
            8,
        ) => commerce::gate,
        ("MnFairDairy", "gate", 10, 8)
        | ("MnFairBarn", "mn_home_traditional_house_fairbarn", 8, 8)
        | ("MnFairGrandstand", "mn_home_traditional_house_fairgrandstand", 12, 14) => {
            commerce::fair
        }
        ("MnNorthShorePieShop", "mn_shore_bakery", 8, 8)
        | ("MnNorthShoreSmokehouse", "mn_home_game_corner_northshoresmokehouse", 10, 8) => {
            commerce::shore
        }
        (_, _, 12, 8)
            if bank.starts_with("mn_shop_")
                && map.ends_with("Mart")
                && !map.starts_with("MnStPaul")
                && !map.starts_with("MnDuluth")
                && interior.is_some()
                && blocks[7] == 0x22
                && blocks[13] == 0x29 =>
        {
            commerce::mart
        }
        (_, _, 10, 8) if bank.starts_with("mn_clinic_") && interior.is_some() => commerce::waiting,
        ("MnGymReviewHall", "elite_four_room", 36, 20) => commerce::review,
        (
            "MnLeagueRoom1" | "MnLeagueRoom2" | "MnLeagueRoom3" | "MnLeagueRoom4",
            "elite_four_room",
            10,
            18,
        ) => commerce::challenge,
        ("MnLeagueHallOfFame", "mn_ely_register", 14, 14) => commerce::register,
        ("MnR01Farmhouse", "mn_echo_farm", 12, 10)
        | ("MnR02Farmhouse", "mn_home_house_r02farmhouse", 10, 10)
            if interior.is_some() =>
        {
            farmhouses::kitchen
        }
        (_, _, _, _) if interior.is_some() && homesteads::fits(map, cols, rows) => homesteads::home,
        _ => return Ok(()),
    };
    let room = interior.get_or_insert_with(|| Interior {
        sheet: None,
        cells: vec![None; blocks.len() * 4],
    });
    for (i, cell) in room.cells.iter_mut().enumerate() {
        let (x, y) = (i % cols, i / cols);
        let block = blocks[y / 2 * width + x / 2];
        let Some((tile, palette)) = plan(map, x, y, cols, block) else {
            continue;
        };
        if let Some(base) = cell {
            base.set_classic(art, tile, palette)
                .with_context(|| format!("finishing {tile} in {map}"))?;
        } else {
            *cell = Some(
                art.classic_cell(tile, block, palette)
                    .with_context(|| format!("placing {tile} in {map}"))?,
            );
        }
    }
    Ok(())
}

fn boards(x: usize, y: usize) -> &'static str {
    if (x + y).is_multiple_of(2) {
        "oakBoard"
    } else {
        "oakJoin"
    }
}

fn base(x: usize) -> &'static str {
    ["fieldDrawersA", "fieldDrawersB"][x % 2]
}

fn exit(x: usize) -> &'static str {
    ["spruceExitL", "spruceExitR"][x % 2]
}

fn weave(x: usize, y: usize) -> &'static str {
    [
        "outpostWeaveA",
        "outpostWeaveB",
        "outpostWeaveC",
        "outpostWeaveD",
        "outpostWeaveW",
        "outpostWeaveX",
        "outpostWeaveY",
        "outpostWeaveZ",
    ][y * 4 + x]
}

fn shelter(_: &str, x: usize, y: usize, _: usize, block: u16) -> Option<Finish> {
    // The medic stands beside the cot. Gear is on the opposite wall, at
    // the supply read. The adjacent latched hatch is a live block change.
    let tile = match (x, y) {
        (0 | 15, _) | (_, 11) if !(8..=9).contains(&x) => "rangerCut",
        (8 | 9, 11) => exit(x),
        (1, _) => "rangerLeft",
        (14, _) => "rangerRight",
        (2 | 3, 0) => ["portageMapA", "portageMapB"][x - 2],
        (4..=7, 0) => PINE[x - 4],
        (8 | 9, 0) => "fieldPanel",
        (10..=13, 0) => CANOE[x - 10],
        // Restoration shuts down the receiver. Keep the unlit pack console
        // without dropping the lodge walls and furnishings on a fresh load.
        (12 | 13, 2 | 3) if block == 0x09 => return None,
        (12 | 13, 2 | 3) => RADIO[(y - 2) * 2 + x - 12],
        (2 | 3, 4 | 5) => CHART[(y - 4) * 2 + x - 2],
        (6..=9, 5 | 6) => weave(x - 6, y - 5),
        (2..=13, 1) => {
            if x.is_multiple_of(2) {
                "oakShade"
            } else {
                "oakShadeJoin"
            }
        }
        (12 | 13, 8 | 9) if block != 0x0b => return None,
        (12, 8) => "rangerPack",
        (13, 8) => "outpostHatch",
        (12 | 13, 9) => base(x),
        (2..=5, 9) => ["rangerCotA", "rangerCotB", "rangerAidA", "rangerAidB"][x - 2],
        (2..=7 | 10..=13, 10) => "rangerSill",
        _ => boards(x, y),
    };
    Some((tile, LODGE))
}

fn beacon(_: &str, x: usize, y: usize, cols: usize, _: u16) -> Option<Finish> {
    let split = cols == 12;
    let window = cols / 2 - 2;
    let tile = match (x, y) {
        (0, _) | (_, 9) if !(4..=5).contains(&x) => "rangerCut",
        (4 | 5, 9) => return Some((["indigoExitL", "indigoExitR"][x - 4], "capitolStone")),
        (4 | 5, 8) => ["keeperStepA", "keeperStepB"][x - 4],
        (_, _) if x == cols - 1 => "rangerCut",
        (_, _) if x == 1 || x == cols - 2 => "keeperColumn",
        (_, 8) => "keeperSill",
        (_, 1) if (window..window + 4).contains(&x) => LAKE[x - window],
        (2 | 3, 1) if split => ["portageMapA", "portageMapB"][x - 2],
        (4 | 5, 0) if !split => ["portageMapA", "portageMapB"][x - 4],
        (_, 0 | 1) => "keeperBlock",
        (_, 4 | 5) if x >= cols - 4 => LENS[(y - 4) * 2 + x + 4 - cols],
        (3, 4 | 5) if split => ["keeperGaugeA", "keeperGaugeB"][y - 4],
        (7, 6 | 7) if !split => ["keeperGaugeA", "keeperGaugeB"][y - 6],
        _ => boards(x, y),
    };
    Some((tile, HARBOR))
}

fn lab(map: &str, x: usize, y: usize, _: usize, _: u16) -> Option<Finish> {
    let winona = map == "MnWinonaFieldStation";
    let shore = map == "MnGrandMaraisFieldStation";
    let fossil = ["workFossilA", "workFossilB", "workFossilC", "workFossilD"];
    let tile = match (x, y) {
        // Keep the starter cases, scripted actors and aquarium in Winona.
        (_, 3..=11) if winona => return None,
        (0 | 1, 0 | 1) if shore => RADIO[y * 2 + x],
        (0 | 1, 0 | 1) if !winona => fossil[y * 2 + x],
        (0 | 1, 0 | 1) => CHART[y * 2 + x],
        (0 | 1, 2) => base(x),
        (2 | 3, 0) => ["portageMapA", "portageMapB"][x - 2],
        (2, 1) | (6 | 9, 1) => return Some(("fieldJournals", "capitolWalnut")),
        (3, 1) | (7 | 8, 1) => return Some(("deskBoxes", "capitolWalnut")),
        (4..=7, 0) => (if shore { LAKE } else { FIELD })[x - 4],
        (8 | 9, 0) => "rangerWall",
        (6, 3) if !shore => return None,
        (6 | 7, 3) if shore => ["portageMapA", "portageMapB"][x - 6],
        (7, 3) => return Some(("readingLedgerR", "capitolWalnut")),
        (8, 3) => return Some(("deskVolumes", "capitolWalnut")),
        (9, 3) => return Some(("readingLamp", "capitolWalnut")),
        (0 | 1 | 8 | 9, 6) if !shore => return Some(("fieldJournals", "capitolWalnut")),
        (0 | 1 | 8 | 9, 7) if !shore => base(x),
        (2 | 3, 7) if shore => exit(x),
        (4 | 5, 9) => exit(x),
        _ if winona => return None,
        _ => boards(x, y),
    };
    Some((tile, if shore { LODGE } else { HARBOR }))
}

fn depot(_: &str, x: usize, y: usize, _: usize, block: u16) -> Option<Finish> {
    let tile = match (x, y) {
        (10..=13, 2) => PINE[x - 10],
        (10..=13, 8 | 9) => weave(x - 10, y - 8),
        (12 | 13, 19) => exit(x),
        (18 | 19, 6) => ["portageMapA", "portageMapB"][x - 18],
        (6 | 7, 8 | 9) => [
            "archiveNoticeA",
            "archiveNoticeB",
            "archiveNoticeC",
            "archiveNoticeD",
        ][(y - 8) * 2 + x - 6],
        (6 | 7 | 16 | 17, 2 | 8 | 12) => ["archiveVolumesA", "archiveVolumesB"][x % 2],
        (6 | 7 | 16 | 17, 3 | 9 | 13) => ["archiveFolioA", "archiveFolioB"][x % 2],
        (6 | 7 | 16 | 17, 4) => "fieldPanel",
        (6 | 7 | 16 | 17, 5) => return Some(("fieldJournals", "capitolWalnut")),
        (16 | 17, 6 | 7) => RADIO[(y - 6) * 2 + x - 16],
        (4..=5 | 8..=9 | 14..=15 | 18..=19, 3) => "rangerWall",
        (4..=19, 2) => "rangerWall",
        (3, 3..=13) | (7, 14..=15) | (9, 16..=17) | (11, 18..=19) => "rangerLeft",
        (20, 3..=13) | (16, 14..=15) | (14, 16..=19) => "rangerRight",
        (4..=6 | 17..=19, 14) | (8 | 15, 16) | (10, 18) => "rangerSill",
        _ if matches!(block, 0x4c | 0x4d) || y < 2 => "rangerCut",
        (_, 3..=18) => boards(x, y),
        _ => "rangerCut",
    };
    Some((tile, LODGE))
}
