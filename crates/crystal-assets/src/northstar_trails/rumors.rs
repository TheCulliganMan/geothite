//! Route residents give a clue before a discovery and have their own follow-up
//! afterward. Keep both branches on the original observation program.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::MapModule;
use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;

fn conversation(source: &Value, label: &str) -> Result<Value> {
    let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(source[label].clone())
        .with_context(|| format!("trail conversation {label}"))?;
    authored_dialogue::compile(&pages)
}

pub(super) fn add(map: &mut MapModule, route: &str, actor: &str, source: &Value) -> Result<()> {
    ensure!(
        map.objects.iter().filter(|o| o.script == actor).count() == 1,
        "missing speaker {actor}"
    );
    let mut original = map.scripts.get(actor).context("speaker script")?.clone();
    let script = original.as_array_mut().context("resident program")?;
    // Meadow watch and the prairie survey also record observations. Keep
    // those commands in both branches, including on the first conversation.
    let write = match script.as_mut_slice() {
        [jump] if jump["command"] == "jumptextfaceplayer" => jump,
        [face, open, write, wait, close, flag, end]
            if face["command"] == "faceplayer"
                && open["command"] == "opentext"
                && write["command"] == "writetext"
                && wait["command"] == "waitbutton"
                && close["command"] == "closetext"
                && flag["command"] == "setevent"
                && end["command"] == "end" => write,
        _ => anyhow::bail!("unexpected route resident program {actor}"),
    };
    let label = write["args"][0].as_str().context("speaker text")?;
    let found = map.scripts.get_mut(label).context("local conversation")?;
    ensure!(
        found.as_array().and_then(|body| body.last()) == Some(&command("done", &[])),
        "unexpected text ending"
    );
    *found = conversation(source, label)?;
    let text = format!("Mn{route}TrailRumorText");
    let dialogue = conversation(source, &text)?;
    let after = format!("Mn{route}TrailFound");
    write["args"][0] = text.clone().into();
    let mut before = vec![
        command("checkevent", &[&format!("EVENT_MN_HIDDEN_{route}_PATH")]),
        command("iftrue", &[&after]),
    ];
    before.append(script);
    let normal = map.scripts.insert(actor.to_owned(), Value::Array(before)).context("speaker")?;
    ensure!(
        map.scripts.insert(after, normal).is_none() && map.scripts.insert(text, dialogue).is_none(),
        "duplicate trail rumor"
    );
    Ok(())
}
