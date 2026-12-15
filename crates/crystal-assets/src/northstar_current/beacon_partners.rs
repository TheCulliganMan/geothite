//! Give the current party a role in the investigation and rescue.
//! These interludes run inside open text windows. The caller retains all
//! movement, story gates, rewards, and responsibility for closing the window.

#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{choice, dialogue, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::minnesota_runtime_policy::field_partner;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring};

const CELL: &str = "EVENT_MN_PARTNER_CELL";
const BANK: &str = "EVENT_MN_PARTNER_BANK";
const LADDER: &str = "EVENT_MN_PARTNER_LADDER";
const ROPE: &str = "EVENT_MN_PARTNER_ROPE";

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    for id in pages.as_object().context("Beacon dialogue")?.keys() {
        let room = pack.data.maps.get_mut(id).context("missing Beacon map")?;
        dialogue(room, pages).with_context(|| format!("Beacon dialogue in {id}"))?;
    }
    for event in [CELL, BANK, LADDER, ROPE] {
        northstar_lair_authoring::flag(pack, event)?;
    }
    let maps = &mut pack.data.maps;
    let office = maps
        .get_mut("MnMinneapolisDispatchOffice")
        .context("dispatch")?;
    help(office, "MnAssistCell", CELL)?;
    before(
        office,
        "MnMPCellLatch",
        c("writetext", &["MnMPCellReleaseText"]),
        "MnAssistCell",
    )?;

    let lake = maps.get_mut("MnLakeItasca").context("Itasca")?;
    help(lake, "MnAssistBank", BANK)?;
    let bank = script(lake, "MnSurveyBank")?;
    ensure!(bank.first() == Some(&c("writetext", &["MnSurveyBankText"])));
    bank.insert(0, c("scall", &["MnAssistBank"]));
    let town = maps.get_mut("MnBemidji").context("field officer")?;
    reminders(town, "MnBankEvidence", &[(BANK, "MnBankWitnessText")])?;
    before(
        town,
        "MN_BEMIDJI_OFFICER",
        c("writetext", &["MnBemidjiComparisonText"]),
        "MnBankEvidence",
    )?;

    let core = maps.get_mut("MnIronDrillCore").context("mine ladder")?;
    // Find Finn by the two knocks Sera taught the player. A wrong guess
    // gets a useful observation, and B takes the safe manual route.
    help(core, "MnAssistLadder", LADDER)?;
    choice(
        core,
        "MnFindFinn",
        "MnFindFinnText",
        &[
            ("TWO KNOCKS", "MnAnswerFinn"),
            ("STEADY TICK", "MnFindPump"),
            ("ASK PARTNER", "MnAssistLadder"),
        ],
        "MnAssistLadderAlone",
    )?;
    put(
        core,
        "MnFindPump",
        vec![
            c("writetext", &["MnFindPumpText"]),
            c("promptbutton", &[]),
            c("sjump", &["MnFindFinn"]),
        ],
    )?;
    reply(core, "MnAnswerFinn", "MnAnswerFinnText", None)?;
    before(
        core,
        "MnNDrillStop",
        c("writetext", &["MnFinnLadderText"]),
        "MnFindFinn",
    )?;

    let intake = maps.get_mut("MnBoundaryIntake").context("intake")?;
    help(intake, "MnAssistRope", ROPE)?;
    before(
        intake,
        "MnLifeRope",
        c("checkevent", &["EVENT_MN_WHISTLED_TO_IVER"]),
        "MnAssistRope",
    )?;
    reminders(
        intake,
        "MnCrewThanks",
        &[(LADDER, "MnCrewLadderText"), (ROPE, "MnCrewRopeText")],
    )?;
    before(
        intake,
        "MnVerdigrimBypass",
        c("writetext", &["MnArcIntakeReedExitText"]),
        "MnCrewThanks",
    )?;

    let hall = maps.get_mut("MnLeagueHallOfFame").context("Hall of Fame")?;
    reminders(
        hall,
        "MnPartnerHonors",
        &[
            (CELL, "MnHonorCellText"),
            (BANK, "MnHonorBankText"),
            (LADDER, "MnHonorLadderText"),
            (ROPE, "MnHonorRopeText"),
        ],
    )?;
    before(
        hall,
        "MnElyRecordVictory",
        c("writetext", &["MnElyRecordText"]),
        "MnPartnerHonors",
    )
}

fn before(room: &mut MapModule, caller: &str, anchor: Value, scene: &str) -> Result<()> {
    let rows = script(room, caller)?;
    let index = rows
        .iter()
        .position(|row| row == &anchor)
        .with_context(|| format!("missing {anchor} in {caller}"))?;
    rows.insert(index, c("scall", &[scene]));
    Ok(())
}

fn reply(room: &mut MapModule, scene: &str, label: &str, event: Option<&str>) -> Result<()> {
    ensure!(room.scripts.contains_key(label), "missing {label}");
    let mut rows = vec![c("writetext", &[label]), c("promptbutton", &[])];
    if let Some(event) = event {
        rows.push(c("setevent", &[event]));
    }
    rows.push(c("end", &[]));
    put(room, scene, rows)
}

// A native text_ram insertion keeps nicknames in the normal printer on all
// clients. For older saves the speaker's name alone still introduces the note.
fn address_partner(room: &mut MapModule, label: &str, variable: &str) -> Result<()> {
    let lines = script(room, label)?;
    let prefix = lines[0]["args"][0]
        .as_str()
        .and_then(|line| line.strip_prefix('"'))
        .and_then(|line| line.strip_suffix("{name}\""))
        .with_context(|| format!("missing partner name in {label}"))?;
    let width = if variable == field_partner::PREVIEW {
        12
    } else {
        10
    };
    ensure!(
        prefix.len() + width <= 18,
        "partner line too long in {label}"
    );
    let first = if prefix.is_empty() { "@" } else { prefix };
    lines[0] = c("text", &[&format!("\"{first}\"")]);
    lines.insert(1, c("text_ram", &[variable]));
    Ok(())
}

fn help(room: &mut MapModule, scene: &str, event: &str) -> Result<()> {
    let alone = format!("{scene}Alone");
    let mut rows = Vec::new();
    // The mine menu already asks whether to involve a partner.
    if event != LADDER {
        rows.extend([
            c("writetext", &[&format!("{scene}AskText")]),
            c("yesorno", &[]),
            c("iffalse", &[&alone]),
        ]);
    }
    let variable = event.replacen("EVENT_", "VAR_", 1);
    let pick = format!("{scene}Choose");
    let prompt = format!("{pick}Text");
    let confirm = format!("{scene}Send");
    let advance = format!("{scene}Next");
    address_partner(room, &prompt, field_partner::PREVIEW)?;
    choice(
        room,
        &pick,
        &prompt,
        &[
            ("SEND", &confirm),
            ("NEXT PARTNER", &advance),
            ("GO ALONE", &alone),
        ],
        &alone,
    )?;
    put(
        room,
        &advance,
        vec![c("readvar", &[field_partner::NEXT]), c("sjump", &[&pick])],
    )?;
    rows.extend([
        c("readvar", &[field_partner::FIRST]),
        c("ifequal", &["1", &pick]),
        c("sjump", &[&confirm]),
    ]);
    put(room, scene, rows)?;
    let mut rows = vec![c("readvar", &[&variable])];
    let rest = format!("{scene}Rest");
    rows.push(c("ifequal", &["0", &rest]));
    reply(room, &rest, &format!("{rest}Text"), None)?;
    for (index, (_, suffix)) in field_partner::ROLES.iter().enumerate() {
        let branch = format!("{scene}{suffix}");
        let label = format!("{branch}Text");
        address_partner(room, &label, &variable)?;
        rows.push(c("ifequal", &[&(index + 1).to_string(), &branch]));
        reply(room, &branch, &label, Some(event))?;
    }
    rows.push(c("sjump", &[&alone]));
    reply(room, &alone, &format!("{alone}Text"), None)?;
    put(room, &confirm, rows)
}

// Each check has its own return address. Reading one note or skipping it
// both resume at the next check, with the caller's text window still open.
fn reminders(room: &mut MapModule, scene: &str, events: &[(&str, &str)]) -> Result<()> {
    let mut rows = Vec::new();
    for (event, label) in events {
        address_partner(room, label, &event.replacen("EVENT_", "VAR_", 1))?;
        let branch = format!("{scene}{label}");
        let check = format!("{branch}Check");
        rows.push(c("scall", &[&check]));
        put(
            room,
            &check,
            vec![
                c("checkevent", &[event]),
                c("iftrue", &[&branch]),
                c("end", &[]),
            ],
        )?;
        reply(room, &branch, label, None)?;
    }
    rows.push(c("end", &[]));
    put(room, scene, rows)
}
