//! Saved visits, small favors and gifts from Minnesota's workshops.
//! Set item flags after handoff so a full pack can be retried.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::northstar::workshops::{self, WORKSHOPS};
use serde_json::{Value, json};

use crate::GameDataSet;
use crate::trainer_rematches::command;

const SAMPLE: &str = "EVENT_MN_MILL_SODA_SAMPLE";
const LEARNED: &str = "EVENT_MN_RIGGING_LOOP_LEARNED";
const ROPE: &str = "EVENT_MN_RIGGING_LOOP_ROPE";

const ASKED: &str = "EVENT_MN_NEL_MITTEN";
const PINNED: &str = "EVENT_MN_NEL_PINNED";
const RETURNED: &str = "EVENT_MN_NEL_REUNITED";
const BOW: &str = "EVENT_MN_IDA_BOW";

pub(super) fn install(
    data: &mut GameDataSet,
    mut pages: BTreeMap<String, Value>,
    paired: bool,
) -> Result<()> {
    let flags = &mut data.story_event_script_constants;
    let mut next = flags.global.iter()
        .chain(flags.maps.values().flatten())
        .filter(|(key, _)| key.starts_with("EVENT_"))
        .map(|(_, value)| *value)
        .max()
        .context("workshop event table")?;
    for key in [
        SAMPLE, LEARNED, ROPE, ASKED, PINNED, RETURNED, BOW,
        LEFT_TAPPED, RIGHT_TAPPED, MATCHED, SHARED, super::road_house::DATE,
    ] {
        if !flags.global.contains_key(key) {
            next += 1;
            ensure!(next <= i64::from(u16::MAX), "no event space for {key}");
            flags.global.insert(key.into(), next);
        }
    }

    for shop in WORKSHOPS {
        if let Some((_, id)) = workshops::display(shop.room) {
            pages.insert(id.into(), json!([command("jumptext", &[&format!("{id}Text")])]));
        }
    }
    for id in ["MnChimeKey", "MnPressBasket", "MnBottleRack", "MnLampGlass", "MnMillMap", "MnSpliceCoil", "MnWorkroomFull",
               "MnBottleAgain", "MnMillerFlow", "MnSpliceBegin", "MnSpliceAfter",
               "MnPianoKeys", "MnSupperMenu", "MnHatBrim", "MnKilnVisit", "MnKilnAfter",
               "MnKilnPacked", "MnKilnBrushes"] {
        pages.insert(id.into(), json!([command("jumptext", &[&format!("{id}Text")])]));
    }
    for id in [
        "MnBottleCap", "MnLampBench", "MnLampWick", "MnMillDust", "MnChimeClock",
        "MnChimeGuest", "MnPressCider", "MnPressPicker", "MnSupperCook", "MnSupperPrint",
        "MnPianoNeighbor", "MnPianoDancer", "MnLostChild",
    ] {
        pages.insert(id.into(), json!([command("jumptextfaceplayer", &[&format!("{id}Text")])]));
    }
    pages.insert("MnBottleFizz".into(), json!([
        command("faceplayer", &[]),
        command("checkevent", &[SAMPLE]),
        command("iftrue", &["MnBottleAgain"]),
        command("opentext", &[]),
        command("writetext", &["MnBottleFizzText"]),
        command("yesorno", &[]),
        command("iffalse", &["MnBottlePass"]),
        command("closetext", &[]),
        command("verbosegiveitem", &["SODA_POP", "1"]),
        command("iffalse", &["MnWorkroomFull"]),
        command("setevent", &[SAMPLE]),
        command("end", &[]),
    ]));
    pages.insert("MnBottlePass".into(), json!([
        command("writetext", &["MnBottlePassText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("end", &[]),
    ]));
    pages.insert("MnMiller".into(), json!([
        command("faceplayer", &[]),
        command("checkevent", &["EVENT_MN_ICE_CAPTIVE_RESCUED"]),
        command("iftrue", &["MnMillerFlow"]),
        command("jumptext", &["MnMillerText"]),
    ]));
    pages.insert("MnSpliceLesson".into(), json!([
        command("faceplayer", &[]),
        command("opentext", &[]),
        command("writetext", &["MnSpliceLessonText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("setevent", &[LEARNED]),
        command("end", &[]),
    ]));
    pages.insert("MnSpliceTug".into(), json!([
        command("faceplayer", &[]),
        command("checkevent", &[ROPE]),
        command("iftrue", &["MnSpliceAfter"]),
        command("checkevent", &[LEARNED]),
        command("iffalse", &["MnSpliceBegin"]),
        command("opentext", &[]),
        command("writetext", &["MnSpliceTugText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("verbosegiveitem", &["ESCAPE_ROPE", "1"]),
        command("iffalse", &["MnWorkroomFull"]),
        command("setevent", &[ROPE]),
        command("end", &[]),
    ]));
    pottery(&mut pages);
    super::road_house::script(&mut pages);
    if paired {
        mitten_trip(&mut pages);
    } else {
        // A custom pack may retain only one end of the route.
        for id in ["MnLostKeeper", "MnHatMaker"] {
            pages.insert(id.into(), json!([command("jumptextfaceplayer", &[&format!("{id}Text")])]));
        }
        pages.insert("MnMittenTray".into(), json!([command("jumptext", &["MnMittenTrayText"])]));
        pages.insert("MnHatKid".into(), json!([command("jumptextfaceplayer", &["MnHatWarmText"])]));
    }
    for (label, body) in pages {
        data.map_scripts.entry(label).or_insert(body);
    }
    Ok(())
}

const LEFT_TAPPED: &str = "EVENT_MN_POTTERY_LEFT";
const RIGHT_TAPPED: &str = "EVENT_MN_POTTERY_RIGHT";
const MATCHED: &str = "EVENT_MN_POTTERY_MATCH";
const SHARED: &str = "EVENT_MN_POTTERY_JUICE";

/// Both samples must be heard. The printer describes each sound so playing
/// with audio off, or using a text-only client, leaves the same clues.
fn pottery(pages: &mut BTreeMap<String, Value>) {
    for (label, sound, flag, done) in [
        ("MnKilnLeft", "SFX_GLASS_TING", LEFT_TAPPED, "MnKilnPacked"),
        ("MnKilnRight", "SFX_BUMP", RIGHT_TAPPED, "MnKilnBrushes"),
    ] {
        pages.insert(label.into(), json!([
            command("checkevent", &[MATCHED]),
            command("iftrue", &[done]),
            command("playsound", &[sound]),
            command("setevent", &[flag]),
            command("jumptext", &[&format!("{label}Text")]),
        ]));
    }
    pages.insert("MnKilnPotter".into(), json!([
        command("faceplayer", &[]),
        command("checkevent", &[MATCHED]),
        command("iftrue", &["MnKilnVisit"]),
        command("checkevent", &[LEFT_TAPPED]),
        command("iffalse", &["MnKilnStart"]),
        command("checkevent", &[RIGHT_TAPPED]),
        command("iffalse", &["MnKilnStart"]),
        command("opentext", &[]),
        command("writetext", &["MnKilnAskText"]),
        command("yesorno", &[]),
        command("iffalse", &["MnKilnRetry"]),
        command("writetext", &["MnKilnClearText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("setevent", &[MATCHED]),
        command("end", &[]),
    ]));
    pages.insert("MnKilnStart".into(), json!([command("jumptext", &["MnKilnPotterText"])]));
    pages.insert("MnKilnRetry".into(), json!([
        command("writetext", &["MnKilnTryText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("clearevent", &[LEFT_TAPPED]),
        command("clearevent", &[RIGHT_TAPPED]),
        command("end", &[]),
    ]));
    pages.insert("MnKilnKid".into(), json!([
        command("faceplayer", &[]),
        command("checkevent", &[SHARED]),
        command("iftrue", &["MnKilnAfter"]),
        command("checkevent", &[MATCHED]),
        command("iftrue", &["MnKilnOffer"]),
        command("jumptext", &["MnKilnKidText"]),
    ]));
    pages.insert("MnKilnOffer".into(), json!([
        command("opentext", &[]),
        command("writetext", &["MnKilnShareText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("verbosegiveitem", &["BERRY_JUICE", "1"]),
        command("iffalse", &["MnWorkroomFull"]),
        command("setevent", &[SHARED]),
        command("end", &[]),
    ]));
}

/// The mitten is a story prop. Its ride on the player's sleeve takes no
/// inventory slot. The bow can be claimed later if the pack is full.
fn mitten_trip(pages: &mut BTreeMap<String, Value>) {
    for (label, text) in [
        ("MnMittenEmpty", "MnMittenEmptyText"),
        ("MnMittenRoad", "MnMittenRoadText"),
        ("MnHatWarm", "MnHatWarmText"),
        ("MnTrayLook", "MnMittenTrayText"),
        ("MnHatStory", "MnHatMakerText"),
        ("MnLostBrollies", "MnLostKeeperText"),
    ] {
        pages.insert(label.into(), json!([command("jumptext", &[text])]));
    }
    pages.insert("MnHatKid".into(), json!([
        command("faceplayer", &[]),
        command("checkevent", &[RETURNED]),
        command("iftrue", &["MnHatWarm"]),
        command("checkevent", &[PINNED]),
        command("iffalse", &["MnHatRequest"]),
        command("opentext", &[]),
        command("writetext", &["MnHatFoundText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("setevent", &[RETURNED]),
        command("end", &[]),
    ]));
    pages.insert("MnHatRequest".into(), json!([
        command("setevent", &[ASKED]),
        command("jumptext", &["MnHatKidText"]),
    ]));
    pages.insert("MnMittenTray".into(), json!([
        command("checkevent", &[PINNED]),
        command("iftrue", &["MnMittenEmpty"]),
        command("checkevent", &[ASKED]),
        command("iffalse", &["MnTrayLook"]),
        command("opentext", &[]),
        command("writetext", &["MnMittenTrayText"]),
        command("waitbutton", &[]),
        command("writetext", &["MnMittenTripText"]),
        command("yesorno", &[]),
        command("iffalse", &["MnMittenNo"]),
        command("writetext", &["MnMittenTakeText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("setevent", &[PINNED]),
        command("end", &[]),
    ]));
    pages.insert("MnMittenNo".into(), json!([
        command("writetext", &["MnMittenLeaveText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("end", &[]),
    ]));
    pages.insert("MnLostKeeper".into(), json!([
        command("faceplayer", &[]),
        command("checkevent", &[RETURNED]),
        command("iftrue", &["MnLostBrollies"]),
        command("checkevent", &[PINNED]),
        command("iftrue", &["MnMittenRoad"]),
        command("checkevent", &[ASKED]),
        command("iftrue", &["MnMittenTray"]),
        command("jumptext", &["MnLostKeeperText"]),
    ]));
    pages.insert("MnHatMaker".into(), json!([
        command("faceplayer", &[]),
        command("checkevent", &[BOW]),
        command("iftrue", &["MnHatStory"]),
        command("checkevent", &[RETURNED]),
        command("iffalse", &["MnHatStory"]),
        command("opentext", &[]),
        command("writetext", &["MnHatGiftText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("verbosegiveitem", &["PINK_BOW", "1"]),
        command("iffalse", &["MnWorkroomFull"]),
        command("setevent", &[BOW]),
        command("end", &[]),
    ]));
}
