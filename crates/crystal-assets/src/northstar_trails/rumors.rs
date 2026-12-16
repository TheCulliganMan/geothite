//! Optional directions from route residents. Their normal conversation and
//! any observation receipts remain intact whether or not the cache is found.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::MapModule;
use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;

pub(super) fn add(map: &mut MapModule, route: &str, source: &Value) -> Result<()> {
    let speakers = source.as_object().context("route rumor")?;
    ensure!(speakers.len() == 1, "one local storyteller per route");
    let (actor, pages) = speakers.iter().next().context("route storyteller")?;
    ensure!(
        map.objects.iter().filter(|o| o.script == *actor).count() == 1,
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
    let mut dialogue = map.scripts.get(label).context("local conversation")?.clone();
    let body = dialogue.as_array_mut().context("local text")?;
    ensure!(body.pop() == Some(command("done", &[])), "unexpected text ending");
    let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(pages.clone())?;
    let mut hint = authored_dialogue::compile(&pages)?;
    hint[0]["command"] = "para".into();
    body.append(hint.as_array_mut().context("rumor pages")?);

    let text = format!("Mn{route}TrailRumorText");
    let after = format!("Mn{route}TrailFound");
    write["args"][0] = text.clone().into();
    let mut before = vec![
        command("checkevent", &[&format!("EVENT_MN_HIDDEN_{route}_PATH")]),
        command("iftrue", &[&after]),
    ];
    before.append(script);
    let normal = map.scripts.insert(actor.clone(), Value::Array(before)).context("speaker")?;
    ensure!(
        map.scripts.insert(after, normal).is_none() && map.scripts.insert(text, dialogue).is_none(),
        "duplicate trail rumor"
    );
    Ok(())
}
