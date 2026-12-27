// Native-quality floor treatments. Every cell is a known static footing in
// the 2603 room, never an event panel, switchable bridge, ledge or ice tile.
use super::{Collection, Interior};
use anyhow::{Context, Result};

type Plate = (usize, usize, &'static str);
const LANDING: &[Plate] = &[
    (43, 66, "qualityArrowUp"),
    (39, 50, "qualityArrowLeft"),
    (14, 11, "qualityPlate1"),
    (19, 31, "qualityPlate2"),
    (7, 5, "qualityArrowUp"),
    (70, 10, "qualityArrowUp"),
];
const RESERVOIR: &[Plate] = &[
    (32, 36, "qualityPlate1"),
    (8, 26, "qualityPlate2"),
    (34, 22, "qualityPlate3"),
    (74, 42, "qualityPlate4"),
    (58, 10, "qualityArrowUp"), // pilot on the dry north pier
    (78, 5, "qualityArrowUp"),  // exit lift beyond the pilot
];
const CROSSING: &[Plate] = &[
    (49, 71, "qualityArrowUp"),
    (36, 60, "qualityArrowLeft"),
    (62, 60, "qualityArrowRight"),
    (24, 41, "qualityArrowUp"),
    (72, 39, "qualityArrowUp"),
    (40, 10, "qualityPlate1"),
    (56, 12, "qualityPlate2"),
];
const INTAKE: &[Plate] = &[
    (17, 12, "qualityPlate1"),
    (21, 20, "qualityPlate2"),
    (13, 12, "qualityPlate3"),
];
const QUARRY: &[Plate] = &[
    (6, 17, "qualitySurvey"),
    (7, 17, "qualitySurvey"),
    (6, 12, "qualitySurvey"),
    (7, 12, "qualitySurvey"),
    (12, 12, "qualitySurvey"),
    (13, 12, "qualitySurvey"),
    (10, 5, "qualitySurvey"),
    (11, 5, "qualitySurvey"),
    (14, 5, "qualitySurvey"),
    (15, 5, "qualitySurvey"),
];
const RELAY: &[Plate] = &[
    (4, 16, "qualityPlate1"),
    (5, 16, "qualityRelayTrack"),
    (10, 16, "qualityRelayTrack"),
    (11, 16, "qualityRelayTrack"),
    (12, 16, "qualityRelayTrack"),
    (13, 16, "qualityRelayTrack"),
    (14, 16, "qualityRelayRise"),
    (14, 15, "qualityRelayRise"),
    (10, 8, "qualityPlate2"),
    (9, 8, "qualityRelayTrack"),
    (8, 8, "qualityRelayTrack"),
    (7, 8, "qualityRelayTrack"),
];
const ICE: &[Plate] = &[
    (6, 16, "qualityGrip"),
    (7, 16, "qualityGrip"),
    (6, 12, "qualityGrip"),
    (15, 12, "qualityGrip"),
    (4, 6, "qualityGrip"),
    (5, 6, "qualityGrip"),
    (10, 6, "qualityGrip"),
    (11, 8, "qualityGrip"),
];

fn court(x: usize, y: usize, w: usize) -> Vec<Plate> {
    let mut out = Vec::new();
    for row in 0..2 {
        for col in 0..w {
            out.push((
                x + col,
                y + row,
                match (col, row) {
                    (0, 0) => "qualityCourtLT",
                    (0, _) => "qualityCourtLB",
                    (i, 0) if i + 1 == w => "qualityCourtRT",
                    (i, _) if i + 1 == w => "qualityCourtRB",
                    (_, 0) => "qualityCourtCT",
                    (_, _) => "qualityCourtCB",
                },
            ));
        }
    }
    out
}
pub(super) fn project(
    art: &'static Collection,
    map: &str,
    tileset: &str,
    width: usize,
    blocks: &[u16],
    base: &mut Option<Interior>,
) -> Result<()> {
    let (bank, w, h, palette, plates, court) = match map {
        "MnMankatoGym" => ("mn_gym_2", 10, 10, "qualityQuarry", QUARRY, court(11, 4, 5)),
        "MnMinneapolisGym" => ("mn_gym_3", 9, 11, "qualityRelay", RELAY, court(5, 2, 6)),
        "MnDuluthGym" => ("mn_gym_8", 9, 10, "qualityIce", ICE, court(5, 2, 6)),
        "MnBoundaryLanding" => (
            "mn_boundary_landing",
            44,
            36,
            "qualityBasin",
            LANDING,
            vec![],
        ),
        "MnBoundaryReservoir" => (
            "mn_boundary_reservoir",
            44,
            36,
            "qualityBasin",
            RESERVOIR,
            vec![],
        ),
        "MnBoundaryCrossing" => (
            "mn_boundary_crossing",
            50,
            40,
            "qualityBasin",
            CROSSING,
            vec![],
        ),
        "MnBoundaryIntake" => (
            "mn_verdigrim_intake",
            16,
            12,
            "qualityIntake",
            INTAKE,
            vec![],
        ),
        _ => return Ok(()),
    };
    // If the room came from a different edition with a changed footprint,
    // preserve the installed graphics rather than imposing stale plates.
    if tileset != bank || width != w || blocks.len() != w * h {
        return Ok(());
    }
    let room = base.get_or_insert_with(|| Interior {
        sheet: None,
        cells: vec![None; blocks.len() * 4],
    });
    if room.cells.len() != blocks.len() * 4 {
        return Ok(());
    }
    for (x, y, motif) in plates.iter().copied().chain(court) {
        let index = y * width * 2 + x;
        let block = blocks[y / 2 * width + x / 2];
        let cell = &mut room.cells[index];
        if let Some(cell) = cell {
            cell.set_classic(art, motif, palette)
                .context("dungeon floor finish")?;
        } else {
            *cell = Some(
                art.classic_cell(motif, block, palette)
                    .context("dungeon floor plate")?,
            );
        }
    }
    Ok(())
}
