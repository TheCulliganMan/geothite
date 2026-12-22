//! Sales floors share the installed checkout but stock different goods.
//! Leave registers, clerk sight lines, aisle widths and side stairs intact.

use anyhow::{Context, Result};

use super::{Collection, Interior};

enum Display {
    Goods([&'static str; 3]),
    FlowerBench,
    CoffeeBar,
}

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
    let (sign, display) = match map {
        "MnStPaulFairGardenStand" => ("studyTulipBud", Display::FlowerBench),
        "MnStPaulLowertownCafe" => ("studyShelfTea", Display::CoffeeBar),
        "MnStPaulFairBerrySnack" => (
            "studyStrawberry",
            Display::Goods(["storeHarvest", "storePreserves", "storeFlasks"]),
        ),
        "MnStPaulFairFestivalMail" => (
            "studyLetterSeal",
            Display::Goods(["storeLetters", "storeWriting", "storePack"]),
        ),
        "MnStPaulFairFoodHall" => (
            "studyPicnicBasket",
            Display::Goods(["storeBread", "storeHarvest", "storeFlasks"]),
        ),
        "MnStPaulLowertownCrafts" => (
            "studySpoolThread",
            Display::Goods(["storeRolls", "storeChest", "storePack"]),
        ),
        "MnStPaulMart" => (
            "studyCabinetKey",
            Display::Goods(["storePack", "storeFlasks", "storeChest"]),
        ),
        "MnStPaulRiversideSupplies" => (
            "studyHarborSloop",
            Display::Goods(["storeLantern", "storePack", "storeRolls"]),
        ),
        "MnStPaulWestSeventhBakery" => (
            "studyBakersLoaf",
            Display::Goods(["storeBread", "storePreserves", "storeBread"]),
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
    let garden = matches!(display, Display::FlowerBench);
    let finish = if garden {
        "timberOrchard"
    } else {
        "timberPrint"
    };
    for (i, name) in window.into_iter().enumerate() {
        set(4 + i, 0, name, finish)?;
    }
    set(8, 0, sign, palette)?;
    if garden {
        set(9, 0, "woodView2x0A", finish)?;
        set(10, 0, "woodView2x0B", finish)?;
    } else {
        set(9, 0, "chandelierNW", palette)?;
        set(10, 0, "chandelierNE", palette)?;
    }
    // Enclose part of the back stock, leaving the featured goods in
    // open bays. The till and all three projecting counters stay visible.
    for (x, y) in [(0, 1), (4, 1), (8, 1), (0, 5)] {
        set(x, y, "marketBaseL", "timberOrchard")?;
        set(x + 1, y, "marketBaseR", "timberOrchard")?;
    }
    // Both rows of the island are solid. Keep the cashier aisle at x=3
    // and the crosswalk at x=10 clear all the way to the back wall.
    match display {
        Display::FlowerBench => {
            set(0, 4, "storeFlowers", "generalStore")?;
            set(1, 4, "storeSprig", "generalStore")?;
            // Tall terracotta pots frame the lower, slatted flower bench.
            for (x, crown, pot) in [
                (4, "gardenFrond", "gardenUrn"),
                (9, "gardenFrondR", "gardenUrnR"),
            ] {
                set(x, 4, crown, "marketOak")?;
                set(x, 5, pot, "marketOak")?;
            }
            let flowers = [
                "troughpotrose",
                "troughpotdaisy",
                "troughpotiris",
                "troughpotleaf",
            ];
            for (i, name) in flowers.into_iter().enumerate() {
                set(5 + i, 4, name, "timberOrchard")?;
                set(5 + i, 5, "gardenPlanter", "marketOak")?;
            }
        }
        Display::CoffeeBar => {
            // Order at the ticket pad by the till. Three stools tuck
            // under the bar on the south face of the original shelving.
            set(2, 3, "cafeOrder", "marketOak")?;
            set(0, 4, "storeBread", "generalStore")?;
            set(1, 4, "cafeCup", "marketOak")?;
            for x in [4, 6, 8] {
                let drink = if x == 6 { "storeClear" } else { "cafeCup" };
                let plate = if x == 4 { "storeClear" } else { "storeBread" };
                set(x, 4, drink, "marketOak")?;
                set(x + 1, 4, plate, "generalStore")?;
                set(x, 5, "cafeStool", "marketOak")?;
                set(x + 1, 5, "cafeApron", "marketOak")?;
            }
        }
        Display::Goods([a, b, c]) => {
            let stock = [a, "storeClear", b, c, "storeClear", "storeSprig"];
            for (i, name) in stock.into_iter().enumerate() {
                set(4 + i, 4, name, "generalStore")?;
            }
            for x in [4, 6, 8] {
                set(x, 5, "marketBaseL", "timberOrchard")?;
                set(x + 1, 5, "marketBaseR", "timberOrchard")?;
            }
        }
    }
    Ok(())
}
