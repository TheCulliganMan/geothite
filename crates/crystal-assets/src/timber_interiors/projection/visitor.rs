//! Ely's Boundary Waters visitor hall. The lake chart and canoe each span
//! three solid blocks. The healing machine sits beside the west counter.

use anyhow::{Context, Result};

use super::{Cell, Classic, Collection, Interior, Palette, Tile};
use crate::minnesota_talk::boundary_landing::HALL;

mod panels;

pub(super) fn project(
    art: &'static Collection,
    tileset: &str,
    width: usize,
    blocks: &[u16],
) -> Result<Option<Interior>> {
    if tileset != "mn_echo_league" || width != HALL[0].len() || blocks != HALL.as_flattened() {
        return Ok(None);
    }

    let mut cells = Vec::with_capacity(blocks.len() * 4);
    for y in 0..HALL.len() * 2 {
        for x in 0..width * 2 {
            let block = blocks[y / 2 * width + x / 2];
            let cell = if let Some((name, tile)) = panel(x, y) {
                Cell {
                    name,
                    tile,
                    block,
                    palette: &panels::COLORS,
                    chair_back: None,
                    classic: match (name, x, y) {
                        ("lakeChart", 2..=7, 10..=11) => Classic::Replacement {
                            name: "visitorLakeSurvey",
                            tile: &panels::CRAFT_LAKE_CHART[y - 10][x - 2],
                            palette: &panels::COLORS,
                        },
                        ("canoeRack", 16..=21, 10..=11) => Classic::Replacement {
                            name: "visitorCanoeCraft",
                            tile: &panels::CRAFT_CANOE_RACK[y - 10][x - 16],
                            palette: &panels::COLORS,
                        },
                        _ => Classic::Shared,
                    },
                }
            } else if (2..=3).contains(&x) && (5..=6).contains(&y) {
                // The recessed tray is two squares west of the nurse.
                let machine = [
                    ["clinicMachineNW", "clinicMachineNE"],
                    ["clinicMachineSW", "clinicMachineSE"],
                ];
                art.cell(machine[y - 5][x - 2], block, "clinicDesk")
                    .context("visitor hall healing machine")?
            } else {
                let name = timber(x, y);
                art.cell(name, block, "rangerStation")
                    .with_context(|| format!("missing Boundary Waters visitor hall tile {name}"))?
            };
            cells.push(Some(cell));
        }
    }
    Ok(Some(Interior { sheet: None, cells }))
}

fn panel(x: usize, y: usize) -> Option<(&'static str, &'static Tile)> {
    Some(match (x, y) {
        // Nurse, trail desk and supplies, from west to east.
        (2..=7 | 10..=13 | 16..=21, 0) => ("visitorBeam", &panels::BEAM[0][x % 2]),
        (2..=3 | 6..=7 | 16..=17 | 20..=21, 1..=2) => ("lakeWindow", &panels::WINDOW[y - 1][x % 2]),
        (4..=5, 1..=2) => ("careSign", &panels::HEART[y - 1][x - 4]),
        (11..=12, 1..=2) => ("rangerSign", &panels::INFORMATION[y - 1][x - 11]),
        (18..=19, 1..=2) => ("suppliesSign", &panels::SUPPLIES[y - 1][x - 18]),
        (2..=7, 7) => ("careDesk", &panels::COUNTER_CARE[0][x - 2]),
        (10..=13, 7) => ("rangerDesk", &panels::COUNTER_RANGER[0][x - 10]),
        (16..=21, 7) => ("supplyDesk", &panels::COUNTER_SHOP[0][x - 16]),

        // Both labels face south, at the same columns as the read events.
        (2..=7, 10..=11) => ("lakeChart", &panels::LAKE_CHART[y - 10][x - 2]),
        (16..=21, 10..=11) => ("canoeRack", &panels::CANOE_RACK[y - 10][x - 16]),
        (11..=12, 11..=12) => ("wovenCompass", &panels::COMPASS[y - 11][x - 11]),
        // The exhibits sit outside the arrival camera. Weave directions into the mat.
        (9..=14, 13..=14) => ("visitorMat", &panels::THRESHOLD[y - 13][x - 9]),
        (11..=12, 8..=15) => ("pineRunner", &panels::RUG[y % 2][x - 11]),
        _ => return None,
    })
}

fn timber(x: usize, y: usize) -> &'static str {
    let half = x % 2;
    match (x, y) {
        // Reuse coastal furniture, lake light and floorboards from the ranger station.
        (10 | 13, 1) => "rangerLantern",
        (10 | 13, 2) => "rangerPanel",
        (2..=3, 3) => ["rangerCasting", "rangerRope"][half],
        (2..=7 | 10..=13 | 16..=21, 3) => ["rangerWainscotL", "rangerWainscotR"][half],
        (2..=7 | 10..=13 | 16..=21, 4) => ["rangerLightL", "rangerLightR"][half],

        (8..=9, 1) => ["rangerHat", "rangerCoat"][half],
        (8..=9, 2) => ["rangerBag", "rangerHem"][half],
        (14..=15, 1) => ["rangerRing", "rangerPaddles"][half],
        (14..=15, 2) => ["rangerLocker", "rangerBoots"][half],
        (0..=1, 4) => ["rangerMooring", "rangerGauge"][half],
        (0..=1, 5) => ["rangerBinders", "rangerDeskBell"][half],
        (8..=9, 4) => ["rangerChartL", "rangerChartR"][half],
        (8..=9, 5) => ["rangerStacksL", "rangerStacksR"][half],
        (14..=15, 4) => ["rangerDeskNotes", "rangerDeskLamp"][half],
        (14..=15, 5) => ["rangerLedger", "rangerDeskFront"][half],
        (0..=1 | 8..=9 | 14..=15 | 22..=23, row @ 0..=7) => match row % 4 {
            0 => ["rangerCrownL", "rangerCrownR"][half],
            1 => ["rangerShelvesL", "rangerShelvesR"][half],
            2 => ["rangerWainscotL", "rangerWainscotR"][half],
            _ => ["rangerCupboardL", "rangerCupboardR"][half],
        },
        (_, 8) | (2..=7 | 16..=21, 12) => "rangerShadow",

        // The open floor on either side of the doormat has no rail.
        (0..=1, 16) => ["rangerRing", "rangerPaddles"][half],
        (4 | 19, 16) => "brainerdRangerPack",
        (5 | 18, 16) => "rangerRoll",
        (22..=23, 16) => ["rangerCasting", "rangerRope"][half],
        (2..=7 | 16..=21, 16) => ["rangerBenchL", "rangerBenchR"][half],
        (0..=7 | 16..=23, 17) => "rangerRail",
        (11..=12, 16) => ["rangerLandingL", "rangerLandingR"][x - 11],
        (11..=12, 17) => ["rangerExitL", "rangerExitR"][x - 11],
        _ => match (y * 3 + x) % 7 {
            1 => "rangerSeam",
            2 => "rangerHighlight",
            3 => "rangerSplice",
            5 => "rangerKnot",
            _ => "rangerOak",
        },
    }
}

#[cfg(test)]
mod exhibit_tests {
    use super::*;
    #[test]
    fn boundary_visitor_lake_and_canoe_exhibits_keep_true_native_panel_owners()->Result<()>{
        let art=crate::timber_interiors::drawings()?;
        let width=HALL[0].len();
        let blocks=HALL.as_flattened();
        let room=project(art,"mn_echo_league",width,blocks)?.unwrap();
        let mut count=0;
        for (i,cell) in room.cells.iter().enumerate(){
            let (x,y)=(i%(width*2),i/(width*2));
            let cell=cell.unwrap();
            let expected=match (x,y){
                (2..=7,10..=11)=>Some(("lakeChart","visitorLakeSurvey")),
                (16..=21,10..=11)=>Some(("canoeRack","visitorCanoeCraft")),
                _=>None,
            };
            if let Some((owner,finish))=expected{
                assert_eq!(cell.name,owner);
                assert_eq!(cell.classic().name,finish);
                assert!(std::ptr::eq(cell.tile,panel(x,y).unwrap().1));
                assert_eq!(cell.block,blocks[y/2*width+x/2]);
                assert!(cell.glyphs()!=cell.classic().glyphs());
                count+=1;
            }else{assert!(!cell.has_finish())}
        }
        assert_eq!(count,24);
        let mut wrong=blocks.to_vec();wrong[0]^=1;
        assert!(project(art,"mn_echo_league",width,&wrong)?.is_none());
        Ok(())
    }
}
