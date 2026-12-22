//! Sales floors share the installed checkout but stock different goods.
//! Leave registers, clerk sight lines, aisle widths and side stairs intact.

use anyhow::{Context, Result};

use super::{Collection, Interior};

pub(super) fn furnish(
    art: &'static Collection,
    map: &str,
    width: usize,
    blocks: &[u16],
    room: &mut Interior,
) -> Result<()> {
    let mut set = |x: usize, y: usize, tile: &str, palette: &str| -> Result<()> {
        let cell = &mut room.cells[y * width * 2 + x];
        if let Some(old) = cell {
            old.set_classic(art, tile, palette)
                .context("St. Paul stock")?;
        } else {
            let block = blocks[y / 2 * width + x / 2];
            *cell = Some(
                art.classic_cell(tile, block, palette)
                    .context("St. Paul casework")?,
            );
        }
        Ok(())
    };
    if width == 8 && blocks.len() == 32 {
        // Each Exchange floor has different departments and its own stair pair.
        // Group the packed, freestanding shelf columns by trade.
        let (aisles, stock): (&[usize], _) = match map {
            "MnStPaulLowertownExchange" => {
                (&[2, 4], ["galleryfolders", "paper", "ledger", "sideboard"])
            }
            "MnStPaulLowertownExchange2F" => (
                &[3, 7],
                [
                    "dispensaryBlue",
                    "deskBoxes",
                    "dispensaryRed",
                    "walnutDrawers",
                ],
            ),
            "MnStPaulLowertownExchange3F" => (
                &[1, 5, 9],
                ["displaygear", "travelChest", "displayboots", "sideboard"],
            ),
            _ => return Ok(()),
        };
        for (i, &x) in aisles.iter().enumerate() {
            let mut goods = stock;
            if i == 1 {
                goods.swap(0, 2);
                if map != "MnStPaulLowertownExchange2F" {
                    goods[1] = "gallerylanternShelf";
                }
            } else if i == 2 {
                goods.swap(1, 2);
                goods[0] = "displaymap";
            }
            for (dy, name) in goods.into_iter().enumerate() {
                set(x, 4 + dy, name, "timberPrint")?;
            }
        }
        if map != "MnStPaulLowertownExchange" {
            set(10, 0, "cityView2x1A", "timberPrint")?;
            set(11, 0, "cityView2x1B", "timberPrint")?;
        }
        return Ok(());
    }
    if width != 6 || blocks.len() != 24 || blocks[12..18] != [0x49, 0x29, 0x4a, 0x4b, 0x4c, 0x4d] {
        return Ok(());
    }

    // One specialty sign and one run of merchandise per shop. Leave work
    // space between the goods instead of a solid line of unrelated objects.
    let (sign, stock) = match map {
        "MnStPaulFairBerrySnack" => (
            "studyStrawberry",
            ["storeHarvest", "storePreserves", "storeFlasks"],
        ),
        "MnStPaulFairFestivalMail" => (
            "studyLetterSeal",
            ["storeLetters", "storeWriting", "storePack"],
        ),
        "MnStPaulFairFoodHall" => (
            "studyPicnicBasket",
            ["storeBread", "storeHarvest", "storeFlasks"],
        ),
        "MnStPaulFairGardenStand" => (
            "studyTulipBud",
            ["storeFlowers", "storeSprig", "storeHarvest"],
        ),
        "MnStPaulLowertownCafe" => (
            "studyShelfTea",
            ["storeFlasks", "storeBread", "storePreserves"],
        ),
        "MnStPaulLowertownCrafts" => (
            "studySpoolThread",
            ["storeRolls", "storeChest", "storePack"],
        ),
        "MnStPaulMart" => (
            "studyCabinetKey",
            ["storePack", "storeFlasks", "storeChest"],
        ),
        "MnStPaulRiversideSupplies" => (
            "studyHarborSloop",
            ["storeLantern", "storePack", "storeRolls"],
        ),
        "MnStPaulWestSeventhBakery" => (
            "studyBakersLoaf",
            ["storeBread", "storePreserves", "storeBread"],
        ),
        _ => return Ok(()),
    };
    let palette = &art
        .public
        .get(map)
        .context("St. Paul shop palette")?
        .palette;
    let window = if map.starts_with("MnStPaulFair") {
        [
            "fieldView4x0A",
            "fieldView4x0B",
            "fieldView4x0C",
            "fieldView4x0D",
        ]
    } else {
        [
            "cityView4x0A",
            "cityView4x0B",
            "cityView4x0C",
            "cityView4x0D",
        ]
    };
    for (i, name) in window.into_iter().enumerate() {
        set(4 + i, 0, name, "timberPrint")?;
    }
    set(8, 0, sign, palette)?;
    set(9, 0, "chandelierNW", palette)?;
    set(10, 0, "chandelierNE", palette)?;
    // Enclose part of the back stock, leaving the featured goods in
    // open bays. The till and all three projecting counters stay visible.
    for (x, y) in [(0, 1), (4, 1), (8, 1), (0, 5), (4, 5), (6, 5), (8, 5)] {
        set(x, y, "marketBaseL", "timberOrchard")?;
        set(x + 1, y, "marketBaseR", "timberOrchard")?;
    }
    for (i, name) in [
        stock[0],
        "storeClear",
        stock[1],
        stock[2],
        "storeClear",
        "storeSprig",
    ]
    .into_iter()
    .enumerate()
    {
        set(4 + i, 4, name, "generalStore")?;
    }
    Ok(())
}
