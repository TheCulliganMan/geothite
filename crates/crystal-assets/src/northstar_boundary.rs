//! Four Calls. The camp signs, field journal and guide share the same saved receipts.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::world::map::TilePosition;
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::boundary_calls::{CAMPS, Camp, MANIFEST, REWARDED};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, northstar_journey_revision,
    northstar_lair_authoring, northstar_story_revision,
};

const GYMS: [(&str, &str); 2] = [
    (
        "5c3dafd004c78f97accb0f0d12d615e562aa031a4c2cd4d01c677bd3cd5d765e",
        "df9f206b7752a6e7af1fb98af75fde1466f95d8ef8087b7bf6c670bd0efd728f",
    ),
    (
        "b243c07c63c8a74e46f119c40266bb1f6d8d1563a5cb9a2769d2640ce6b92c64",
        "95d8a41a7ee19d777260f84ee023317bb1a15e07411fddd0b63fb501f87ec093",
    ),
];
const GUIDE: &str = "MN_BOUNDARY_PORTAGE_GUIDE";
const CAMP: &str = "MnBoundaryWaters";

#[derive(Deserialize)]
struct Story {
    boundary_calls_dialogue: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>,
}

/// Builds the two Boundary Waters editions, retaining the Gyms save lineage.
///
/// # Errors
/// Rejects unknown parents, invalid native pages, displaced markers, nonlocal
/// wildlife, changed speaker scripts and mismatches in the hosted edition.
pub fn build_northstar_boundary(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(standard, hosted, GYMS, 18, MANIFEST, install)
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let story: Story =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let dialogue = story.boundary_calls_dialogue;
    let zone = pack.data.safari_zone.as_ref().context("missing Safari")?;
    ensure!(
        zone.admission_map == CAMP && pack.data.items.contains_key("MYSTIC_WATER"),
        "missing check-in or reward"
    );
    for camp in &CAMPS {
        let [x, y] = camp.tile;
        let habitat = zone
            .habitat_at(
                &pack.data,
                camp.map,
                TilePosition::new(i16::try_from(x)?, i16::try_from(y)?),
            )?
            .context("camp outside the paid preserve")?;
        ensure!(
            habitat
                .grass
                .iter()
                .chain(&habitat.water)
                .any(|slot| slot.species == camp.species),
            "{} is not native to {}",
            camp.species,
            habitat.id
        );
        ensure!(
            dialogue.contains_key(camp.map),
            "missing camp {}",
            camp.name
        );
    }
    ensure!(dialogue.contains_key(CAMP), "missing guide");
    for flag in CAMPS.iter().map(|camp| camp.flag).chain([REWARDED]) {
        northstar_lair_authoring::flag(pack, flag)?;
    }
    for (name, texts) in dialogue {
        ensure!(
            zone_map(&name) || name == CAMP || name == "MnPreservePineEntry",
            "unrelated Boundary Waters map {name}"
        );
        let mut map = pack
            .data
            .maps
            .get(&name)
            .with_context(|| name.clone())?
            .clone();
        for (label, pages) in texts {
            if label.starts_with("MnBws") {
                ensure!(
                    !map.scripts.contains_key(&label)
                        && !pack.data.map_scripts.contains_key(&label),
                    "occupied {label}"
                );
            } else {
                ensure!(
                    map.script_text_bodies.contains_key(&label),
                    "missing {label}"
                );
            }
            let body =
                authored_dialogue::compile(&pages).with_context(|| format!("{name}/{label}"))?;
            map.scripts.insert(label, body);
        }
        if name == CAMP {
            guide(&mut map)?;
        }
        if let Some(camp) = CAMPS.iter().find(|camp| camp.map == name) {
            listen(&mut map, camp)?;
        }
        for (script, rows) in &map.scripts {
            for row in rows.as_array().into_iter().flatten() {
                if let Some(target) = row["args"][0].as_str().filter(|s| s.starts_with("MnBws")) {
                    ensure!(
                        map.scripts.contains_key(target),
                        "missing {script} target {target}"
                    );
                }
            }
        }
        northstar_story_revision::publish(pack, map)?;
    }
    crate::northstar_echoes_art::boundary_shore::install(pack)
}

fn zone_map(name: &str) -> bool {
    name.starts_with("MnBoundarySafari") || name == "MnBoundaryRootBeerCabin"
}

fn add(map: &mut MapModule, script: &str, rows: Vec<Value>) -> Result<()> {
    ensure!(
        map.scripts
            .insert(script.into(), Value::Array(rows))
            .is_none(),
        "occupied camp branch {script}"
    );
    Ok(())
}

fn replace(map: &mut MapModule, script: &str, original: &str, rows: Vec<Value>) -> Result<()> {
    let root = map
        .scripts
        .get_mut(script)
        .with_context(|| format!("missing {script}"))?;
    ensure!(
        root.as_array()
            .is_some_and(|r| r.as_slice() == [c(original, &[&format!("{script}Text")])]),
        "changed camp root {script}"
    );
    *root = Value::Array(rows);
    Ok(())
}

fn stem(camp: &Camp) -> String {
    format!(
        "MnBws{}{}",
        &camp.name[..1],
        camp.name[1..].to_ascii_lowercase()
    )
}

fn listen(map: &mut MapModule, camp: &Camp) -> Result<()> {
    ensure!(
        map.events
            .bg_events
            .iter()
            .any(|e| e.script == camp.marker && [e.x, e.y] == camp.tile),
        "missing {} marker",
        camp.name
    );
    let id = stem(camp);
    let replay = format!("{id}Again");
    let next = format!("{id}Noted");
    let call = format!("{id}CallText");
    let mut rows = vec![
        c("checkevent", &[camp.flag]),
        c("iftrue", &[&replay]),
        c("opentext", &[]),
        c("writetext", &[&format!("{}Text", camp.marker)]),
        c("promptbutton", &[]),
        c("cry", &[camp.species]),
        c("writetext", &[&call]),
        c("promptbutton", &[]),
        c("setevent", &[camp.flag]),
    ];
    // Acknowledging the final call always gives the return direction, including
    // on a later permit or a counter-clockwise route.
    for other in CAMPS.iter().filter(|other| other.flag != camp.flag) {
        rows.extend([c("checkevent", &[other.flag]), c("iffalse", &[&next])]);
    }
    rows.push(c("jumptext", &[&format!("{id}LastText")]));
    replace(map, camp.marker, "jumptext", rows)?;
    add(map, &next, vec![c("jumptext", &[&format!("{id}NewText")])])?;
    add(
        map,
        &replay,
        vec![c("cry", &[camp.species]), c("jumptext", &[&call])],
    )
}

fn guide(map: &mut MapModule) -> Result<()> {
    ensure!(
        map.objects
            .iter()
            .any(|o| o.script == GUIDE && [o.x, o.y] == [46, 37]),
        "portage guide moved"
    );
    let mut rows = vec![
        c("faceplayer", &[]),
        c("checkevent", &[REWARDED]),
        c("iftrue", &["MnBwsReplay"]),
    ];
    let mut tape = Vec::new();
    for camp in &CAMPS {
        let hint = format!("{}Hint", stem(camp));
        rows.extend([c("checkevent", &[camp.flag]), c("iffalse", &[&hint])]);
        let mut clue = Vec::new();
        if camp.name == "REED" {
            // Explain the request on a first visit, but never require sign-up.
            clue.extend([
                c("opentext", &[]),
                c("writetext", &["MN_BOUNDARY_PORTAGE_GUIDEText"]),
                c("promptbutton", &[]),
            ]);
        }
        clue.push(c("jumptext", &[&format!("{hint}Text")]));
        add(map, &hint, clue)?;
        tape.extend([
            c("cry", &[camp.species]),
            c("writetext", &[&format!("{}TapeText", stem(camp))]),
            c("promptbutton", &[]),
        ]);
    }
    rows.extend([
        c("opentext", &[]),
        c("writetext", &["MnBwsSolvedText"]),
        c("promptbutton", &[]),
        c("playsound", &["SFX_ENTER_DOOR"]),
        c("writetext", &["MnBwsDoorText"]),
        c("promptbutton", &[]),
        c("verbosegiveitem", &["MYSTIC_WATER", "1"]),
        c("iffalse", &["MnBwsFull"]),
        c("setevent", &[REWARDED]),
        c("closetext", &[]),
        c("end", &[]),
    ]);
    replace(map, GUIDE, "jumptextfaceplayer", rows)?;
    add(map, "MnBwsFull", vec![c("jumptext", &["MnBwsFullText"])])?;
    add(
        map,
        "MnBwsReplay",
        vec![
            c("opentext", &[]),
            c("writetext", &["MnBwsReplayText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnBwsBye"]),
            c("sjump", &["MnBwsTape"]),
        ],
    )?;
    add(map, "MnBwsBye", vec![c("jumptext", &["MnBwsByeText"])])?;
    tape.extend([
        c("playsound", &["SFX_ENTER_DOOR"]),
        c("jumptext", &["MnBwsEndText"]),
    ]);
    add(map, "MnBwsTape", tape)
}
