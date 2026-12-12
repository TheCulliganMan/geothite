//! Let the player compare the reports and help Iver find the stairs.
//! Both choices rejoin the established scripts before their quest receipts.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::{
    CompiledGamePack, MapModule, northstar_dialogue_pages, northstar_journey_revision,
    northstar_lair_authoring, northstar_story_revision,
};

const SOURCE: &str = include_str!("../../../planning/minnesota/revisions/roll-call-v01/story.json");
const GUIDED: &str = "EVENT_MN_IVER_GUIDED";
const TAPPED: &str = "EVENT_MN_IVER_TAPPED";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Story {
    dialogue: Value,
    extras: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>,
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let story: Story = serde_json::from_str(SOURCE)?;
    northstar_dialogue_pages::install(pack)?;
    northstar_journey_revision::install_dialogue_section(pack, &story.dialogue)?;
    // Previous saves have neither flag. A silent tape must never infer that
    // an older player chose the hand just because TAPPED is unset.
    for flag in [GUIDED, TAPPED] {
        northstar_lair_authoring::flag(pack, flag)?;
    }
    ensure!(story.extras.len() == 3, "missing Roll Call scene");
    for (name, texts) in story.extras {
        let mut room = pack.data.maps.get(&name).context("Roll Call map")?.clone();
        for (label, pages) in texts {
            ensure!(
                label.starts_with("MnRoll") && !pack.data.map_scripts.contains_key(&label),
                "occupied Roll Call text {name}/{label}"
            );
            let body =
                authored_dialogue::compile(&pages).with_context(|| format!("{name}/{label}"))?;
            ensure!(
                room.scripts.insert(label.clone(), body).is_none(),
                "duplicate {label}"
            );
        }
        match name.as_str() {
            "MnBemidji" => comparison(&mut room)?,
            "MnBoundaryIntake" => rescue(&mut room)?,
            "MnMinneapolisDispatcherHouse" => recording(&mut room)?,
            _ => anyhow::bail!("unexpected Roll Call scene {name}"),
        }
        northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

fn add(room: &mut MapModule, label: &str, commands: Vec<Value>) -> Result<()> {
    ensure!(
        room.scripts
            .insert(label.into(), Value::Array(commands))
            .is_none(),
        "occupied script {}/{label}",
        room.id
    );
    Ok(())
}

fn insert_before(room: &mut MapModule, script: &str, anchor: &[Value], call: &str) -> Result<()> {
    let rows = room
        .scripts
        .get_mut(script)
        .and_then(Value::as_array_mut)
        .context("story program")?;
    let at = rows
        .windows(anchor.len())
        .position(|part| part == anchor)
        .with_context(|| format!("missing {script} cue for {call}"))?;
    rows.insert(at, command("scall", &[call]));
    Ok(())
}

fn comparison(room: &mut MapModule) -> Result<()> {
    // The original officer still checks for the Itasca reading, then signs
    // once and deals with the optional Mankato notebook after the comparison.
    insert_before(
        room,
        "MN_BEMIDJI_OFFICER",
        &[command("writetext", &["MnBemidjiComparisonText"])],
        "MnRollCompare",
    )?;
    add(
        room,
        "MnRollCompare",
        vec![
            command("writetext", &["MnRollCompareAskText"]),
            command("yesorno", &[]),
            command("iffalse", &["MnRollTrace"]),
            command("writetext", &["MnRollLightText"]),
            command("promptbutton", &[]),
            command("end", &[]),
        ],
    )?;
    add(
        room,
        "MnRollTrace",
        vec![
            command("writetext", &["MnRollTraceText"]),
            command("promptbutton", &[]),
            command("end", &[]),
        ],
    )
}

fn rescue(room: &mut MapModule) -> Result<()> {
    // Every roll call, even the pre-list branch, passes through this point.
    // Leave Kettlurk's release and the final crew acknowledgement in place.
    insert_before(
        room,
        "MnVerdigrimBypass",
        &[
            command("writetext", &["MnArcIntakeCrewText"]),
            command("waitbutton", &[]),
        ],
        "MnRollGuide",
    )?;
    add(
        room,
        "MnRollGuide",
        vec![
            command("writetext", &["MnRollGuideAskText"]),
            command("yesorno", &[]),
            command("iffalse", &["MnRollHand"]),
            command("writetext", &["MnRollTapText"]),
            command("promptbutton", &[]),
            command("setevent", &[TAPPED]),
            command("setevent", &[GUIDED]),
            command("end", &[]),
        ],
    )?;
    add(
        room,
        "MnRollHand",
        vec![
            command("writetext", &["MnRollHandText"]),
            command("promptbutton", &[]),
            command("setevent", &[GUIDED]),
            command("end", &[]),
        ],
    )
}

fn recording(room: &mut MapModule) -> Result<()> {
    // Return to the same consent decision on first listen and the fixed
    // ending on replay. Nobody has a second chance to air a private tape.
    insert_before(
        room,
        "MnBlueInterview",
        &[
            command("checkevent", &["EVENT_MN_TAPE_DECIDED"]),
            command("iftrue", &["MnBlueFinal"]),
        ],
        "MnRollMemory",
    )?;
    add(
        room,
        "MnRollMemory",
        vec![
            command("checkevent", &[GUIDED]),
            command("iffalse", &["MnRollMemoryEnd"]),
            command("checkevent", &[TAPPED]),
            command("iftrue", &["MnRollTapeTap"]),
            command("writetext", &["MnRollTapeHandText"]),
            command("promptbutton", &[]),
            command("end", &[]),
        ],
    )?;
    add(
        room,
        "MnRollTapeTap",
        vec![
            command("writetext", &["MnRollTapeTapText"]),
            command("promptbutton", &[]),
            command("end", &[]),
        ],
    )?;
    add(room, "MnRollMemoryEnd", vec![command("end", &[])])
}
