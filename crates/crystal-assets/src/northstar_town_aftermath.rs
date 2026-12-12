//! Let ordinary residents respond to milestones they could have witnessed.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::CompiledGamePack;
use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResidentReply {
    event: String,
    prior_text: String,
    pages: Vec<AuthoredDialoguePage>,
}

/// Adds a talk-only reply once each resident's existing milestone is earned.
///
/// # Errors
/// Rejects missing or shared resident scripts, changed opening dialogue, unknown
/// milestones, duplicate labels, or pages that do not fit the native text box.
pub(crate) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let towns: BTreeMap<String, BTreeMap<String, ResidentReply>> =
        serde_json::from_value(story["journey_town_aftermath"].clone())
            .context("authored town aftermath replies")?;
    for (name, residents) in towns {
        ensure!(
            name.starts_with("Mn"),
            "aftermath outside Minnesota: {name}"
        );
        let mut map = pack
            .data
            .maps
            .get(&name)
            .with_context(|| format!("missing aftermath town {name}"))?
            .clone();
        for (script, reply) in residents {
            let original = command("jumptextfaceplayer", &[&reply.prior_text]);
            ensure!(
                map.objects
                    .iter()
                    .filter(|object| object.script == script
                        && object.object_type == "OBJECTTYPE_SCRIPT")
                    .count()
                    == 1
                    && map.scripts.get(&script) == Some(&json!([original.clone()]))
                    && map.script_text_bodies.contains_key(&reply.prior_text)
                    && !pack
                        .data
                        .maps
                        .values()
                        .any(|other| { other.id != name && other.scripts.contains_key(&script) }),
                "changed resident conversation {name}/{script}"
            );
            ensure!(
                reply.event.starts_with("EVENT_MN_")
                    && pack
                        .data
                        .story_event_script_constants
                        .global
                        .contains_key(&reply.event),
                "unknown aftermath event {} for {name}/{script}",
                reply.event
            );
            let branch = format!("{script}JourneyAftermath");
            let text = format!("{branch}Text");
            for label in [&branch, &text] {
                ensure!(
                    !map.scripts.contains_key(label) && !pack.data.map_scripts.contains_key(label),
                    "occupied town aftermath label {name}/{label}"
                );
            }
            map.scripts.insert(
                text.clone(),
                authored_dialogue::compile(&reply.pages)
                    .with_context(|| format!("{name}/{text}"))?,
            );
            map.scripts.insert(
                branch.clone(),
                json!([command("jumptextfaceplayer", &[&text])]),
            );
            map.scripts.insert(
                script,
                json!([
                    command("checkevent", &[&reply.event]),
                    command("iftrue", &[&branch]),
                    original,
                ]),
            );
        }
        crate::northstar_story_revision::publish(pack, map)?;
    }
    Ok(())
}
