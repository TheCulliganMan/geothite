//! Classic furniture on the same movement squares as the workshop benches.

use anyhow::{Context, Result};
use crystal_core::northstar::workshops;

use super::{Collection, Interior, neighborhood_homes};
use crate::minnesota_talk::workshops::TEMPLATE;
use crate::timber_interiors::homes;

pub(super) fn project(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
) -> Result<Option<Interior>> {
    if !workshops::matches_room(map, bank, width, blocks) {
        return Ok(None);
    }
    let source = art.rooms.get(TEMPLATE).context("workshop furniture sheet")?;
    let mut room = homes::relocated(art, source, source.sheet_id(TEMPLATE), width, blocks)
        .context("workshop floor")?;
    let mut drawing = [["."; 12]; 8];
    drawing[7] = ["oakWestCorner", "hallRail", "cranberryExitL", "cranberryExitR", "hallRail",
        "hallRail", "hallRail", "hallRail", "hallRail", "hallRail", "hallRail", "oakEastCorner"];
    for row in &mut drawing[2..7] {
        row[0] = "oakWest";
        row[11] = "oakEast";
    }
    drawing[2] = ["oakWestShade", "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin",
        "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin", "oakEastShade"];
    let palette = match map {
        "MnMinneapolisSodaWorks" => {
            drawing[0] = ["storeFlasks", "mplsKettleLeft", "mplsKettleRight", "lantern",
                "riverView4x0A", "riverView4x0B", "riverView4x0C", "riverView4x0D",
                "displaybottle", "storePreserves", "displaybottle", "displayclock"];
            drawing[1] = ["sideboard", "mplsOrchard", "storeFlasks", "storePreserves",
                "oakShadeJoin", "oakShade", "oakShadeJoin", "oakShade",
                "displayjar", "storeFlasks", "displaymug", "sideboard"];
            drawing[3][7..9].copy_from_slice(&["workPopA", "workPopB"]);
            drawing[4][7..9].copy_from_slice(&["workPopC", "workPopD"]);
            drawing[3][0] = "storeFlasks";
            drawing[4][0] = "storeFlasks";
            drawing[5][11] = "storeChest";
            "timberOrchard"
        }
        "MnMinneapolisLampRepair" => {
            drawing[0] = ["displaygear", "lantern", "mplsLatheLeft", "mplsLatheRight", "displaygear",
                "lantern", "cityView3x1A", "cityView3x1B", "cityView3x1C", "timber", "displaylamp", "lantern"];
            drawing[1] = ["sideboard", "storeLantern", "displaymallet", "mplsIron", "storeLantern",
                "displaygear", "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin", "lanternShelf", "sideboard"];
            drawing[3][3..5].copy_from_slice(&["workLampA", "workLampB"]);
            drawing[4][3..5].copy_from_slice(&["workLampC", "workLampD"]);
            drawing[4][11] = "storePack";
            drawing[5][11] = "displayboots";
            drawing[6][0] = "storeLantern";
            "timberBrickyard"
        }
        "MnMinneapolisFlourMill" => {
            drawing[0] = ["mplsMill", "lantern", "riverView4x0A", "riverView4x0B", "riverView4x0C",
                "riverView4x0D", "mplsHopper", "mplsGrain", "displaywheat", "mplsHopper", "mplsGrain", "lantern"];
            drawing[1] = ["mplsFlour", "mplsSack", "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin",
                "flourBin", "mplsSack", "mplsFlour", "flourBin", "mplsSack", "mplsFlour"];
            drawing[2][0] = "oakShade";
            drawing[3][0..3].copy_from_slice(&[".", "workStoneA", "workStoneB"]);
            drawing[4][0..3].copy_from_slice(&[".", "workStoneC", "workStoneD"]);
            drawing[5][0] = ".";
            drawing[3][7..9].copy_from_slice(&["leftBenchbowl", "rightBenchmap"]);
            drawing[4][7..9].copy_from_slice(&["leftApronmap", "rightApronbread"]);
            drawing[4][11] = "mplsGrain";
            drawing[5][11] = "mplsSack";
            "harvestOak"
        }
        "MnDuluthRiggingLoft" => {
            drawing[0] = ["workRailLeft", "workRailRight", "lantern", "riverView4x0A", "riverView4x0B",
                "riverView4x0C", "riverView4x0D", "lantern", "mplsRope", "displayboat", "spools", "mplsRope"];
            drawing[1] = ["mplsRope", "displayreel", "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin",
                "oakShade", "oakShadeJoin", "mplsRope", "storeRolls", "displayboots", "storeChest"];
            drawing[3][5..7].copy_from_slice(&["workSpliceA", "workSpliceB"]);
            drawing[4][5..7].copy_from_slice(&["workSpliceC", "workSpliceD"]);
            drawing[3][0] = "mplsRope";
            drawing[4][0] = "mplsRope";
            drawing[5][11] = "displaypaddle";
            "timberHarbor"
        }
        "MnRochesterChimeRoom" => {
            drawing[0] = ["displaygear", "displayclock", "displaybell", "lantern",
                "cityView3x1A", "cityView3x1B", "cityView3x1C", "timber", "displaybell", "displaygear",
                "displayclock", "lantern"];
            drawing[1] = ["storeChest", "displaygear", "mplsKeys", "displaymallet", "oakShade",
                "oakShadeJoin", "oakShade", "oakShadeJoin", "displaygear", "displaybell", "mplsKeys", "sideboard"];
            drawing[3][3..5].copy_from_slice(&["workBellA", "workBellB"]);
            drawing[4][3..5].copy_from_slice(&["workBellC", "workBellD"]);
            drawing[4][0] = "storeChest";
            drawing[4][11] = "displaybell";
            drawing[5][11] = "displaygear";
            "hallPrint"
        }
        "MnR01NelsonPress" => {
            drawing[0] = ["displaywheat", "mplsOrchard", "displayjar", "lantern", "riverView4x0A",
                "riverView4x0B", "riverView4x0C", "riverView4x0D", "timber", "lantern", "mplsOrchard", "displaywheat"];
            drawing[1] = ["storeHarvest", "storePreserves", "storeHarvest", "storeFlasks",
                "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin",
                "storeHarvest", "storeFlasks"];
            drawing[3][7..9].copy_from_slice(&["workPressA", "workPressB"]);
            drawing[4][7..9].copy_from_slice(&["workPressC", "workPressD"]);
            drawing[3][0] = "storeHarvest";
            drawing[4][0] = "storeHarvest";
            drawing[4][11] = "storeFlasks";
            drawing[5][11] = "storePreserves";
            "harvestOak"
        }
        "MnMinneapolisFoundDesk" => {
            drawing[0] = [
                "displayticket", "displaymitten", "displayboots", "lantern",
                "riverView4x0A", "riverView4x0B", "riverView4x0C", "riverView4x0D",
                "displayletters", "displaycamera", "displaybook", "displayhouse",
            ];
            drawing[1] = [
                "storePack", "storeChest", "storeLetters", "storeRegister",
                "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin",
                "storeWriting", "storeChest", "storePack", "storeLetters",
            ];
            drawing[3][3..5].copy_from_slice(&["workUmbrellasA", "workUmbrellasB"]);
            drawing[4][3..5].copy_from_slice(&["workUmbrellasC", "workUmbrellasD"]);
            drawing[3][7..9].copy_from_slice(&["workMittenA", "workMittenB"]);
            drawing[4][7..9].copy_from_slice(&["workMittenC", "workMittenD"]);
            "hallPrint"
        }
        "MnMinneapolisSupperHouse" => {
            drawing[0] = [
                "qi_kitchen_0_0", "qi_kitchen_1_0", "qi_kitchen_2_0", "qi_kitchen_3_0",
                "riverView4x0A", "riverView4x0B", "riverView4x0C", "riverView4x0D",
                "displaypie", "displaybowl", "displaykettle", "displaybread",
            ];
            drawing[1] = [
                "qi_kitchen_0_1", "qi_kitchen_1_1", "qi_kitchen_2_1", "qi_kitchen_3_1",
                "oakShadeJoin", "oakShade", "oakShadeJoin", "oakShade",
                "storeBread", "storePreserves", "storeHarvest", "storeBread",
            ];
            drawing[3][5..7].copy_from_slice(&["workSoupA", "workSoupB"]);
            drawing[4][5..7].copy_from_slice(&["workSoupC", "workSoupD"]);
            drawing[4][0] = "winonaIceboxTop";
            drawing[5][0] = "winonaIcebox";
            "harvestOak"
        }
        "MnMinneapolisPianoFlat" => {
            drawing[0] = [
                "displayclock", "lantern",
                "riverView4x0A", "riverView4x0B", "riverView4x0C", "riverView4x0D",
                "qi_piano_0_0", "qi_piano_1_0", "qi_piano_2_0", "qi_piano_3_0",
                "displaysheet", "displaybell",
            ];
            drawing[1] = [
                "storeFern", "storeLetters", "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin",
                "qi_piano_0_1", "qi_piano_1_1", "qi_piano_2_1", "qi_piano_3_1",
                "storeWriting", "storeChest",
            ];
            drawing[4][6..8].copy_from_slice(&["leftBenchsheet", "rightBenchbook"]);
            drawing[5][6..8].copy_from_slice(&["leftApronquill", "rightApronsheet"]);
            "timberBrickyard"
        }
        "MnMinneapolisHatShop" => {
            drawing[0] = [
                "displaybell", "displaythread", "displaycloth", "displayrose",
                "displayloom", "displayprize", "displaythread", "lantern",
                "lakeView4x1A", "lakeView4x1B", "displaymitten", "displayboots",
            ];
            drawing[1] = [
                "storeRegister", "storePack", "storeRolls", "storeRolls",
                "storeFlowers", "storeChest", "storeRolls", "storeChest",
                "oakShade", "oakShadeJoin", "storePack", "storeFern",
            ];
            drawing[3][7..9].copy_from_slice(&["workHatA", "workHatB"]);
            drawing[4][7..9].copy_from_slice(&["workHatC", "workHatD"]);
            "timberOrchard"
        }
        "MnMinneapolisPottery" => {
            drawing[0] = [
                "displayjar", "displaymug",
                "riverView4x0A", "riverView4x0B", "riverView4x0C", "riverView4x0D",
                "displayjar", "displaymug",
                "displayclock", "workKilnA", "workKilnB", "lantern",
            ];
            drawing[1] = [
                "displaymug", "storePreserves", "oakShade", "oakShadeJoin",
                "oakShade", "oakShadeJoin", "storeWriting", "displayjar",
                "storeChest", "workKilnC", "workKilnD", "storeChest",
            ];
            drawing[3][3..5].copy_from_slice(&["workRingA", "workRingB"]);
            drawing[4][3..5].copy_from_slice(&["workRingC", "workRingD"]);
            drawing[3][7..9].copy_from_slice(&["workCrackA", "workCrackB"]);
            drawing[4][7..9].copy_from_slice(&["workCrackC", "workCrackD"]);
            "timberBrickyard"
        }
        _ => return Ok(None),
    };
    if let Some((column, label)) = workshops::display(map) {
        let [a, b, c, d] = match label {
            "MnGlassTank" => ["workFizzA", "workFizzB", "workFizzC", "workFizzD"],
            "MnLampStar" => ["workStarA", "workStarB", "workStarC", "workStarD"],
            "MnMillHopper" => ["workHopperA", "workHopperB", "workHopperC", "workHopperD"],
            "MnHelmRope" => ["workHelmA", "workHelmB", "workHelmC", "workHelmD"],
            "MnClockWeights" => ["workWeightsA", "workWeightsB", "workWeightsC", "workWeightsD"],
            "MnAppleScale" => ["workScaleA", "workScaleB", "workScaleC", "workScaleD"],
            "MnWallCoats" => ["workCoatsA", "workCoatsB", "workCoatsC", "workCoatsD"],
            "MnHatMirror" => ["workMirrorA", "workMirrorB", "workMirrorC", "workMirrorD"],
            _ => anyhow::bail!("unknown workshop display {label}"),
        };
        let x = usize::from(column);
        drawing[0][x..x + 2].copy_from_slice(&[a, b]);
        drawing[1][x..x + 2].copy_from_slice(&[c, d]);
    }
    neighborhood_homes::paint(art, &mut room, palette, ["oakBoard", "oakJoin"], &drawing)?;
    if map == "MnMinneapolisSodaWorks" {
        for (cell, tile) in room.cells.iter_mut().zip(drawing.iter().flatten()) {
            let name = match *tile {
                "." => "glazedBoard",
                "oakWest" => "glazedWest",
                "oakEast" => "glazedEast",
                "oakShade" | "oakShadeJoin" => "glazedShade",
                "oakEastShade" => "glazedEastShade",
                "oakWestShade" => "glazedWestShade",
                _ => continue,
            };
            cell.as_mut()
                .context("missing soda shop floor")?
                .set_classic(art, name, "sodaPavers")
                .with_context(|| format!("soda shop floor {name}"))?;
        }
    }
    if let Some(inlay) = workshops::inlay(map) {
        for row in 0..inlay.height {
            for col in 0..inlay.width {
                let (x, y) = (inlay.x + col, inlay.y + row);
                anyhow::ensure!(drawing[y][x] == ".", "inlay overlaps furniture in {map}");
                let tile = format!("aisle{}{row}{col}", inlay.name);
                room.cells[y * 12 + x]
                    .as_mut()
                    .context("missing workshop floor")?
                    .set_classic(art, &tile, "tradeInlay")
                    .with_context(|| format!("workshop inlay {tile}"))?;
            }
        }
    }
    // Use this room's own drawings for every exposed surface. A borrowed
    // home sheet otherwise supplies its sailboats, table settings and service bays.
    room.sheet = None;
    for cell in room.cells.iter_mut().flatten() {
        *cell = cell.into_classic();
    }
    Ok(Some(room))
}
