//! The Last Note, a player-paced call and response in the State Fair Grandstand.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring, northstar_story_revision};

const FIDDLE: &str = "EVENT_MN_FAIR_FIDDLE";
const CHORUS: &str = "EVENT_MN_FAIR_CHORUS";
const ENCORE: &str = "EVENT_MN_FAIR_ENCORE";
const DUET: &str = "EVENT_MN_FAIR_DUET";
const CARD: &str = "EVENT_MN_FAIR_PRIZE_CLAIMED";

/// Adds the show without changing actor slots, terrain, or prize scripts.
/// Fails on changed speaker bindings, invalid pages or occupied event names.
pub(crate) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let fair = &story["grandstand_dialogue"];
    install(pack, fair)?;
    for name in fair.as_object().context("Grandstand rooms")?.keys() {
        let map = pack.data.maps[name].clone();
        northstar_story_revision::publish(pack, map)?;
    }
    Ok(())
}

/// Installs the show before the caller publishes the completed Fair maps.
pub(crate) fn install(pack: &mut CompiledGamePack, fair: &Value) -> Result<()> {
    for flag in [FIDDLE, CHORUS, ENCORE, DUET] {
        northstar_lair_authoring::flag(pack, flag)?;
    }
    for (name, lines) in fair.as_object().context("Grandstand rooms")? {
        let map = pack
            .data
            .maps
            .get_mut(name)
            .with_context(|| format!("missing {name}"))?;
        for (label, raw) in lines.as_object().context("Grandstand speakers")? {
            let new = label.starts_with("MnGrand");
            ensure!(
                if new {
                    !map.scripts.contains_key(label) && !pack.data.map_scripts.contains_key(label)
                } else {
                    map.script_text_bodies.contains_key(label)
                },
                "unexpected fair label {name}/{label}"
            );
            let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(raw.clone())?;
            let body =
                authored_dialogue::compile(&pages).with_context(|| format!("{name}/{label}"))?;
            map.scripts.insert(label.clone(), body);
        }
        match name.as_str() {
            "MnFairGrandstand" => stage(map)?,
            "MnStateFairgrounds" => crowd(map)?,
            "MnFairBarn" | "MnFairDairy" => {}
            _ => anyhow::bail!("unexpected fair location {name}"),
        }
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

// Current added repeat conversations after local battles. Keep those as
// alternate lines without letting a battle take precedence over a show cue.
fn replace_speaker(map: &mut MapModule, name: &str, rows: Vec<Value>) -> Result<Vec<Value>> {
    let body = map
        .scripts
        .get_mut(name)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("fair speaker {name}"))?;
    ensure!(
        body.pop() == Some(c("jumptextfaceplayer", &[&format!("{name}Text")]))
            && (body.is_empty()
                || (body.len() == 2
                    && body[0]["command"] == "checkevent"
                    && body[1] == c("iftrue", &[&format!("{name}Visit0")]))),
        "changed speaker {name}"
    );
    Ok(std::mem::replace(body, rows))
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
        let mut visits = replace_speaker(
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
        visits.push(c("jumptext", &[&format!("{after}Text")]));
        add(map, after, visits)?;
    }
    let mut visits = replace_speaker(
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
            c("sjump", &["MnGrandWelcome"]),
        ],
    )?;
    visits.push(c("jumptext", &["MnFairShowHostText"]));
    add(map, "MnGrandWelcome", visits)?;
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
        let welcome = format!("{after}Before");
        rows.extend([
            c("checkevent", &[ENCORE]),
            c("iftrue", &[after]),
            c("sjump", &[&welcome]),
        ]);
        let mut visits = replace_speaker(map, actor, rows)?;
        visits.push(c("jumptext", &[&format!("{actor}Text")]));
        add(map, &welcome, visits)?;
        add(map, after, vec![c("jumptext", &[&format!("{after}Text")])])?;
    }
    Ok(())
}
