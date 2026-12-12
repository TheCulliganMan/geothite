//! The three midway games and the family picture at the end of the fair.
mod grounds;
mod pavers;

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring, northstar_story_revision};

const GROUNDS: &str = "MnStateFairgrounds";
const FAMILY: &str = "EVENT_MN_FAIR_FAMILY";
const WINS: [&str; 3] = [
    "EVENT_MN_FAIR_ROAST",
    "EVENT_MN_FAIR_HERD",
    "EVENT_MN_FAIR_SKY",
];

#[derive(Deserialize)]
struct Story {
    afterglow_dialogue: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>,
}

pub(crate) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let mut story: Story =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let mut map = pack
        .data
        .maps
        .get(GROUNDS)
        .context("missing State Fair")?
        .clone();
    northstar_lair_authoring::flag(pack, FAMILY)?;
    for flag in WINS {
        northstar_lair_authoring::flag(pack, flag)?;
        northstar_lair_authoring::flag(pack, &format!("{flag}_GOLD"))?;
    }
    for (label, pages) in story
        .afterglow_dialogue
        .remove(GROUNDS)
        .context("State Fair pages")?
    {
        if label.starts_with("MnGlow") {
            ensure!(
                !map.scripts.contains_key(&label) && !pack.data.map_scripts.contains_key(&label),
                "occupied {label}"
            );
        } else {
            ensure!(
                map.script_text_bodies.contains_key(&label),
                "unknown speaker {label}"
            );
        }
        map.scripts.insert(
            label.clone(),
            authored_dialogue::compile(&pages).with_context(|| label)?,
        );
    }
    ensure!(
        story.afterglow_dialogue.is_empty(),
        "unexpected fair dialogue map"
    );
    for (actor, flag, reaction) in [
        ("MnFairMazeGuest052", WINS[0], "MnGlowRoast"),
        ("MnFairBarnExplorer", WINS[1], "MnGlowHerd"),
        ("MnFairMazeGuest070", WINS[2], "MnGlowSky"),
        ("MnFairMazeGuest071", WINS[2], "MnGlowHat"),
        ("MnFairMazeGuest025", WINS[1], "MnGlowBow"),
        ("MnFairMazeGuest026", WINS[0], "MnGlowChair"),
        ("MnFairMazeGuest147", FAMILY, "MnGlowGate"),
        ("MnFairMazeGuest110", FAMILY, "MnGlowMom"),
    ] {
        let before = format!("{actor}Text");
        let script = map
            .scripts
            .get_mut(actor)
            .with_context(|| format!("missing {actor}"))?;
        ensure!(
            script
                .as_array()
                .is_some_and(|rows| rows.as_slice() == [c("jumptextfaceplayer", &[&before])]),
            "changed speaker {actor}"
        );
        *script = Value::Array(vec![
            c("faceplayer", &[]),
            c("checkevent", &[flag]),
            c("iftrue", &[reaction]),
            c("jumptext", &[&before]),
        ]);
        add(
            &mut map,
            reaction,
            vec![c("jumptext", &[&format!("{reaction}Text")])],
        )?;
    }
    pavers::install(pack)?;
    grounds::install(pack, &mut map)?;
    portrait(&mut map)?;
    northstar_story_revision::publish(pack, map)
}

fn add(map: &mut MapModule, name: &str, commands: Vec<Value>) -> Result<()> {
    ensure!(
        map.scripts
            .insert(name.to_owned(), Value::Array(commands))
            .is_none(),
        "occupied branch {name}"
    );
    Ok(())
}

fn portrait(map: &mut MapModule) -> Result<()> {
    let original = map
        .scripts
        .get_mut("MnFairBalloonKid")
        .and_then(Value::as_array_mut)
        .context("missing balloon child")?;
    ensure!(
        original.first() == Some(&c("faceplayer", &[])),
        "balloon child script changed"
    );
    // Retain all three original branches until each attraction is complete.
    let routes = original.split_off(1);
    for flag in WINS.into_iter().chain(["EVENT_MN_FAIR_ENCORE"]) {
        original.extend([c("checkevent", &[flag]), c("iffalse", &["MnGlowOriginal"])]);
    }
    original.extend([
        c("checkevent", &[FAMILY]),
        c("iftrue", &["MnGlowReturn"]),
        c("opentext", &[]),
        c("writetext", &["MnGlowInviteText"]),
        c("yesorno", &[]),
        c("iffalse", &["MnGlowLater"]),
        c("playsound", &["SFX_GLASS_TING"]),
        c("writetext", &["MnGlowPhotoText"]),
        c("promptbutton", &[]),
        c("waitsfx", &[]),
        c("setevent", &[FAMILY]),
        c("writetext", &["MnGlowKeepText"]),
        c("promptbutton", &[]),
        c("closetext", &[]),
        c("end", &[]),
    ]);
    add(map, "MnGlowOriginal", routes)?;
    add(
        map,
        "MnGlowLater",
        vec![
            c("writetext", &["MnGlowLaterText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    add(
        map,
        "MnGlowReturn",
        vec![c("jumptext", &["MnGlowReturnText"])],
    )
}
