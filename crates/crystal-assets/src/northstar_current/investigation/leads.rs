//! Nearby leads are offered at the badge handoff, not when a traveler crosses a road.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{DATE, READING, REED, REPORT, RESCUED, RESTORED, SERA, SKETCH};
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_current::{put, script};
use crate::{CompiledGamePack, MapModule};

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let maps = &mut pack.data.maps;
    let mill = maps.get_mut("MnMinneapolisGym").context("Avrin")?;
    let reward = handoff(mill, "MnMinneapolisGymLeaderReward")?;
    reward.extend([
        c("checkevent", &[RESCUED]),
        c("iffalse", &["MnBadgeAvrinDispatch"]),
        c("checkevent", &[SKETCH]),
        c("iffalse", &["MnSurveyAvrinSketch"]),
        c("checkevent", &[DATE]),
        c("iffalse", &["MnBadgeAvrinMina"]),
        c("end", &[]),
    ]);
    reminder(mill, "MnSurveyAvrinSketch")?;
    let hall = maps.get_mut("MnStPaulGym").context("Brannic")?;
    let reward = handoff(hall, "MnStPaulGymLeaderReward")?;
    reward.extend([
        c("checkevent", &[SKETCH]),
        c("iffalse", &["MnSurveyBrannicLost"]),
        c("checkevent", &[DATE]),
        c("iffalse", &["MnBadgeBrannicMina"]),
        c("checkevent", &[SERA]),
        c("iffalse", &["MnSurveyBrannicSera"]),
        c("end", &[]),
    ]);
    reminder(hall, "MnSurveyBrannicLost")?;
    reminder(hall, "MnSurveyBrannicSera")?;
    let wind = maps.get_mut("MnStCloudGym").context("Saven")?;
    let reward = handoff(wind, "MnStCloudGymLeaderReward")?;
    reward.extend([
        c("checkevent", &[SKETCH]),
        c("iffalse", &["MnSurveySavenEllis"]),
        c("checkevent", &[REED]),
        c("iffalse", &["MnSurveySavenMina"]),
        c("checkevent", &[SERA]),
        c("iffalse", &["MnSurveySavenSera"]),
        c("checkevent", &[DATE]),
        c("iffalse", &["MnSurveySavenMina"]),
        c("end", &[]),
    ]);
    reminder(wind, "MnSurveySavenEllis")?;
    reminder(wind, "MnSurveySavenMina")?;
    reminder(wind, "MnSurveySavenSera")?;
    let station = maps.get_mut("MnStCloudStation").context("station clerk")?;
    let clerk = script(station, "MN_ST_CLOUD_STATION_CLERK")?;
    let pending = clerk
        .iter()
        .position(|op| op == &c("checkevent", &[SERA]))
        .context("station radio unlock")?;
    ensure!(clerk.get(pending + 1) == Some(&c("iffalse", &["MnRefineRadioClerkOrdinary"])));
    clerk[pending + 1] = c("iffalse", &["MnSurveyClerkCheck"]);
    reminder(station, "MnSurveyClerkDone")?;
    put(
        station,
        "MnSurveyClerkCheck",
        vec![
            c("checkevent", &["EVENT_MN_DRILL_STOPPED"]),
            c("iftrue", &["MnRefineRadioClerkOrdinary"]),
            c("checkevent", &[REED]),
            c("iffalse", &["MnRefineRadioClerkOrdinary"]),
            c("jumptext", &["MnSurveyClerkSeraText"]),
        ],
    )?;
    ranger(maps.get_mut("MnBrainerd").context("Brainerd ranger")?)
}

// Leave the reward, full bag and repeat branches intact. The previously
// signed report also covers saves that finished before the witnesses existed.
fn handoff<'a>(room: &'a mut MapModule, key: &str) -> Result<&'a mut Vec<Value>> {
    put(room, &format!("{key}Done"), vec![c("end", &[])])?;
    let rows = script(room, key)?;
    ensure!(
        rows.ends_with(&[c("closetext", &[]), c("end", &[])])
            && rows.iter().any(|row| row["command"] == "giveitem"),
        "unexpected badge handoff {key}"
    );
    rows.pop();
    for event in [REPORT, RESTORED] {
        rows.extend([
            c("checkevent", &[event]),
            c("iftrue", &[&format!("{key}Done")]),
        ]);
    }
    Ok(rows)
}

fn reminder(room: &mut MapModule, label: &str) -> Result<()> {
    put(room, label, vec![c("jumptext", &[&format!("{label}Text")])])
}

fn ranger(room: &mut MapModule) -> Result<()> {
    // Give the dates in either order. The original Surf receipt and retry
    // handle both encounters, including a full bag or an HM already owned.
    let rows = script(room, "MN_BRAINERD_RANGER")?;
    let offer = rows
        .iter_mut()
        .find(|row| **row == c("writetext", &["MN_BRAINERD_RANGERText"]))
        .context("first meeting on the pier")?;
    *offer = c("scall", &["MnSurveyRangerDate"]);
    put(
        room,
        "MnSurveyRangerDate",
        vec![
            c("checkevent", &[READING]),
            c("iftrue", &["MnSurveyRangerEarly"]),
            c("writetext", &["MN_BRAINERD_RANGERText"]),
            c("end", &[]),
        ],
    )?;
    put(
        room,
        "MnSurveyRangerEarly",
        vec![c("writetext", &["MnSurveyRangerEarlyText"]), c("end", &[])],
    )?;
    let rows = script(room, "MnBrainerdRangerRepeat")?;
    let reply = rows.last().context("return to the pier")?;
    ensure!(*reply == c("jumptextfaceplayer", &["MnBrainerdRangerRepeatText"]));
    let before = rows.len() - 1;
    rows.splice(
        before..before,
        [
            c("checkevent", &[READING]),
            c("iftrue", &["MnSurveyRangerReturn"]),
        ],
    );
    reminder(room, "MnSurveyRangerReturn")
}
