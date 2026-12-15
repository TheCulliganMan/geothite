//! One choice on Ivy's line. The station and shelter crews handle their radios.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{dialogue, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring as native};

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    for id in pages.as_object().context("rescue conversations")?.keys() {
        let room = pack.data.maps.get_mut(id).context("rescue contact")?;
        dialogue(room, pages)?;
        match id.as_str() {
            "MnRochesterPokecenter1F" => clinic(room)?,
            "MnBoundaryWatersSurveyShelter" => shelter(room)?,
            _ => {}
        }
    }
    station(pack)
}

const WARNED: &str = "EVENT_MN_SERA_RADIO_SENT";
const HEARD: &str = "EVENT_MN_SERA_RADIO_REPORTED";

fn station(pack: &mut CompiledGamePack) -> Result<()> {
    let town = pack.data.maps.get_mut("MnStCloud").context("Sera")?;
    let scene = script(town, "MnArcSCScene")?;
    ensure!(
        scene.pop() == Some(c("sjump", &["MnSurveySeraSigns"])),
        "Sera's statement"
    );
    scene.extend([
        c("scall", &["MnSeraAtWindow"]),
        c("scall", &["MnSurveySeraSigns"]),
        c("sjump", &["MnSeraNext"]),
    ]);
    // Daybreak saves can be on either side of the reply. Speaking to
    // either person at the window finishes only the part still missing.
    finish_at_window(
        town,
        "MnArcSCAfter",
        "MnSeraAtWindow",
        "MnRefineSeraWaiting",
        "MnRefineSeraHandoffText",
        "MnRefineSeraHeardText",
    )?;
    retire(town, "MnRefineSeraHandoff")?;
    put(
        town,
        "MnSeraNext",
        vec![
            c("checkevent", &["EVENT_MN_HEADWATERS_REPORT"]),
            c("iftrue", &["MnArcSCEnd"]),
            c("checkevent", &["EVENT_MN_DEEP_BORE_MANIFEST_READ"]),
            c("iffalse", &["MnSeraAskMina"]),
            c("checkevent", &["EVENT_MN_HEADWATERS_READING"]),
            c("iftrue", &["MnSeraOfficer"]),
            c("checkevent", &["EVENT_MN_BRAINERD_REPORT"]),
            c("iftrue", &["MnSeraGauge"]),
            c("jumptext", &["MnSurveySeraNorthText"]),
        ],
    )?;
    for label in ["MnSeraAskMina", "MnSeraOfficer", "MnSeraGauge"] {
        put(town, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    let station = pack
        .data
        .maps
        .get_mut("MnStCloudStation")
        .context("clerk")?;
    finish_at_window(
        station,
        "MN_ST_CLOUD_STATION_CLERK",
        "MnClerkAtWindow",
        "MnSurveyClerkDone",
        "MnRefineRadioSentText",
        "MnRefineRadioRepeatText",
    )?;
    for old in [
        "MnRefineRadioDeclined",
        "MnRefineRadioDeclinedText",
        "MnRefineRadioOfferText",
        "MnRefineRadioRepeat",
    ] {
        retire(station, old)?;
    }
    Ok(())
}

fn finish_at_window(
    room: &mut MapModule,
    actor: &str,
    warning: &str,
    done: &str,
    first: &str,
    reply: &str,
) -> Result<()> {
    let rows = script(room, actor)?;
    let guard = rows
        .iter()
        .position(|row| row == &c("checkevent", &[WARNED]))
        .context("station radio check")?;
    rows.truncate(guard);
    rows.extend([
        c("checkevent", &[HEARD]),
        c("iftrue", &[done]),
        c("sjump", &[warning]),
    ]);
    let response = format!("{warning}Reply");
    let mut call = vec![c("checkevent", &[WARNED]), c("iftrue", &[&response])];
    call.extend(native::say(first));
    call.push(c("setevent", &[WARNED]));
    call.push(c("sjump", &[&response]));
    put(room, warning, call)?;
    let mut heard = native::say(reply);
    heard.extend([c("setevent", &[HEARD]), c("end", &[])]);
    put(room, &response, heard)
}

fn retire(room: &mut MapModule, label: &str) -> Result<()> {
    room.scripts
        .remove(label)
        .with_context(|| format!("retiring {label}"))?;
    room.script_text_bodies.remove(label);
    Ok(())
}

fn clinic(room: &mut MapModule) -> Result<()> {
    let directions = script(room, "MnOverhaulIvyNorth")?;
    directions.splice(
        0..0,
        [
            c("checkevent", &["EVENT_MN_REED_WORKER_RELEASED"]),
            c("iftrue", &["MnIvyRanger"]),
        ],
    );
    put(
        room,
        "MnIvyRanger",
        vec![c("jumptext", &["MnIvyRangerText"])],
    )?;
    for menu in ["Mic", "Code"] {
        for suffix in ["", "Header", "Options", "AskText"] {
            retire(room, &format!("MnLife{menu}{suffix}"))?;
        }
    }
    for old in ["Name", "Signal", "Twelve", "Wait"] {
        retire(room, &format!("MnLife{old}"))?;
        retire(room, &format!("MnLife{old}Text"))?;
    }
    let choices = script(room, "MnLifePhoneOptions")?;
    ensure!(choices.len() == 5, "Ivy's three ways to help");
    choices[2] = c("db", &["\"SHOUT IVER!@\""]);
    choices[3] = c("db", &["\"WHISTLE TWICE@\""]);
    let menu = script(room, "MnLifePhone")?;
    ensure!(
        menu.len() == 7 && menu[6] == c("sjump", &["MnLifeAssist"]),
        "Ivy takes the phone on B"
    );
    menu[4] = c("ifequal", &["1", "MnLifeFound"]);
    menu[5] = c("ifequal", &["2", "MnLifeEcho"]);
    Ok(())
}

fn shelter(room: &mut MapModule) -> Result<()> {
    // An old save can be between the battle and the radio. Either NPC
    // or the original receiver can finish the handoff on such a save.
    let radio = script(room, "MN_BOUNDARY_SURVEY_RECEIVER")?;
    let read = radio
        .iter()
        .position(|op| op == &c("writetext", &["MnArcLinkText"]))
        .context("skipper")?;
    let mut open = radio.split_off(read + 1);
    ensure!(
        radio.get(6) == Some(&c("opentext", &[]))
            && open.contains(&c("setevent", &["EVENT_MN_ARC_LINK_SENT"])),
        "radio handoff"
    );
    radio.truncate(6);
    radio.push(c("sjump", &["MnShelterBoat"]));
    let mut boat = native::say("MnArcLinkText");
    ensure!(
        open[0] == c("promptbutton", &[]) && open.ends_with(&[c("closetext", &[]), c("end", &[])]),
        "hatch sequence"
    );
    open.remove(0);
    open.truncate(open.len() - 2);
    boat.extend(open);
    boat.push(c("jumptext", &["MnArcLinkAfterText"]));
    put(room, "MnShelterBoat", boat)?;
    for (label, text) in [
        (
            "MnBoundarySurveyChiefAfter",
            "MnBoundarySurveyChiefAfterText",
        ),
        ("MnWayReadTimes", "MnWayReadTimesText"),
    ] {
        let speaker = script(room, label)?;
        ensure!(
            speaker.pop() == Some(c("jumptextfaceplayer", &[text])),
            "speaker {label}"
        );
        speaker.push(c("sjump", &["MnShelterBoat"]));
        retire(room, text)?;
    }
    for old in [
        "MnBoundarySurveyReceiverDeclined",
        "MnBoundarySurveyReceiverDeclinedText",
        "MnArcLinkReadyText",
        "MnBoundarySurveyReceiverReadyText",
        "MnBoundarySurveyReceiverRestoreText",
        "MnBoundarySurveyReceiverDoneText",
    ] {
        retire(room, old)?;
    }
    Ok(())
}
