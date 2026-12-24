//! The two Capitol rooms share walnut casework. The public hall and depot
//! have pale stone floors. The reading room has quieter, staggered boards.

use anyhow::{Context, Result};

use super::{Collection, Interior};

mod markets;

pub(super) fn furnish(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    interior: &mut Option<Interior>,
) -> Result<()> {
    if bank.starts_with("mn_shop_stpaul")
        && let Some(room) = interior
    {
        return markets::furnish(art, map, width, blocks, room);
    }
    let draw = match (map, bank, width, blocks.len()) {
        ("MnStPaulCapitolLibrary", "mn_capitol_library", 8, 48)
            if interior.is_some() && blocks[21] == 0x4a && blocks[41] == 0x4f =>
        {
            library
        }
        ("MnStPaulCapitolHall", "facility", 8, 32)
            if interior.is_some() && blocks[10] == 0x73 && blocks[25] == 0x7a =>
        {
            hall
        }
        ("MnStPaulUnionDepot", "train_station", 16, 192)
            if blocks[85] == 0x40 && blocks[183..185] == [0x66, 0x66] =>
        {
            depot
        }
        _ => return Ok(()),
    };
    let room = interior.get_or_insert_with(|| Interior {
        sheet: None,
        cells: vec![None; blocks.len() * 4],
    });
    for (i, cell) in room.cells.iter_mut().enumerate() {
        let (x, y) = (i % (width * 2), i / (width * 2));
        let block = blocks[y / 2 * width + x / 2];
        let Some(tile) = draw(block, x, y) else {
            continue;
        };
        let palette = match tile {
            "capitolTile" | "oakBoard" | "oakJoin" | "oakShade" | "oakShadeJoin"
            | "indigoExitL" | "indigoExitR" | "depotSeat" | "depotSeatL" | "depotSeatR" => {
                "capitolStone"
            }
            "storeEnd" | "storeClear" | "storeWriting" | "storeChime" | "storeCounter"
            | "capitolFern" => "generalStore",
            "domeView4x0A" | "domeView4x0B" | "domeView4x0C" | "domeView4x0D" => "timberPrint",
            "depotBoardL" | "depotClockL" | "depotClockR" | "depotBoardR" | "depotWingL"
            | "depotEngineL" | "depotEngineR" | "depotWingR" | "depotBrick" | "depotBay"
            | "depotPillar" | "depotLight" | "depotSteps" | "depotCordon" | "depotCases" => "unionDepot",
            _ => "capitolWalnut",
        };
        if let Some(existing) = cell {
            existing
                .set_classic(art, tile, palette)
                .context("St. Paul public room finish")?;
        } else {
            *cell = Some(
                art.classic_cell(tile, block, palette)
                    .context("St. Paul public room drawing")?,
            );
        }
    }
    Ok(())
}

fn library(block: u16, x: usize, y: usize) -> Option<&'static str> {
    let board = match (x % 2, y == 3 || y == 8 && x >= 8) {
        (0, false) => "oakBoard",
        (_, false) => "oakJoin",
        (0, true) => "oakShade",
        (_, true) => "oakShadeJoin",
    };
    Some(match (block, x, y) {
        // Preserve the native panorama and two-cell river chart. The two
        // window interactions each remain on the right sash of a pair.
        (0x44 | 0x45, _, _) | (0x4a, 10, _) => return None,
        (0x42 | 0x43, 0 | 15, _) | (0x42 | 0x43, _, 11) => "shadow",
        (0x42 | 0x43, _, 10) => "capitolBase",
        (0x42 | 0x43, 1 | 14, _) => "libraryPost",
        (0x42, 4 | 10, 0) => "chandelierNW",
        (0x42, 5 | 11, 0) => "chandelierNE",
        (0x42, 4 | 11, 1) => "deskVolumes",
        (0x42, 5 | 10, 1) => "deskBoxes",
        (0x42 | 0x43, _, _) => "libraryRail",
        (0x46, 4, 2) => "libraryRail",
        (0x46, 5, 2) => "deskVolumes",
        (0x47 | 0x48, 6 | 10, 2) => "libraryWindowL",
        (0x47 | 0x48, 7 | 11, 2) => "libraryWindowR",
        // Alternating bound and loose volumes distinguish the lending
        // shelf and keep both halves of every bookcase readable.
        (0x04, 2 | 13, 3) | (0x04, 3 | 9 | 12, 5) | (0x04, 8 | 13, 7) => "fieldJournals",
        (0x04, _, 3 | 5 | 7) => "deskVolumes",
        (0x04, 8 | 13, 2) | (0x04, 2, 4) | (0x04, 9 | 12, 6) => "deskBoxes",
        (0x04, _, _) => "libraryRail",
        // Four solid squares make one writing table. All four approaches
        // use the same floor joints as the adjoining aisles.
        (0x4b, 3, 7) => "readingLamp",
        (0x4c, 4, 7) => "readingBundle",
        (0x4d, 3, 8) => "readingLedgerL",
        (0x4e, 4, 8) => "readingLedgerR",
        (0x4f, 2, 11) => "indigoExitL",
        (0x4f, 3, 11) => "indigoExitR",
        (0x46..=0x4f, _, _) => board,
        _ => return None,
    })
}

fn hall(block: u16, x: usize, y: usize) -> Option<&'static str> {
    Some(match (block, x, y) {
        // The records window wraps around the clerk. The short vertical
        // section at x=5 has pass-through counter collision.
        (0x72, 0, 3) => "storeEnd",
        (0x72, 2, 3) => "capitolFern",
        (0x72, _, 3) => "storeClear",
        (0x73, 4, 3) => "storeWriting",
        (0x73, 5, 3) => "storeChime",
        (0x73, 5, 2) => "storeCounter",
        (0x6e, 5, 1) => "deskBoxes",
        (0x6d, 1, 0) => "chandelierNW",
        (0x6d, 2, 0) => "chandelierNE",
        (0x6f, 6, 0) => "domeView4x0A",
        (0x6f, 7, 0) => "domeView4x0B",
        (0x70, 8, 0) => "domeView4x0C",
        (0x70, 9, 0) => "domeView4x0D",
        (0x71, 10, 0) => "windowSeatNW",
        (0x71, 11, 0) => "windowSeatNE",
        (0x71, 12, 0) => "morningLightNW",
        (0x71, 13, 0) => "morningLightNE",
        (0x6d..=0x71, _, 0) => "capitolTrim",
        (0x75, 9, 2) => "chairPaper",
        (0x75, _, 2 | 4) => "chairCushion",
        (0x77, 11, 5) => "deskBoxes",
        (0x78, _, 5) => "deskVolumes",
        (0x7b, 11, 6) | (0x7c, _, 6) => "capitolTrim",
        (0x76, 15, _) | (0x79, 0, _) => "capitolTrim",
        (0x7a, 2, 7) => "indigoExitL",
        (0x7a, 3, 7) => "indigoExitR",
        (0x6d..=0x7c, _, _) => "capitolTile",
        _ => return None,
    })
}

fn depot(block: u16, x: usize, y: usize) -> Option<&'static str> {
    // Unify the concourse up to the rail. The moving train, boarding gate,
    // garden, post boxes and timetable retain their own art. Only the north
    // edge of each waiting bench stops a step. Keep the aisle below it clear.
    Some(match (block, x, y) {
        // The west mail wing ends in a brick return, with the original
        // solid backing intact. The stair opens between the two lamps.
        (0x0f, 3, 10 | 14) => "depotLight",
        (0x0f, 3, 11..=15) => "depotPillar",
        (0x0f, 1 | 2, 11 | 14) => "depotBay",
        (0x0f, 0..=3, 10..=17) => "depotBrick",
        (0x73, 4, 11) => "depotSteps",
        (0x78, 4, 11) => "depotCordon",
        (0x73 | 0x78, 5, 11) | (0x24 | 0x25, 4..=9, 11) | (0x1c, 4..=11, 12..=15) => "capitolTile",
        (0x76, 14..=17, 14) => "depotCordon",
        (0x77, 12..=13 | 18..=19, 18) => "depotCases",
        (0x76 | 0x77, _, 15 | 19) => "capitolTile",
        // The freestanding station clock occupies the four solid squares
        // behind the long bench. Leave both routes to the conductor clear.
        (0x5f, 14, 12) => "depotBoardL",
        (0x5f, 15, 12) => "depotClockL",
        (0x5f, 16, 12) => "depotClockR",
        (0x5f, 17, 12) => "depotBoardR",
        (0x74 | 0x75, 14..=17, 13) => "capitolTile",
        // Inlaid wings and a locomotive on the approach, below the actors.
        (0x5e, 14, 16) => "depotWingL",
        (0x5e, 15, 16) => "depotEngineL",
        (0x5e, 16, 16) => "depotEngineR",
        (0x5e, 17, 16) => "depotWingR",
        (0x60, 10 | 14 | 18, 14 | 18) => "depotSeatL",
        (0x60, 13 | 17 | 21, 14 | 18) => "depotSeatR",
        (0x60, _, 14 | 18) => "depotSeat",
        (0x5e, _, _) | (0x5f | 0x60, _, 13 | 15 | 17 | 19) => "capitolTile",
        (0x61 | 0x62, 20, _) | (0x63, 23, _) | (0x63, 22, 17) => "capitolTile",
        (0x64, 9, _) | (0x65, 22, _) | (0x66, _, 22) => "capitolTile",
        _ => return None,
    })
}
