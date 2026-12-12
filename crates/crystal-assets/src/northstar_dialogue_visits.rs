//! Conversations that remember the journey. Branches read existing flags only.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, northstar_journey_revision, northstar_story_revision};

type Pages = Vec<AuthoredDialoguePage>;
type Visits = BTreeMap<String, BTreeMap<String, Conversation>>;

#[derive(Deserialize)]
struct Story {
    return_conversations: Visits,
    return_scenes: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Conversation {
    original: String,
    visits: Vec<Visit>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Visit {
    when: String,
    say: Pages,
    answers: Option<Answers>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answers {
    yes: Pages,
    no: Pages,
}

fn source() -> Result<Story> {
    Ok(serde_json::from_str(include_str!(
        "../../../planning/minnesota/story.json"
    ))?)
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let story = source()?;
    northstar_journey_revision::install_dialogue_section(pack, &story.return_scenes)?;
    for (id, residents) in story.return_conversations {
        ensure!(id.starts_with("Mn"), "nonregional conversation in {id}");
        let mut room = pack
            .data
            .maps
            .get(&id)
            .with_context(|| format!("unknown room {id}"))?
            .clone();
        for (script, conversation) in residents {
            install_conversation(pack, &mut room, &script, &conversation)
                .with_context(|| format!("conversation {id}/{script}"))?;
        }
        northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

// Branch immediately before the original speech. A trainer's endifjustbattled,
// an existing story choice or a facing command must run before any new checks.
fn install_conversation(
    pack: &CompiledGamePack,
    room: &mut MapModule,
    script: &str,
    conversation: &Conversation,
) -> Result<()> {
    let original = &conversation.original;
    ensure!(
        !conversation.visits.is_empty()
            && room.script_text_bodies.contains_key(original)
            && !pack
                .data
                .maps
                .values()
                .any(|other| other.id != room.id && other.scripts.contains_key(script)),
        "missing original passage or shared script"
    );
    let mut rows = room
        .scripts
        .remove(script)
        .and_then(|value| match value {
            Value::Array(rows) => Some(rows),
            _ => None,
        })
        .context("missing talk script")?;
    let index = rows
        .iter()
        .position(|row| {
            matches!(
                row["command"].as_str(),
                Some("jumptextfaceplayer" | "jumptext" | "writetext")
            ) && row["args"][0] == *original
        })
        .context("original text no longer spoken here")?;
    let tail = rows.split_off(index);
    let opcode = tail[0]["command"].as_str().context("dialogue command")?;
    let in_window = opcode == "writetext";
    ensure!(
        if in_window {
            matches!(
                tail.get(1).and_then(|row| row["command"].as_str()),
                Some("waitbutton" | "promptbutton")
            )
        } else {
            tail.len() == 1
        },
        "cannot replace an existing choice"
    );
    // Keep the original wait beside each replacement. Rejoin the original
    // healing, rewards or scene exit once, whichever answer the player chose.
    let resume = format!("{script}VisitResume");
    let finish = if in_window {
        ensure!(tail.len() > 2, "missing scene exit");
        add(pack, room, &resume, Value::Array(tail[2..].to_vec()))?;
        vec![tail[1].clone(), command("sjump", &[&resume])]
    } else {
        vec![
            command("promptbutton", &[]),
            command("closetext", &[]),
            command("end", &[]),
        ]
    };
    let mut seen = BTreeSet::new();
    for (number, visit) in conversation.visits.iter().enumerate() {
        ensure!(
            visit.when.starts_with("EVENT_MN_")
                && pack
                    .data
                    .story_event_script_constants
                    .global
                    .contains_key(&visit.when)
                && seen.insert(&visit.when),
            "invalid or repeated milestone {}",
            visit.when
        );
        let label = format!("{script}Visit{number}");
        rows.push(command("checkevent", &[&visit.when]));
        rows.push(command("iftrue", &[&label]));
        install_visit(pack, room, &label, visit, opcode, &finish)?;
    }
    rows.extend(tail);
    room.scripts.insert(script.to_owned(), Value::Array(rows));
    Ok(())
}

fn install_visit(
    pack: &CompiledGamePack,
    room: &mut MapModule,
    label: &str,
    visit: &Visit,
    opcode: &str,
    finish: &[Value],
) -> Result<()> {
    let text = format!("{label}Text");
    add(pack, room, &text, authored_dialogue::compile(&visit.say)?)?;
    let mut branch = Vec::new();
    if let Some(answers) = &visit.answers {
        ensure!(
            visit
                .say
                .last()
                .and_then(|p| p.lines.last())
                .is_some_and(|s| s.ends_with('?')),
            "missing question"
        );
        if opcode == "jumptextfaceplayer" {
            branch.push(command("faceplayer", &[]));
        }
        if opcode != "writetext" {
            branch.push(command("opentext", &[]));
        }
        let yes = format!("{label}YesText");
        let no = format!("{label}No");
        let no_text = format!("{no}Text");
        add(pack, room, &yes, authored_dialogue::compile(&answers.yes)?)?;
        add(
            pack,
            room,
            &no_text,
            authored_dialogue::compile(&answers.no)?,
        )?;
        branch.extend([
            command("writetext", &[&text]),
            command("yesorno", &[]),
            command("iffalse", &[&no]),
            command("writetext", &[&yes]),
        ]);
        branch.extend_from_slice(finish);
        let mut declined = vec![command("writetext", &[&no_text])];
        declined.extend_from_slice(finish);
        add(pack, room, &no, Value::Array(declined))?;
    } else {
        branch.push(command(opcode, &[&text]));
        if opcode == "writetext" {
            branch.extend_from_slice(finish);
        }
    }
    add(pack, room, label, Value::Array(branch))
}

fn add(pack: &CompiledGamePack, room: &mut MapModule, label: &str, body: Value) -> Result<()> {
    ensure!(
        !pack.data.map_scripts.contains_key(label) && !room.scripts.contains_key(label),
        "occupied label {label}"
    );
    room.scripts.insert(label.into(), body);
    Ok(())
}

#[cfg(test)]
#[path = "northstar_dialogue_visit_tests.rs"]
mod tests;
