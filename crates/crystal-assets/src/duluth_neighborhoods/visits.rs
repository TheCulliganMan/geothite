//! Signal drill aboard the North Bell and the captain's wind-up boat.
//! The mansion announces its quest on arrival and persists each chapter.
use std::collections::BTreeMap;

use crate::trainer_rematches::command as c;
use serde_json::{Value, json};

const FIRST: &str = "EVENT_MN_DULUTH_SIGNAL_GOLD";
const SECOND: &str = "EVENT_MN_DULUTH_SIGNAL_RED";
const COAT: &str = "EVENT_MN_DULUTH_SIGNAL_COAT";
const GLOVE: &str = "EVENT_MN_DULUTH_NELL_MITTEN";
const KEY: &str = "EVENT_MN_DULUTH_NELL_KEY";
const TAG: &str = "EVENT_MN_DULUTH_NELL_TAG";
const INTRO: &str = "EVENT_MN_DULUTH_NELL_INTRO";
const GALLERY: &str = "EVENT_MN_DULUTH_NELL_GALLERY";
const ATTIC: &str = "EVENT_MN_DULUTH_NELL_ATTIC";
const RESOLVED: &str = "EVENT_MN_DULUTH_NELL_REUNITED";

pub(super) fn install(scripts: &mut BTreeMap<String, Value>) {
    for r in super::ROOMS {
        for &(_, _, _, id) in r.people {
            if !matches!(id, "MnManorKeeper" | "MnManorAtticSpirit") {
                scripts.insert(
                    id.into(),
                    json!([c("jumptextfaceplayer", &[&format!("{id}Text")])]),
                );
            }
        }
    }
    for id in [
        "MnBellHatch",
        "MnBellChart",
        "MnBellWheel",
        "MnBellShelf",
        "MnManorPortrait",
        "MnBellDone",
        "MnBellFull",
        "MnManorKeys",
        "MnManorWheel",
        "MnManorCold",
        "MnManorWind",
        "MnManorQuiet",
        "MnManorFull",
    ] {
        scripts.insert(id.into(), json!([c("jumptext", &[&format!("{id}Text")])]));
    }
    // Preserve the completed drill on a full Pack. Retry the final
    // switch to collect the coat without replaying the first two steps.
    scripts.insert(
        "MnBellGold".into(),
        json!([
            c("checkevent", &[COAT]),
            c("iftrue", &["MnBellDone"]),
            c("clearevent", &[SECOND]),
            c("setevent", &[FIRST]),
            c("jumptext", &["MnBellFirstText"])
        ]),
    );
    scripts.insert(
        "MnBellRed".into(),
        json!([
            c("checkevent", &[COAT]),
            c("iftrue", &["MnBellDone"]),
            c("checkevent", &[FIRST]),
            c("iffalse", &["MnBellReset"]),
            c("clearevent", &[FIRST]),
            c("setevent", &[SECOND]),
            c("jumptext", &["MnBellSecondText"])
        ]),
    );
    scripts.insert(
        "MnBellGreen".into(),
        json!([
            c("checkevent", &[COAT]),
            c("iftrue", &["MnBellDone"]),
            c("checkevent", &[SECOND]),
            c("iffalse", &["MnBellReset"]),
            c("giveitem", &["METAL_COAT", "1"]),
            c("iffalse", &["MnBellFull"]),
            c("setevent", &[COAT]),
            c("clearevent", &[SECOND]),
            c("jumptext", &["MnBellPrizeText"])
        ]),
    );
    scripts.insert(
        "MnBellReset".into(),
        json!([
            c("clearevent", &[FIRST]),
            c("clearevent", &[SECOND]),
            c("jumptext", &["MnBellWrongText"])
        ]),
    );

    // Automatic, short arrival scenes put the objective on screen even
    // if the player does not talk to the keeper. No essential hidden notes.
    for (script, flag, text) in [
        ("MnManorArrival", INTRO, "MnManorArrivalText"),
        (
            "MnManorGalleryArrival",
            GALLERY,
            "MnManorGalleryArrivalText",
        ),
        ("MnManorAtticArrival", ATTIC, "MnManorAtticArrivalText"),
    ] {
        scripts.insert(
            script.into(),
            json!([
                c("checkevent", &[TAG]),
                c("iftrue", &["MnManorEnd"]),
                c("checkevent", &[RESOLVED]),
                c("iftrue", &["MnManorEnd"]),
                c("checkevent", &[flag]),
                c("iftrue", &["MnManorEnd"]),
                c("opentext", &[]),
                c("writetext", &[text]),
                c("waitbutton", &[]),
                c("closetext", &[]),
                c("setevent", &[flag]),
                c("end", &[]),
            ]),
        );
    }
    scripts.insert("MnManorEnd".into(), json!([c("end", &[])]));
    for (callback, actor) in [
        ("MnManorHallObjects", "MnManorHallSpirit"),
        ("MnManorGalleryObjects", "MnManorGallerySpirit"),
        ("MnManorAtticObjects", "MnManorAtticSpirit"),
    ] {
        let hide = format!("{callback}Hide");
        let mut show = vec![
            c("checkevent", &[TAG]),
            c("iftrue", &[&hide]),
            c("checkevent", &[RESOLVED]),
            c("iftrue", &[&hide]),
            c("appear", &[actor]),
        ];
        let mut vanish = vec![c("disappear", &[actor])];
        if callback == "MnManorAtticObjects" {
            show.push(c("appear", &["MnManorBoatSpirit"]));
            vanish.push(c("disappear", &["MnManorBoatSpirit"]));
        }
        show.push(c("endcallback", &[]));
        vanish.push(c("endcallback", &[]));
        scripts.insert(callback.into(), Value::Array(show));
        scripts.insert(hide, Value::Array(vanish));
    }

    // Two keepsakes, both explicitly named by the keeper and the apparitions.
    scripts.insert(
        "MnManorKeeper".into(),
        json!([
            c("checkevent", &[TAG]),
            c("iftrue", &["MnManorAfter"]),
            c("checkevent", &[RESOLVED]),
            c("iftrue", &["MnManorAfter"]),
            c("jumptextfaceplayer", &["MnManorKeeperText"])
        ]),
    );
    scripts.insert(
        "MnManorAfter".into(),
        json!([c("jumptextfaceplayer", &["MnManorAfterText"])]),
    );
    scripts.insert(
        "MnManorOrgan".into(),
        json!([
            c("checkevent", &[GLOVE]),
            c("iftrue", &["MnManorKeys"]),
            c("setevent", &[GLOVE]),
            c("jumptext", &["MnManorOrganText"])
        ]),
    );
    scripts.insert(
        "MnManorModel".into(),
        json!([
            c("checkevent", &[KEY]),
            c("iftrue", &["MnManorWheel"]),
            c("setevent", &[KEY]),
            c("jumptext", &["MnManorModelText"])
        ]),
    );
    scripts.insert(
        "MnManorToy".into(),
        json!([
            c("checkevent", &[TAG]),
            c("iftrue", &["MnManorQuiet"]),
            c("checkevent", &[RESOLVED]),
            c("iftrue", &["MnManorClaim"]),
            c("checkevent", &[GLOVE]),
            c("iffalse", &["MnManorCold"]),
            c("checkevent", &[KEY]),
            c("iffalse", &["MnManorWind"]),
            c("opentext", &[]),
            c("writetext", &["MnManorFinaleText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            // The attic apparition actually joins its companion at the boat.
            // The reward is a separate, retryable receipt.
            c(
                "applymovement",
                &["MnManorAtticSpirit", "MnManorSpiritApproach"]
            ),
            c(
                "applymovement",
                &["MnManorBoatSpirit", "MnManorBoatApproach"]
            ),
            c("disappear", &["MnManorAtticSpirit"]),
            c("disappear", &["MnManorBoatSpirit"]),
            c("setevent", &[RESOLVED]),
            c("sjump", &["MnManorClaim"])
        ]),
    );
    scripts.insert(
        "MnManorSpiritApproach".into(),
        json!([c("step", &["LEFT"]), c("step_end", &[])]),
    );
    scripts.insert(
        "MnManorBoatApproach".into(),
        json!([c("step", &["DOWN"]), c("step_end", &[])]),
    );
    scripts.insert(
        "MnManorAtticSpirit".into(),
        json!([
            c("checkevent", &[GLOVE]),
            c("iffalse", &["MnManorCold"]),
            c("checkevent", &[KEY]),
            c("iffalse", &["MnManorWind"]),
            c("jumptextfaceplayer", &["MnManorAtticSpiritText"])
        ]),
    );
    scripts.insert(
        "MnManorClaim".into(),
        json!([
            c("giveitem", &["SPELL_TAG", "1"]),
            c("iffalse", &["MnManorFull"]),
            c("setevent", &[TAG]),
            c("jumptext", &["MnManorPrizeText"])
        ]),
    );
}
