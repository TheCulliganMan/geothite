//! Passport activities and a wind-reading ring toss at the State Fair.

#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{choice, dialogue, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, SpecialRoutineRule, northstar_grandstand};

const GROUNDS: &str = "MnStateFairgrounds";
const BARN: &str = "MnFairBarn";
const DAIRY: &str = "MnFairDairy";

pub(super) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    ensure!(
        pack.data
            .special_routines
            .insert("MnFairRingToss".into(), SpecialRoutineRule::default())
            .is_none(),
        "ring toss already registered"
    );
    northstar_grandstand::install(pack, &story["grandstand_dialogue"])?;
    for name in [BARN, DAIRY, GROUNDS, "MnFairGrandstand"] {
        let map = pack.data.maps.get_mut(name).context("Fair stop")?;
        dialogue(map, &story["beacon_fair"])?;
        match name {
            BARN => {
                stamp(map, "MnFairBarnVolunteer", "BARN", "MnBrush", "MnBrushDone")?;
                choice(
                    map,
                    "MnBrush",
                    "MnFairBarnVolunteerText",
                    &[("BRUSH TAIL", "MnBrushHint"), ("BRUSH NECK", "MnBrushDone")],
                    "MnBrushStop",
                )?;
                retry(map, "MnBrushHint", "MnBrush")
            }
            DAIRY => {
                stamp(
                    map,
                    "MnFairDairyDemonstrator",
                    "DAIRY",
                    "MnTray",
                    "MnTrayDone",
                )?;
                choice(
                    map,
                    "MnTray",
                    "MnFairDairyDemonstratorText",
                    &[("CHILL TRAY", "MnTrayDone"), ("WARM TRAY", "MnTrayHint")],
                    "MnTrayStop",
                )?;
                retry(map, "MnTrayHint", "MnTray")
            }
            GROUNDS => {
                map.scripts.remove("MnFairPrizeClerkText");
                quiz(map)?;
                toss(map)
            }
            _ => Ok(()),
        }?;
    }
    Ok(())
}

// Keep each original repeat check. Returning visitors keep every earned stamp.
fn stamp(map: &mut MapModule, staff: &str, kind: &str, start: &str, win: &str) -> Result<()> {
    let event = format!("EVENT_MN_FAIR_{kind}_STAMP");
    let rows = script(map, staff)?;
    ensure!(
        rows.get(1) == Some(&c("checkevent", &[&event]))
            && rows.get(3) == Some(&c("opentext", &[])),
        "changed stamp desk {staff}"
    );
    rows.truncate(4);
    rows.push(c("sjump", &[start]));
    let text = if kind == "MIDWAY" {
        "MnFairQuizCorrectText".to_owned()
    } else {
        format!("{staff}StampText")
    };
    finish(map, &format!("{start}Stop"))?;
    put(
        map,
        win,
        vec![
            c("setevent", &[&event]),
            c("writetext", &[&text]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )
}

fn finish(map: &mut MapModule, label: &str) -> Result<()> {
    put(
        map,
        label,
        vec![
            c("writetext", &[&format!("{label}Text")]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )
}

fn retry(map: &mut MapModule, hint: &str, question: &str) -> Result<()> {
    put(
        map,
        hint,
        vec![
            c("writetext", &[&format!("{hint}Text")]),
            c("promptbutton", &[]),
            c("sjump", &[question]),
        ],
    )
}

fn quiz(map: &mut MapModule) -> Result<()> {
    stamp(
        map,
        "MnFairMidwayHost",
        "MIDWAY",
        "MnFairMaterial",
        "MnFairQuizDone",
    )?;
    choice(
        map,
        "MnFairMaterial",
        "MnFairQuizQuestionText",
        &[
            ("CLAY", "MnFairQuizHint"),
            ("ICE", "MnFairQuizHint"),
            ("BUTTER", "MnFairWho"),
        ],
        "MnFairMaterialStop",
    )?;
    choice(
        map,
        "MnFairWho",
        "MnFairMidwayHostText",
        &[
            ("BUTTERMUSE", "MnFairWhoHint"),
            ("OATLET", "MnFairQuizDone"),
        ],
        "MnFairMaterialStop",
    )?;
    map.scripts.remove("MnFairQuizHint");
    retry(map, "MnFairQuizHint", "MnFairMaterial")?;
    retry(map, "MnFairWhoHint", "MnFairWho")
}

fn toss(map: &mut MapModule) -> Result<()> {
    const WON: &str = "EVENT_MN_FAIR_GAME_PRIZE";
    const PENDING: &str = "EVENT_MN_FAIR_GAME_PENDING";

    // Preserve unclaimed corn from previous visits, including imported saves.
    *script(map, "MnFairGameHost")? = vec![
        c("faceplayer", &[]),
        c("opentext", &[]),
        c("checkevent", &[WON]),
        c("iftrue", &["MnFairGameRepeat"]),
        c("checkevent", &[PENDING]),
        c("iftrue", &["MnFairGameAward"]),
        c("writetext", &["MnFairGameInviteText"]),
        c("sjump", &["MnFairPlay"]),
    ];
    *script(map, "MnFairGameRepeat")? = vec![
        c("writetext", &["MnFairGameRepeatText"]),
        c("sjump", &["MnFairPlay"]),
    ];
    for label in [
        "MnFairGameMiss",
        "MnFairGameMissText",
        "MnFairGameHostText",
        "MnFairGameEnd",
    ] {
        map.scripts.remove(label);
    }
    put(
        map,
        "MnFairPlay",
        vec![
            c("yesorno", &[]),
            c("iffalse", &["MnFairGameEnd"]),
            c("closetext", &[]),
            c("special", &["MnFairRingToss"]),
            c("opentext", &[]),
            c("iffalse", &["MnFairGameEnd"]),
            c("checkevent", &[WON]),
            c("iftrue", &["MnFairPracticeWin"]),
            c("setevent", &[PENDING]),
            c("sjump", &["MnFairGameAward"]),
        ],
    )?;
    finish(map, "MnFairPracticeWin")?;
    finish(map, "MnFairGameEnd")
}
