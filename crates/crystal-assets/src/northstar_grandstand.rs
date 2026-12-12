//! The Last Note, a player-paced call and response in the State Fair Grandstand.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring, northstar_story_revision};

const FIDDLE: &str = "EVENT_MN_FAIR_FIDDLE";
const CHORUS: &str = "EVENT_MN_FAIR_CHORUS";
const ENCORE: &str = "EVENT_MN_FAIR_ENCORE";
const DUET: &str = "EVENT_MN_FAIR_DUET";
const CARD: &str = "EVENT_MN_FAIR_PRIZE_CLAIMED";

#[derive(Deserialize)]
struct Story {
    grandstand_dialogue: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>,
}

/// Adds the show without changing actor slots, terrain, or prize scripts.
/// Fails on changed speaker bindings, invalid pages or occupied event names.
pub(crate) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let story: Story =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    for flag in [FIDDLE, CHORUS, ENCORE, DUET] {
        northstar_lair_authoring::flag(pack, flag)?;
    }
    for (name, lines) in story.grandstand_dialogue {
        let mut map = pack
            .data
            .maps
            .get(&name)
            .with_context(|| format!("missing {name}"))?
            .clone();
        for (label, pages) in lines {
            let new = label.starts_with("MnGrand");
            ensure!(
                if new {
                    !map.scripts.contains_key(&label) && !pack.data.map_scripts.contains_key(&label)
                } else {
                    map.script_text_bodies.contains_key(&label)
                },
                "unexpected fair label {name}/{label}"
            );
            let body =
                authored_dialogue::compile(&pages).with_context(|| format!("{name}/{label}"))?;
            map.scripts.insert(label, body);
        }
        match name.as_str() {
            "MnFairGrandstand" => stage(&mut map)?,
            "MnStateFairgrounds" => crowd(&mut map)?,
            "MnFairBarn" | "MnFairDairy" => {}
            _ => anyhow::bail!("unexpected fair location {name}"),
        }
        northstar_story_revision::publish(pack, map)?;
    }
    Ok(())
}

fn add(map: &mut MapModule, label: &str, rows: Vec<Value>) -> Result<()> {
    ensure!(
        map.scripts
            .insert(label.into(), Value::Array(rows))
            .is_none(),
        "occupied fair branch {label}"
    );
    Ok(())
}

fn speaker(map: &mut MapModule, name: &str, rows: Vec<Value>) -> Result<()> {
    let body = map
        .scripts
        .get_mut(name)
        .with_context(|| format!("fair speaker {name}"))?;
    ensure!(
        body.as_array()
            .is_some_and(|commands| commands.as_slice()
                == [c("jumptextfaceplayer", &[&format!("{name}Text")])]),
        "changed speaker {name}"
    );
    *body = Value::Array(rows);
    Ok(())
}

fn question(text: &str, yes: &str, no: &str) -> Vec<Value> {
    vec![
        c("writetext", &[text]),
        c("yesorno", &[]),
        c("iffalse", &[no]),
        c("sjump", &[yes]),
    ]
}

fn stage(map: &mut MapModule) -> Result<()> {
    for (actor, flag, sound, after) in [
        (
            "MnFairFolkPerformer",
            FIDDLE,
            "SFX_4_NOTE_DITTY",
            "MnGrandFiddleAfter",
        ),
        ("MnFairRangeChorus", CHORUS, "SFX_SING", "MnGrandChoirAfter"),
    ] {
        speaker(
            map,
            actor,
            vec![
                c("faceplayer", &[]),
                c("checkevent", &[ENCORE]),
                c("iftrue", &[after]),
                c("opentext", &[]),
                c("playsound", &[sound]),
                c("writetext", &[&format!("{actor}Text")]),
                c("promptbutton", &[]),
                c("waitsfx", &[]),
                c("setevent", &[flag]),
                c("closetext", &[]),
                c("end", &[]),
            ],
        )?;
        add(map, after, vec![c("jumptext", &[&format!("{after}Text")])])?;
    }
    speaker(
        map,
        "MnFairShowHost",
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[ENCORE]),
            c("iftrue", &["MnGrandReplay"]),
            c("checkevent", &[FIDDLE]),
            c("iftrue", &["MnGrandCheckChoir"]),
            c("checkevent", &[CHORUS]),
            c("iftrue", &["MnGrandFindFiddle"]),
            c("jumptext", &["MnFairShowHostText"]),
        ],
    )?;
    add(
        map,
        "MnGrandFindFiddle",
        vec![c("jumptext", &["MnGrandFindFiddleText"])],
    )?;
    add(
        map,
        "MnGrandCheckChoir",
        vec![
            c("checkevent", &[CHORUS]),
            c("iftrue", &["MnGrandStart"]),
            c("jumptext", &["MnGrandFindChoirText"]),
        ],
    )?;
    for label in ["MnGrandStart", "MnGrandReplay"] {
        let mut rows = vec![c("opentext", &[])];
        rows.extend(question(
            &format!("{label}Text"),
            "MnGrandFirst",
            "MnGrandLater",
        ));
        add(map, label, rows)?;
    }
    add(
        map,
        "MnGrandLater",
        vec![
            c("writetext", &["MnGrandLaterText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    conduct(map)
}

// Each cue has a printed equivalent. No real-time window or audio device is required.
fn conduct(map: &mut MapModule) -> Result<()> {
    for (label, yes, no) in [
        ("MnGrandFirst", "MnGrandEarly", "MnGrandSecond"),
        ("MnGrandSecond", "MnGrandBow", "MnGrandLate"),
    ] {
        let mut rows = vec![c("playsound", &["SFX_STOMP"]), c("waitsfx", &[])];
        rows.extend(question(&format!("{label}Text"), yes, no));
        add(map, label, rows)?;
    }
    for (label, retry) in [
        ("MnGrandEarly", "MnGrandFirst"),
        ("MnGrandLate", "MnGrandFirst"),
        ("MnGrandHum", "MnGrandHold"),
    ] {
        add(
            map,
            label,
            question(&format!("{label}Text"), retry, "MnGrandLater"),
        )?;
    }
    add(
        map,
        "MnGrandBow",
        vec![
            c("playsound", &["SFX_4_NOTE_DITTY"]),
            c("writetext", &["MnGrandBowText"]),
            c("promptbutton", &[]),
            c("waitsfx", &[]),
            c("sjump", &["MnGrandHold"]),
        ],
    )?;
    let mut hum = vec![c("playsound", &["SFX_SING"]), c("waitsfx", &[])];
    hum.extend(question("MnGrandHoldText", "MnGrandSilence", "MnGrandHum"));
    add(map, "MnGrandHold", hum)?;
    add(
        map,
        "MnGrandSilence",
        question("MnGrandSilenceText", "MnGrandDuet", "MnGrandSolo"),
    )?;
    for (label, action, sound) in [
        ("MnGrandDuet", "setevent", "SFX_GLASS_TING"),
        ("MnGrandSolo", "clearevent", "SFX_GLASS_TING_2"),
    ] {
        add(
            map,
            label,
            vec![
                c("playsound", &[sound]),
                c("writetext", &[&format!("{label}Text")]),
                c("promptbutton", &[]),
                c("waitsfx", &[]),
                c(action, &[DUET]),
                c("sjump", &["MnGrandSky"]),
            ],
        )?;
    }
    add(
        map,
        "MnGrandSky",
        vec![
            c("playsound", &["SFX_ENCORE"]),
            c("writetext", &["MnGrandSkyText"]),
            c("promptbutton", &[]),
            c("waitsfx", &[]),
            c("setevent", &[ENCORE]),
            c("writetext", &["MnGrandDadText"]),
            c("promptbutton", &[]),
            c("checkevent", &[CARD]),
            c("iffalse", &["MnGrandEnd"]),
            c("writetext", &["MnGrandCardText"]),
            c("promptbutton", &[]),
            c("sjump", &["MnGrandEnd"]),
        ],
    )?;
    add(map, "MnGrandEnd", vec![c("closetext", &[]), c("end", &[])])
}

fn crowd(map: &mut MapModule) -> Result<()> {
    for (actor, after) in [
        ("MnFairStageUsher", "MnGrandUsher"),
        ("MnFairMazeGuest057", "MnGrandSister"),
        ("MnFairMazeGuest058", "MnGrandBench"),
        ("MnFairMazeGuest060", "MnGrandBackRow"),
        ("MnFairMazeGuest146", "MnGrandPhoto"),
        ("MnFairMazeGuest148", "MnGrandGate"),
        ("MnFairBalloonKid", "MnGrandKidSolo"),
    ] {
        let mut rows = vec![c("faceplayer", &[])];
        if actor == "MnFairBalloonKid" {
            rows.extend([c("checkevent", &[DUET]), c("iftrue", &["MnGrandKidDuet"])]);
            add(
                map,
                "MnGrandKidDuet",
                vec![c("jumptext", &["MnGrandKidDuetText"])],
            )?;
        }
        rows.extend([
            c("checkevent", &[ENCORE]),
            c("iftrue", &[after]),
            c("jumptext", &[&format!("{actor}Text")]),
        ]);
        speaker(map, actor, rows)?;
        add(map, after, vec![c("jumptext", &[&format!("{after}Text")])])?;
    }
    Ok(())
}
