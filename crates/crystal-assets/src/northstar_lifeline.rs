//! Iver's call, the dispatcher who put him through, and the rope at the intake.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, gym_scripts, northstar_friend,
    northstar_journey_revision, northstar_lair_authoring, northstar_story_revision,
};

const NAME: &str = "EVENT_MN_CALLED_IVER";
const SIGNAL: &str = "EVENT_MN_WHISTLED_TO_IVER";
const CLINIC: &str = "MnRochesterPokecenter1F";
const OFFICE: &str = "MnMinneapolisDispatchOffice";
const INTAKE: &str = "MnBoundaryIntake";

#[derive(Deserialize)]
struct Story {
    lifeline: Scenes,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenes {
    dialogue: Value,
    extra: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>,
    menus: BTreeMap<String, [String; 3]>,
}

fn scenes() -> Result<Scenes> {
    let story: Story =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    Ok(story.lifeline)
}

/// Adds the playable mine call and rescue to both Curtain editions.
///
/// # Errors
/// Rejects unrelated parents, conflicting scripts, invalid pages or menus,
/// or an update that differs between the two hosted composition paths.
pub fn build_northstar_lifeline(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let story = scenes()?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::CURTAIN,
        24,
        "northstar-lifeline-v1",
        |pack| install(pack, &story),
    )
}

fn install(pack: &mut CompiledGamePack, story: &Scenes) -> Result<()> {
    northstar_journey_revision::install_dialogue_section(pack, &story.dialogue)?;
    for event in [NAME, SIGNAL] {
        northstar_lair_authoring::flag(pack, event)?;
    }
    for id in [CLINIC, OFFICE, INTAKE] {
        let mut room = pack.data.maps.get(id).context(id)?.clone();
        for (label, pages) in story.extra.get(id).context(id)? {
            ensure!(
                label.starts_with("MnLife") && !pack.data.map_scripts.contains_key(label),
                "occupied dialogue {id}/{label}"
            );
            let body =
                authored_dialogue::compile(pages).with_context(|| format!("{id}/{label}"))?;
            ensure!(
                room.scripts.insert(label.clone(), body).is_none(),
                "duplicate {label}"
            );
        }
        match id {
            CLINIC => clinic(&mut room, story)?,
            OFFICE => office(&mut room)?,
            _ => intake(&mut room, story)?,
        }
        gym_scripts::finish(pack, &mut room)?;
        northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

fn put(room: &mut MapModule, label: &str, commands: Vec<Value>) -> Result<()> {
    ensure!(
        room.scripts
            .insert(label.to_owned(), Value::Array(commands))
            .is_none(),
        "occupied scene {label}"
    );
    Ok(())
}

fn script<'a>(room: &'a mut MapModule, key: &str) -> Result<&'a mut Vec<Value>> {
    room.scripts
        .get_mut(key)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing {key}"))
}

// These menus share the open text window. Keep the prompt on one page and
// the optional handoff last. Back gives Ivy the same role as asking her.
fn choice(room: &mut MapModule, story: &Scenes, root: &str, targets: [&str; 3]) -> Result<()> {
    let prompt = format!("{root}AskText");
    let labels = story.menus.get(root).context("rescue options")?;
    ensure!(
        story.extra[&room.id]
            .get(&prompt)
            .is_some_and(|pages| pages.len() == 1),
        "expected one prompt page at {root}"
    );
    let header = format!("{root}Header");
    let data = format!("{root}Options");
    put(
        room,
        &header,
        vec![
            c("db", &["MENU_BACKUP_TILES"]),
            c("menu_coords", &["0", "0", "18", "8"]),
            c("dw", &[&data]),
            c("db", &["1"]),
        ],
    )?;
    let mut options = vec![c("db", &["STATICMENU_CURSOR"]), c("db", &["3"])];
    for label in labels {
        ensure!(
            (1..=15).contains(&label.len())
                && label.bytes().all(|b| b.is_ascii_uppercase() || b == b' '),
            "invalid menu option {root}/{label}"
        );
        options.push(c("db", &[&format!("\"{label}@\"")]));
    }
    put(room, &data, options)?;
    put(
        room,
        root,
        vec![
            c("writetext", &[&prompt]),
            c("loadmenu", &[&header]),
            c("verticalmenu", &[]),
            c("closewindow", &[]),
            c("ifequal", &["1", targets[0]]),
            c("ifequal", &["2", targets[1]]),
            c("sjump", &[targets[2]]),
        ],
    )
}

fn reply(room: &mut MapModule, label: &str, next: &str) -> Result<()> {
    put(
        room,
        label,
        vec![
            c("writetext", &[&format!("{label}Text")]),
            c("promptbutton", &[]),
            c("sjump", &[next]),
        ],
    )
}

fn clinic(room: &mut MapModule, story: &Scenes) -> Result<()> {
    // Keep the delivery guard and its original receipt. No input branch
    // should leave an undelivered chart or give the player two phone calls.
    let rows = script(room, "MN_ROCHESTER_RECIPIENT")?;
    ensure!(
        rows.ends_with(&[
            c("writetext", &["MnRCDeliveryText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("setevent", &["EVENT_MN_DELIVERED_ROCHESTER_PARCEL"]),
            c("end", &[]),
        ]),
        "expected Ivy's delivery"
    );
    let receipt = rows.split_off(rows.len() - 3);
    rows.push(c("sjump", &["MnLifePhone"]));
    choice(
        room,
        story,
        "MnLifePhone",
        ["MnLifeName", "MnLifeSignal", "MnLifeAssist"],
    )?;
    choice(
        room,
        story,
        "MnLifeMic",
        ["MnLifeTwelve", "MnLifeFound", "MnLifeAssist"],
    )?;
    choice(
        room,
        story,
        "MnLifeCode",
        ["MnLifeWait", "MnLifeEcho", "MnLifeAssist"],
    )?;
    reply(room, "MnLifeName", "MnLifeMic")?;
    reply(room, "MnLifeTwelve", "MnLifeMic")?;
    reply(room, "MnLifeSignal", "MnLifeCode")?;
    reply(room, "MnLifeWait", "MnLifeCode")?;
    for (label, event) in [
        ("MnLifeFound", Some(NAME)),
        ("MnLifeEcho", Some(SIGNAL)),
        ("MnLifeAssist", None),
    ] {
        let mut branch = vec![
            c("writetext", &[&format!("{label}Text")]),
            c("promptbutton", &[]),
        ];
        if let Some(event) = event {
            branch.push(c("setevent", &[event]));
        }
        branch.push(c("sjump", &["MnLifeCut"]));
        put(room, label, branch)?;
    }
    let mut cut = vec![c("writetext", &["MnLifeCutText"]), c("promptbutton", &[])];
    cut.extend(receipt);
    put(room, "MnLifeCut", cut)
}

// Leave the lock, the power switch and the departure in their original
// order. Ellis only recognizes a call the player actually took.
fn office(room: &mut MapModule) -> Result<()> {
    let rows = script(room, "MnMPCellLatch")?;
    let desk = rows
        .iter()
        .position(|op| op == &c("writetext", &["MnFlowEllisAtDeskText"]))
        .context("Ellis at the desk")?;
    rows.insert(desk, c("scall", &["MnLifeDesk"]));
    put(
        room,
        "MnLifeDesk",
        vec![
            c("checkevent", &[NAME]),
            c("iftrue", &["MnLifeDeskName"]),
            c("checkevent", &[SIGNAL]),
            c("iftrue", &["MnLifeDeskSignal"]),
            c("end", &[]),
        ],
    )?;
    for label in ["MnLifeDeskName", "MnLifeDeskSignal"] {
        put(
            room,
            label,
            vec![
                c("writetext", &[&format!("{label}Text")]),
                c("promptbutton", &[]),
                c("end", &[]),
            ],
        )?;
    }
    Ok(())
}

fn intake(room: &mut MapModule, story: &Scenes) -> Result<()> {
    let rows = script(room, "MnVerdigrimBypass")?;
    let count = rows
        .iter()
        .position(|op| op == &c("scall", &["MnBlueStairs"]))
        .context("crew roll call")?;
    rows.insert(count, c("scall", &["MnLifeRope"]));
    // Imported saves and players who handed Ivy the phone can still hear
    // Iver speak. Do not invent a previous meeting or a whistle code.
    put(
        room,
        "MnLifeRope",
        vec![
            c("opentext", &[]),
            c("writetext", &["MnLifeRopeText"]),
            c("promptbutton", &[]),
            c("checkevent", &[SIGNAL]),
            c("iftrue", &["MnLifeHold"]),
            c("checkevent", &[NAME]),
            c("iftrue", &["MnLifeCall"]),
            c("sjump", &["MnLifeOld"]),
        ],
    )?;
    choice(
        room,
        story,
        "MnLifeBoot",
        ["MnLifeTug", "MnLifeLift", "MnLifeHelp"],
    )?;
    choice(
        room,
        story,
        "MnLifeBeat",
        ["MnLifeEarly", "MnLifeReady", "MnLifeHelp"],
    )?;
    choice(
        room,
        story,
        "MnLifePull",
        ["MnLifeHaul", "MnLifeAgain", "MnLifeHelp"],
    )?;
    for (label, next) in [
        ("MnLifeCall", "MnLifeBoot"),
        ("MnLifeOld", "MnLifeBoot"),
        ("MnLifeTug", "MnLifeBoot"),
        ("MnLifeLift", "MnLifeHaul"),
        ("MnLifeHold", "MnLifeBeat"),
        ("MnLifeEarly", "MnLifeBeat"),
        ("MnLifeReady", "MnLifePull"),
        ("MnLifeAgain", "MnLifePull"),
    ] {
        reply(room, label, next)?;
    }
    for label in ["MnLifeHelp", "MnLifeHaul"] {
        put(
            room,
            label,
            vec![
                c("writetext", &[&format!("{label}Text")]),
                c("waitbutton", &[]),
                c("closetext", &[]),
                c("end", &[]),
            ],
        )?;
    }
    Ok(())
}
