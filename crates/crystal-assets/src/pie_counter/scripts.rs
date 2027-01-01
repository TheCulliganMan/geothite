//! Native menus use the same validated script choices in every client.
use anyhow::Result;
use crystal_core::northstar::pies::{Flavor, Pie};

use crate::runtime_script_authoring::{choice, command as c, put, scene_text, text};
use crate::{GameDataSet, MapModule};

use super::ROOM;

pub(super) fn install(data: &mut GameDataSet) -> Result<()> {
    let Some(mut room) = data.maps.get(ROOM).cloned() else { return Ok(()) };
    if !room.scripts.contains_key("MN_SHORE_BAKER") || room.scripts.contains_key("MnBakeCounter") {
        return Ok(());
    }
    // Keep the original slice script intact, including in-flight purchases.
    room.scripts.clear();
    for label in ["MnBakeHelloText", "MnBakeLessonText", "MnBakeTeachText"] {
        scene_text(&mut room, label)?;
    }
    put(&mut room, "MnBakeCounter", vec![
        c("faceplayer", &[]), c("opentext", &[]), c("sjump", &["MnBakeHome"]),
    ])?;
    put(&mut room, "MnBakeExit", vec![c("closetext", &[]), c("end", &[])])?;
    put(&mut room, "MnBakeSlice", vec![
        c("closetext", &[]), c("sjump", &["MN_SHORE_BAKER"]),
    ])?;
    choice(&mut room, "MnBakeHome", "MnBakeHelloText", &[
        ("SLICE 350", "MnBakeSlice"), ("BAKE PIES", "MnBakeMenu"),
        ("RECIPE BOOK", "MnBakeBook"), ("FREE LESSON", "MnBakeLesson"),
    ], "MnBakeExit")?;
    menu(&mut room, "MnBakeMenu", "ONE PIE PER SET", &[
        ("MIX TWO", "MnBakeFirst0"), ("HOUSE PIES", "MnBakeHouse0"),
        ("FAVORITES", "MnBakeFavorites"), ("BERRY SWAP", "MnBakeOut0"),
    ], "MnBakeHome")?;
    menu(&mut room, "MnBakeBook", "PIE IRON", &[
        ("BERRY GUIDE", "MnBakeGuide0"), ("HOUSE PIES", "MnBakeHouse0"),
        ("BAKING TIPS", "MnBakeTips"), ("BACK", "MnBakeHome"),
    ], "MnBakeHome")?;
    for (label, body, next) in [
        ("MnBakeLesson", "MnBakeLessonText", "MnBakeSample"),
        ("MnBakeTips", "MnBakeTeachText", "MnBakeBook"),
        ("MnBakeCard", "MnBakeCardText", "MnBakeGuide0"),
        ("MnBakePreview", "MnBakePreviewText", "MnBakeBatch"),
        ("MnBakeResult", "MnBakeResultText", "MnBakeHome"),
        ("MnBakeReceipt", "MnBakeReceiptText", "MnBakeConfirm"),
        ("MnBakeExchange", "MnBakeExchangeText", "MnBakeTrade"),
        ("MnBakeSaved", "MnBakeSavedText", "MnBakeMenu"),
    ] {
        if !room.scripts.contains_key(body) {
            text(&mut room, body, &["PIE IRON"]);
        }
        put(&mut room, label, vec![c("writetext", &[body]), c("promptbutton", &[]), c("sjump", &[next])])?;
    }
    menu(&mut room, "MnBakeSample", "FREE SWEET PIE", &[
        ("TAKE PIE", "MnBakeResult"), ("BACK", "MnBakeHome"),
    ], "MnBakeHome")?;
    menu(&mut room, "MnBakeBatch", "BATCH SIZE", &[
        ("REVIEW ORDER", "MnBakeReceipt"), ("ONE MORE", "MnBakeBatch"),
        ("MAX / ONE", "MnBakeBatch"), ("SAVE RECIPE", "MnBakeSave"),
    ], "MnBakeMenu")?;
    menu(&mut room, "MnBakeConfirm", "CONFIRM ORDER?", &[
        ("BAKE", "MnBakeResult"), ("BACK", "MnBakeBatch"),
    ], "MnBakeBatch")?;
    menu(&mut room, "MnBakeTrade", "CHAMPION EXCHANGE", &[
        ("ADD FRUIT", "MnBakeIn0"), ("TRADE", "MnBakeResult"),
        ("START OVER", "MnBakeOut0"), ("BACK", "MnBakeMenu"),
    ], "MnBakeMenu")?;
    for (label, dest) in [("MnBakeSave", "MnBakeSaved"), ("MnBakeFavorites", "MnBakePreview")] {
        menu(&mut room, label, "RECIPE SLOTS", &[
            ("SLOT 1", dest), ("SLOT 2", dest), ("SLOT 3", dest),
        ], "MnBakeMenu")?;
    }
    for (prefix, title, target, back) in [
        ("First", "FIRST BERRY", "MnBakeSecond0", "MnBakeMenu"),
        ("Second", "SECOND BERRY", "MnBakePreview", "MnBakeFirst0"),
        ("Guide", "FIELD GUIDE", "MnBakeCard", "MnBakeBook"),
        ("Out", "RECEIVE ONE", "MnBakeExchange", "MnBakeMenu"),
        ("In", "OFFER ONE", "MnBakeExchange", "MnBakeTrade"),
        ("House", "HOUSE RECIPES", "MnBakePreview", "MnBakeMenu"),
    ] {
        for page in 0..3 {
            let start = page * 3;
            let label = format!("MnBake{prefix}{page}");
            let mut picks = Vec::new();
            for i in start..(start + 3).min(8) {
                if prefix == "House" {
                    let name = Pie::HOUSE[i].0.name.trim_end_matches(" PIE");
                    picks.push((name, target.to_owned()));
                    continue;
                }
                let flavor = Flavor::ALL[i];
                let list = format!("MnBake{prefix}Fruit{i}");
                let choices = flavor.fruit().map(|b| (b.name(), target));
                menu(&mut room, &list, flavor.label(), &choices, &label)?;
                picks.push((flavor.label(), list));
            }
            picks.push(("MORE", format!("MnBake{prefix}{}", (page + 1) % 3)));
            let options = picks.iter().map(|(name, next)| (*name, next.as_str())).collect::<Vec<_>>();
            menu(&mut room, &label, title, &options, back)?;
        }
    }
    data.install_town_scripts(ROOM, room.scripts.into_iter().collect())
}

fn menu(room: &mut MapModule, label: &str, prompt: &str, options: &[(&str, &str)], back: &str) -> Result<()> {
    let body = format!("{label}Text");
    text(room, &body, &[prompt]);
    choice(room, label, &body, options, back)
}
