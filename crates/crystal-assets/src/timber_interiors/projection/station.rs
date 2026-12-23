//! Brainerd's lake survey office. The original lab, Echoes and Wilds all
//! have the same public aisles, but split the fixtures at different addresses.

use anyhow::{Context, Result};

use super::{Collection, Interior};

const LAB: [[u16; 8]; 6] = [
    [0, 5, 9, 9, 5, 9, 5, 0],
    [0, 1, 1, 1, 1, 1, 8, 0],
    [0, 0x14, 1, 1, 1, 1, 1, 0],
    [0, 1, 1, 1, 1, 1, 1, 0],
    [0, 6, 7, 1, 1, 1, 0x14, 0],
    [0, 0, 0, 0, 2, 0, 0, 0],
];

const ECHOES: [[u16; 8]; 6] = [
    [0, 0x40, 0x41, 0x41, 0x42, 0x41, 0x43, 0],
    LAB[1],
    [0, 0x14, 1, 0x44, 0x45, 1, 1, 0],
    [0, 1, 1, 0x46, 0x47, 1, 1, 0],
    [0, 0x48, 0x49, 1, 1, 1, 0x14, 0],
    LAB[5],
];

const WILDS: [[u16; 8]; 6] = [
    [0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4c, 0x4f, 0x50],
    [0x50, 0x51, 0x51, 0x51, 0x51, 0x51, 0x08, 0x4a],
    [0x4a, 0x14, 0x51, 0x52, 0x53, 0x51, 0x51, 0x50],
    [0x50, 0x51, 0x51, 0x54, 0x55, 0x51, 0x51, 0x4a],
    [0x4a, 0x56, 0x57, 0x51, 0x51, 0x51, 0x14, 0x50],
    [0x50, 0x4a, 0x50, 0x4a, 0x58, 0x4a, 0x50, 0x4a],
];

pub(super) fn project(
    art: &'static Collection,
    tileset: &str,
    width: usize,
    blocks: &[u16],
) -> Result<Option<Interior>> {
    let fits = match tileset {
        "lab" => blocks == LAB.as_flattened(),
        "mn_echo_ranger" => blocks == WILDS.as_flattened() || blocks == ECHOES.as_flattened(),
        _ => false,
    };
    if width != 8 || !fits {
        return Ok(None);
    }
    let mut cells = Vec::with_capacity(blocks.len() * 4);
    for y in 0..12 {
        for x in 0..16 {
            let block = blocks[y / 2 * width + x / 2];
            let name = drawing(x, y);
            let cell = art
                .classic_cell(name, block, "rangerStation")
                .with_context(|| format!("missing Brainerd station drawing {name}"))?;
            cells.push(Some(cell));
        }
    }
    Ok(Some(Interior { sheet: None, cells }))
}

fn drawing(x: usize, y: usize) -> &'static str {
    match (x, y) {
        // A two-cell opening in the cutaway. Only its last step warps.
        (8, 11) => "rangerExitL",
        (9, 11) => "rangerExitR",
        (8, 10) => "rangerLandingL",
        (9, 10) => "rangerLandingR",
        (_, 10) => "rangerCap",
        (_, 11) => "rangerRail",

        // Wall cabinets run all the way to the two corners of the room.
        (0, 0 | 8) | (14, 0) => "rangerCrownL",
        (1, 0 | 8) | (15, 0) => "rangerCrownR",
        (0, 1 | 9) | (14, 1 | 5) => "rangerShelvesL",
        (1, 1 | 9) | (15, 1 | 5) => "rangerShelvesR",
        (0, 2) | (14, 7) => "rangerWainscotL",
        (1, 2) | (15, 7) => "rangerWainscotR",
        (0, 3) | (14, 6) => "rangerCupboardL",
        (1, 3) | (15, 6) => "rangerCupboardR",
        (14, 4) => "rangerCanoeL",
        (15, 4) => "rangerCanoeR",

        // Lake windows and the light from each sash on the boards.
        (2 | 13, 0) => "rangerLantern",
        (4 | 6 | 10, 0) => "rangerWindowL",
        (5 | 7 | 11, 0) => "rangerWindowR",
        (8, 0) => "rangerBadgeL",
        (9, 0) => "rangerBadgeR",
        (_, 0) => "rangerPanel",
        (2, 1) => "brainerdRangerSillL",
        (13, 1) => "brainerdRangerSillR",
        (3 | 6 | 9 | 12, 1) => "brainerdRangerSill",
        (_, 1) => "brainerdRangerSillMid",
        (4 | 6 | 10, 2) => "rangerLightL",
        (5 | 7 | 11, 2) => "rangerLightR",

        // The desk returns into the east cabinets. The open ledger is the
        // original habitat log interaction. Both staff stand in the aisles.
        (12, 2) => "rangerDeskNotes",
        (13, 2) => "rangerDeskLamp",
        (14, 2) => "rangerMooring",
        (15, 2) => "rangerGauge",
        (12, 3) => "rangerLedger",
        (13, 3) => "rangerDeskFront",
        (14, 3) => "rangerBinders",
        (15, 3) => "rangerDeskBell",

        // Matching rope drawers at the chart bench and the rescue rack.
        (0, 4) | (14, 8) => "rangerCasting",
        (1, 4) | (15, 8) => "rangerRope",
        (0, 5) | (14, 9) => "rangerShelvesBaseL",
        (1, 5) | (15, 9) => "rangerShelvesBaseR",
        (2, 4) => "rangerChartL",
        (3, 4) => "rangerChartR",
        (2, 5) => "rangerStacksL",
        (3, 5) => "rangerStacksR",
        (12 | 13, 4) | (2 | 3, 6) => "rangerShadow",
        (0, 6) => "rangerHat",
        (1, 6) => "rangerCoat",
        (0, 7) => "rangerBag",
        (1, 7) => "rangerHem",

        // Low bench to the left of the entrance, rescue gear by the volunteer.
        (2, 9) => "brainerdRangerPack",
        (3, 9) => "rangerBenchL",
        (4, 9) => "rangerBenchR",
        (5, 9) => "rangerRoll",
        (12, 8) => "rangerRing",
        (13, 8) => "rangerPaddles",
        (12, 9) => "rangerLocker",
        (13, 9) => "rangerBoots",
        (2, _) => "rangerEdgeL",
        (13, _) => "rangerEdgeR",
        _ => match (x + 5 * y) % 6 {
            0 => "rangerSeam",
            2 => "rangerHighlight",
            3 => "rangerKnot",
            4 => "rangerSplice",
            _ => "rangerOak",
        },
    }
}
