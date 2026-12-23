//! Brainerd's lake survey office. The original lab, Echoes and Wilds all
//! have the same public aisles, but split the fixtures at different addresses.

use anyhow::{Context, Result};

use super::{Collection, Interior, Overhang};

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
            let mut cell = art
                .classic_cell(name, block, "rangerStation")
                .with_context(|| format!("missing Brainerd station drawing {name}"))?;
            if name == "rangerDesk" {
                // The lectern covers the feet of the stationary archivist.
                // Visitors can still approach and speak from all four sides.
                cell.overhang = Some(Overhang::Counter(cell.tile));
            }
            cells.push(Some(cell));
        }
    }
    Ok(Some(Interior { sheet: None, cells }))
}

fn drawing(x: usize, y: usize) -> &'static str {
    match (x, y) {
        // The only exit triggers are the paired southern thresholds.
        (8, 11) => "rangerExitL",
        (9, 11) => "rangerExitR",
        (0 | 15, _) | (_, 11) => "shadow",
        (1 | 14, 0 | 5 | 10) | (7 | 10, 10) => "rangerPost",
        (1, _) => "rangerWest",
        (14, _) => "rangerEast",
        (8, 10) => "rangerThresholdL",
        (9, 10) => "rangerThresholdR",
        (_, 10) => "rangerBeam",

        // Lake windows and the light from each sash on the boards.
        (2 | 13, 0) => "rangerLantern",
        (4 | 6 | 10, 0) => "rangerWindowL",
        (5 | 7 | 11, 0) => "rangerWindowR",
        (8, 0) => "rangerBadgeL",
        (9, 0) => "rangerBadgeR",
        (_, 0) => "rangerPanel",
        (2, 1) => "rangerSillL",
        (13, 1) => "rangerSillR",
        (3 | 6 | 9 | 12, 1) => "rangerSill",
        (_, 1) => "rangerSillMid",
        (4 | 6 | 10, 2) => "rangerLightL",
        (5 | 7 | 11, 2) => "rangerLightR",

        // The habitat log is read at (12, 3), below the water gauge.
        (12, 2) => "rangerMooring",
        (13, 2) => "rangerGauge",
        (12, 3) => "rangerLedger",
        (13, 3) => "rangerLamp",
        (2, 4) => "rangerChartL",
        (3, 4) => "rangerChartR",
        (2, 5) => "rangerStacksL",
        (3, 5) => "rangerStacksR",
        (12 | 13, 4) | (2 | 3, 6) => "rangerShadow",
        (7, 5) => "rangerDeskL",
        (8, 5) => "rangerDesk",
        (9, 5) => "rangerDeskR",

        // The compass is flush with the floor between arrival and check-in.
        (7, 6) => "rangerRoseNW",
        (8, 6) => "rangerRoseN",
        (9, 6) => "rangerRoseNE",
        (7, 7) => "rangerRoseSW",
        (8, 7) => "rangerRoseS",
        (9, 7) => "rangerRoseSE",

        // Low bench to the left of the entrance, rescue gear by the volunteer.
        (2, 9) => "rangerPack",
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
