//! Winona and Rochester homes in movement squares. Reuse the installed
//! private sheets for geometry and place the classic furniture on top.

use anyhow::{Context, Result, ensure};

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
    let source = art.rooms.get(template).context("neighborhood home sheet")?;
    let sheet = source.sheet_id(template);
    if sheet.strip_suffix("_timber") != Some(bank) {
        return Ok(None);
    }
    let Some(mut room) = homes::relocated(art, source, sheet, width, blocks) else {
        return Ok(None);
    };
    match map {
        "MnWinonaNetHouse" => paint(art, &mut room, "timberHarbor", OAK, &NET)?,
        "MnWinonaQuiltHouse" => paint(art, &mut room, "harvestOak", OAK, &QUILT)?,
        "MnWinonaBirdHouse" => paint(art, &mut room, "timberPine", PINE, &BIRD)?,
        "MnRochesterTeaHouse" => paint(art, &mut room, "timberOrchard", OAK, &TEA)?,
        "MnRochesterCameraHouse" => paint(art, &mut room, "hallPrint", PARQUET, &CAMERA)?,
        "MnRochesterBikeHouse" => paint(art, &mut room, "timberBrickyard", PINE, &BIKE)?,
        _ => return Ok(None),
    }
    Ok(Some(room))
}

const OAK: [&str; 2] = ["oakBoard", "oakJoin"];
const PINE: [&str; 2] = ["pine", "ash"];
const PARQUET: [&str; 2] = ["herringbone"; 2];

type Drawing<const W: usize> = [[&'static str; W]; 8];

pub(super) fn paint<const W: usize>(
    art: &'static Collection,
    room: &mut Interior,
    palette: &str,
    floor: [&str; 2],
    drawing: &Drawing<W>,
) -> Result<()> {
    ensure!(room.cells.len() == W * drawing.len(), "home drawing size");
    for (i, (cell, &tile)) in room.cells.iter_mut().zip(drawing.iter().flatten()).enumerate() {
        let tile = if tile == "." { floor[(i / W + i % W) % 2] } else { tile };
        cell.as_mut()
            .context("missing home cell")?
            .set_classic(art, tile, palette)
            .with_context(|| format!("home drawing {tile} at ({},{})", i % W, i / W))?;
    }
    Ok(())
}

// The fisher works at the west table. The net rail continues beside the
// berth on the opposite wall, leaving the Loobit rug and the door clear.
#[rustfmt::skip]
const NET: Drawing<12> = [
    ["workRailLeft", "workRailRight", "nets", "lantern", "riverView4x0A", "riverView4x0B", "riverView4x0C", "riverView4x0D", "displayrillbow", "oars", "displaypaddle", "timber"],
    ["books", "ledger", "mixedBooks", "sideboard", "oakShade", "oakShadeJoin", "oakShade", "receiver", "ledger", "books", "mixedBooks", "sideboard"],
    ["oakWestShade", "oakShade", "oakShadeJoin", "oakShade", ".", ".", ".", "oakShadeJoin", "oakShade", "oakShadeJoin", "oakShade", "pillow"],
    ["oakWest", "leftBenchrillbow", "rightBenchreel", ".", ".", ".", ".", ".", ".", ".", ".", "bedSpread4"],
    ["oakWest", "leftApronjar", "rightApronbait", ".", ".", ".", "wovenloobit4A", "wovenloobit4B", ".", ".", ".", "nets"],
    ["oakWest", "oakShade", "oakShadeJoin", ".", ".", ".", "wovenloobit4C", "wovenloobit4D", ".", ".", ".", "displaybait"],
    ["displayboots", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "nets"],
    ["travelChest", "joistsSE", "cranberryExitL", "cranberryExitR", "joistsSW", "joistsSE", "joistsSW", "joistsSE", "joistsSW", "joistsSE", "joistsSW", "sideboard"],
];

// All twelve squares of the patchwork are floor. The cutting table sits
// beside it, leaving an uninterrupted lane past the weaver's left shoulder.
#[rustfmt::skip]
const QUILT: Drawing<12> = [
    ["portrait", "lantern", "fieldView4x0A", "fieldView4x0B", "fieldView4x0C", "fieldView4x0D", "timber", "mplsShears", "displaycloth", "displaythread", "spools", "lantern"],
    ["mixedBooks", "sideboard", "oakShade", "oakShadeJoin", "oakShade", "receiver", "books", "mixedBooks", "ledger", "sideboard", "books", "sideboard"],
    ["pillow", "oakShadeJoin", ".", ".", "farmQuiltNW", "farmQuiltN1", "farmQuiltN2", "farmQuiltNE", "oakShade", "oakShadeJoin", "oakShade", "oakEastShade"],
    ["bedSpread5", ".", ".", ".", "farmQuiltW", "farmQuiltC1", "farmQuiltC2", "farmQuiltE", ".", "leftBenchthread", "rightBenchcloth", "oakEast"],
    ["oakWest", ".", ".", ".", "farmQuiltSW", "farmQuiltS1", "farmQuiltS2", "farmQuiltSE", ".", "leftApronloom", "rightAproncloth", "oakEast"],
    ["oakWest", ".", ".", ".", ".", ".", ".", ".", ".", "oakShadeJoin", "oakShade", "oakEast"],
    ["displaylamp", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "potrose"],
    ["walnutDrawers", "joistsSE", "cranberryExitL", "cranberryExitR", "joistsSW", "joistsSE", "joistsSW", "joistsSE", "joistsSW", "joistsSE", "joistsSW", "sideboard"],
];

#[rustfmt::skip]
const BIRD: Drawing<8> = [
    ["lantern", "chart", "displayowletch", "fieldView4x0A", "fieldView4x0B", "fieldView4x0C", "fieldView4x0D", "portrait"],
    ["pineShadeWest", "ashShade", "displaybook", "fieldJournals", "pineLight", "ashLight", "potiris", "potleaf"],
    ["pillow", ".", "pineShade", "ashShade", ".", ".", "pineShade", "studySignalFlags"],
    ["bedSpread2", ".", ".", ".", ".", ".", ".", "sideboard"],
    ["leftBenchmap", "rightBenchglass", ".", ".", "wovenowletch3A", "wovenowletch3B", ".", "orchidShelf"],
    ["leftApronquill", "rightAproncamera", ".", ".", "wovenowletch3C", "wovenowletch3D", ".", "walnutDrawers"],
    ["displayboots", ".", ".", ".", ".", ".", ".", "potleaf"],
    ["travelChest", "ashSouth", "spruceExitL", "spruceExitR", "pineSouth", "ashSouth", "pineSouth", "sideboard"],
];

#[rustfmt::skip]
const TEA: Drawing<8> = [
    ["portrait", "studyShelfTea", "cityView4x0A", "cityView4x0B", "cityView4x0C", "cityView4x0D", "displayclock", "lantern"],
    ["mixedBooks", "sideboard", "oakShade", "oakShadeJoin", "oakShade", "oakShadeJoin", "books", "sideboard"],
    ["pillow", "oakShade", "wovenmug4A", "wovenmug4B", ".", ".", "mplsKettleLeft", "mplsKettleRight"],
    ["bedSpread3", ".", "wovenmug4C", "wovenmug4D", ".", ".", "kitchenRackSW", "kitchenRackSE"],
    ["oakWestShade", ".", ".", ".", "leftBenchmug", "rightBenchteapot", "oakShade", "mplsAid"],
    ["oakWest", ".", ".", ".", "leftApronmug", "rightAproncloth", ".", "walnutDrawers"],
    ["potdaisy", ".", ".", ".", "oakShade", "oakShadeJoin", ".", "displaylamp"],
    ["sideboard", "joistsSE", "cranberryExitL", "cranberryExitR", "joistsSW", "joistsSE", "joistsSW", "sideboard"],
];

#[rustfmt::skip]
const CAMERA: Drawing<8> = [
    ["portrait", "displaycamera", "cityView4x0A", "cityView4x0B", "cityView4x0C", "cityView4x0D", "portrait", "lantern"],
    ["mixedBooks", "ledger", "herringboneShade", "herringboneLight", "herringboneLight", "herringboneShade", "books", "sideboard"],
    ["portrait", "displayhouse", ".", ".", "wovenhouse4A", "wovenhouse4B", "herringboneShade", "pillow"],
    ["books", "ledger", ".", ".", "wovenhouse4C", "wovenhouse4D", ".", "bedSpread7"],
    ["galleryWestShade", "herringboneShade", "leftApronbook", "rightAproncamera", ".", ".", ".", "mplsEasel"],
    ["galleryWest", ".", "herringboneShade", "herringboneShade", ".", ".", ".", "walnutDrawers"],
    ["displayboots", ".", ".", ".", ".", ".", ".", "displaylamp"],
    ["travelChest", "hallRail", "cranberryExitL", "cranberryExitR", "hallRail", "hallRail", "hallRail", "sideboard"],
];

#[rustfmt::skip]
const BIKE: Drawing<12> = [
    ["mplsBike", "mplsMailbox", "displayclock", "chart", "lantern", "cityView3x1A", "cityView3x1B", "cityView3x1C", "timber", "mplsKeys", "studyCycleWheel", "lantern"],
    ["books", "mixedBooks", "screen", "ashShade", "pineShade", "ashLight", "pineShade", "receiver", "mixedBooks", "ledger", "books", "sideboard"],
    ["pineShadeWest", "ashShade", "pineShade", ".", ".", ".", ".", "ashShade", "pineShade", "ashShade", "pineShade", "displaygear"],
    ["ashWest", ".", ".", ".", ".", ".", ".", "leftBenchletters", "rightBenchbox", ".", ".", "mplsParcel"],
    ["pillow", ".", "wovenletters3A", "wovenletters3B", ".", ".", ".", "leftApronstamp", "rightApronquill", ".", ".", "pineEast"],
    ["bedSpread4", ".", "wovenletters3C", "wovenletters3D", ".", ".", ".", "ashShade", "pineShade", ".", ".", "ashEast"],
    ["displayboots", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "pineEast"],
    ["travelChest", "ashSouth", "cranberryExitL", "cranberryExitR", "pineSouth", "ashSouth", "pineSouth", "ashSouth", "pineSouth", "ashSouth", "pineSouth", "ashEastSouth"],
];
