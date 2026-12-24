//! Signal drill aboard the North Bell and the captain's wind-up boat.
//! These use only normal field scripts, with no entry callback or battle.
use std::collections::BTreeMap;

use crate::trainer_rematches::command as c;
use serde_json::{Value, json};

const FIRST: &str = "EVENT_MN_DULUTH_SIGNAL_GOLD";
const SECOND: &str = "EVENT_MN_DULUTH_SIGNAL_RED";
const COAT: &str = "EVENT_MN_DULUTH_SIGNAL_COAT";
const GLOVE: &str = "EVENT_MN_DULUTH_NELL_MITTEN";
const KEY: &str = "EVENT_MN_DULUTH_NELL_KEY";
const TAG: &str = "EVENT_MN_DULUTH_NELL_TAG";

pub(super) fn install(scripts: &mut BTreeMap<String, Value>) {
    for r in super::ROOMS {
        for &(_, _, _, id) in r.people {
            if id != "MnManorKeeper" {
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

    // Either clue can be found first. The toy points toward the missing one.
    scripts.insert(
        "MnManorKeeper".into(),
        json!([
            c("checkevent", &[TAG]),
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
            c("checkevent", &[GLOVE]),
            c("iffalse", &["MnManorCold"]),
            c("checkevent", &[KEY]),
            c("iffalse", &["MnManorWind"]),
            c("giveitem", &["SPELL_TAG", "1"]),
            c("iffalse", &["MnManorFull"]),
            c("setevent", &[TAG]),
            c("jumptext", &["MnManorPrizeText"])
        ]),
    );
}
