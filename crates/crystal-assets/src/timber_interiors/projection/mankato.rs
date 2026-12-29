//! Keep each private sheet's drawing splits with the blocks that moved.
//! Only the finish changes here. The installed room owns every collision.

use anyhow::{Context, Result};

use super::{Collection, Interior};
use crate::timber_interiors::homes;

pub(super) fn project(
    art: &'static Collection,
    map: &str,
    template: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
) -> Result<Option<Interior>> {
    let source = art.rooms.get(template).context("Mankato home sheet")?;
    let sheet = source.sheet_id(template);
    if sheet.strip_suffix("_timber") != Some(bank) {
        return Ok(None);
    }
    // The six-row rooms have a one-block shadow frame on all four sides.
    let inset = if matches!(blocks[0], 0x00 | 0x0a) {
        2
    } else {
        0
    };
    if blocks.len() != width * (4 + inset) {
        return Ok(None);
    }
    let Some(mut room) = homes::relocated(art, source, sheet, width, blocks) else {
        return Ok(None);
    };
    let stride = width * 2;
    for (i, cell) in room.cells.iter_mut().enumerate() {
        let Some(cell) = cell else { continue };
        if let Some(board) = floor(map, cell.name, i % stride, i / stride, stride, inset) {
            cell.set_finish(art, board, cell.palette)
                .context("Mankato floor")?;
        }
    }
    for &(x, y, row) in fixtures(map) {
        let start = y * stride + x;
        let slots = room
            .cells
            .get_mut(start..start + row.len())
            .context("Mankato fixture")?;
        for (slot, tile) in slots.iter_mut().zip(row) {
            let cell = slot.as_mut().context("Mankato furnishing address")?;
            cell.set_finish(art, tile, cell.palette)
                .with_context(|| format!("{map} illustration {tile}"))?;
        }
    }
    Ok(Some(room))
}

// A repeated block can carry a former outside edge or bottom rail into a
// working aisle. Continue the boards there, leaving carpets and windows alone.
fn floor(
    map: &str,
    tile: &str,
    x: usize,
    y: usize,
    stride: usize,
    inset: usize,
) -> Option<&'static str> {
    const BOARDS: [&str; 8] = [
        "pine",
        "ash",
        "oak",
        "joists",
        "herringbone",
        "pavers",
        "galleryWest",
        "galleryEast",
    ];
    if tile != "hallRail" && !BOARDS.iter().any(|&prefix| tile.starts_with(prefix)) {
        return None;
    }
    if y > inset + 7 {
        return None;
    }
    let east = stride - inset - 1;
    let shaded = y == inset + 1 || tile.contains("Shade");
    let joint = (x + y).is_multiple_of(2);
    Some(match (x, y, map) {
        (_, y, _) if y == inset + 7 => match x {
            x if x == inset => "oakWestCorner",
            x if x == east => "oakEastCorner",
            x if x.is_multiple_of(2) => "joistsSW",
            _ => "joistsSE",
        },
        (x, _, _) if x == inset => "oakWest",
        (x, _, _) if x == east => "oakEast",
        (_, _, "MnMankatoCampusHall" | "MnMankatoSeedHouse") => {
            if shaded {
                "paversShade"
            } else {
                "pavers"
            }
        }
        (_, _, "MnMankatoMusicHouse" | "MnMankatoPress" | "MnMankatoStudentHouse") => {
            if shaded {
                "herringboneShade"
            } else {
                "herringbone"
            }
        }
        _ => match (shaded, joint) {
            (true, true) => "oakShadeJoin",
            (true, false) => "oakShade",
            (false, true) => "oakJoin",
            (false, false) => "oakBoard",
        },
    })
}

type Row = (usize, usize, &'static [&'static str]);

const RIVER: &[&str] = &[
    "riverView4x0A",
    "riverView4x0B",
    "riverView4x0C",
    "riverView4x0D",
];
const CITY: &[&str] = &[
    "cityView4x0A",
    "cityView4x0B",
    "cityView4x0C",
    "cityView4x0D",
];

// Rows use movement coordinates. The paired keyboard, loom and press each
// sit on solid furniture. The mats and the space to talk stay uncovered.
fn fixtures(map: &str) -> &'static [Row] {
    match map {
        "MnMankatoStoneHouse" => &[
            (3, 2, RIVER),
            (7, 2, &["lantern", "workRailLeft", "workRailRight"]),
            (6, 3, &["ledger", "mixedBooks"]),
            (6, 6, &["displayrock", "displaymallet"]),
            (6, 7, &["mixedBooks", "ledger"]),
        ],
        "MnMankatoMusicHouse" => &[
            (0, 0, &["portrait", "lantern"]),
            (6, 0, &["displayclock", "paper"]),
            (
                8,
                0,
                &["loftLightLeft", "loftLightRight", "displaymug", "lantern"],
            ),
            (3, 3, &["leftApronnote", "rightApronlamp"]),
            (3, 4, &["keys", "keys"]),
            (6, 4, &["wovenclock3A", "wovenclock3B"]),
            (6, 5, &["wovenclock3C", "wovenclock3D"]),
            (9, 5, &["leftBenchpie", "rightBenchteapot"]),
            (9, 6, &["leftApronmug", "rightApronmug"]),
        ],
        "MnMankatoStudentHouse" => &[
            (2, 0, CITY),
            (0, 2, &["pillow"]),
            (0, 3, &["bedSpread5"]),
            (4, 4, &["leftApronquill", "rightApronbook"]),
            (0, 6, &["displayboots"]),
        ],
        "MnMankatoCampusHall" => &[
            (
                4,
                2,
                &[
                    "chart",
                    "displayrock",
                    "hallchandelierNW",
                    "hallchandelierNE",
                ],
            ),
            (8, 2, &["displaymap", "displayjar"]),
            (4, 6, &["caserockA", "caserockB"]),
            (4, 7, &["caserockC", "caserockD"]),
            (10, 6, &["fossilTray", "displayrock"]),
            (10, 7, &["fieldJournals", "ledger"]),
            (12, 8, &["displayjar", "displaylamp"]),
        ],
        "MnMankatoPress" => &[
            (
                0,
                0,
                &["displayclock", "lantern", "displayquill", "displaysheet"],
            ),
            (8, 0, &["displaygear", "displayletters"]),
            (
                10,
                0,
                &["workRailLeft", "workRailRight", "displaystamp", "lantern"],
            ),
            (7, 3, &["displaygear", "displaybottle"]),
            (7, 4, &["press", "press"]),
            (13, 2, &["cardFile"]),
            (13, 4, &["displaystack"]),
            (13, 6, &["displayletters"]),
        ],
        "MnMankatoBakery" => &[
            (11, 2, &["displaybread", "displaywheat", "displaymug"]),
            (
                2,
                6,
                &["flourBin", "displaywheat", "displaybread", "displaypie"],
            ),
            (
                2,
                7,
                &["storeBread", "storeRolls", "storePreserves", "storeBell"],
            ),
            (9, 7, &["leftBenchpie", "rightBenchteapot"]),
            (9, 8, &["leftApronmug", "rightApronmug"]),
        ],
        "MnMankatoRiverHouse" => &[
            (3, 2, RIVER),
            (7, 2, &["displayreel", "nets", "displayrillbow"]),
            (4, 3, &["ledger", "mixedBooks"]),
            (5, 7, &["leftBenchrillbow", "rightBenchreel"]),
        ],
        "MnMankatoWeaverHouse" => &[
            (
                0,
                0,
                &["displaycloth", "lantern", "displaythread", "portrait"],
            ),
            (
                8,
                0,
                &["displayloom", "displaypaint", "displaycloth", "lantern"],
            ),
            (3, 2, &["spools", "displaythread"]),
            (0, 4, &["pillow"]),
            (0, 5, &["bedSpread3"]),
            (9, 3, &["loom", "spools"]),
            (9, 4, &["leftApronloom", "rightAproncloth"]),
        ],
        "MnMankatoSeedHouse" => &[
            (2, 0, &["displaysprouts"]),
            (7, 0, &["displayspade"]),
            (0, 2, &["potdaisy"]),
            (0, 3, &["displaysprouts"]),
            (0, 4, &["gardenTools"]),
            (0, 5, &["peaBox"]),
            (6, 4, &["potleaf", "potiris"]),
            (6, 5, &["displaysprouts", "potdaisy"]),
        ],
        "MnMankatoBoatHouse" => &[
            (
                0,
                0,
                &["displayboat", "lantern", "displaypaddle", "displaymallet"],
            ),
            (4, 0, RIVER),
            (
                8,
                0,
                &[
                    "canoeRackLeft",
                    "canoeRackRight",
                    "workRailLeft",
                    "workRailRight",
                ],
            ),
            (11, 2, &["nets"]),
            (11, 4, &["displayreel"]),
            (11, 6, &["displayboots"]),
        ],
        _ => &[],
    }
}
