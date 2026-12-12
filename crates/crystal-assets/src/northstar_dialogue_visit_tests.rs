use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::grand_marais_modpack::authoring::command;
use crate::{MapModule, read_verified_compiled_game_pack};

#[test]
fn return_visits_have_distinct_milestones_and_native_pages() -> Result<()> {
    let story = super::source()?;
    for room in story.return_scenes.as_object().context("scenes")?.values() {
        for pages in room.as_object().context("scene labels")?.values() {
            compile(&serde_json::from_value::<Vec<AuthoredDialoguePage>>(
                pages.clone(),
            )?)?;
        }
    }
    for (id, residents) in story.return_conversations {
        for (script, conversation) in residents {
            let mut milestones = BTreeSet::new();
            ensure!(!conversation.visits.is_empty(), "empty {id}/{script}");
            for visit in conversation.visits {
                ensure!(
                    milestones.insert(visit.when),
                    "repeated condition in {id}/{script}"
                );
                compile(&visit.say).with_context(|| format!("{id}/{script}"))?;
                if let Some(answers) = visit.answers {
                    assert!(
                        visit
                            .say
                            .last()
                            .and_then(|p| p.lines.last())
                            .is_some_and(|l| l.ends_with('?')),
                        "{id}/{script}"
                    );
                    assert_ne!(
                        compile(&answers.yes)?,
                        compile(&answers.no)?,
                        "{id}/{script}"
                    );
                }
            }
        }
    }
    Ok(())
}

// Follow only the short new speech path. Once the original scene resumes,
// compare the rest of its commands verbatim, without running any of them.
fn speech(
    room: &MapModule,
    start: &str,
    answer: Option<bool>,
    original: &[Value],
) -> Result<Vec<Value>> {
    let mut rows = room.scripts[start].as_array().context("speech")?.as_slice();
    let mut heard = Vec::new();
    let mut asked = false;
    let mut remaining = 12;
    loop {
        ensure!(remaining > 0, "speech never exits at {start}");
        remaining -= 1;
        let (row, rest) = rows.split_first().context("unterminated speech")?;
        let label = || row["args"][0].as_str().context("target");
        rows = rest;
        match row["command"].as_str().context("opcode")? {
            "jumptext" | "jumptextfaceplayer" => {
                assert_eq!(row["command"], original[0]["command"]);
                heard.push(room.scripts[label()?].clone());
                break;
            }
            "writetext" => heard.push(room.scripts[label()?].clone()),
            "yesorno" => {
                assert!(!asked);
                asked = true;
            }
            "iffalse" if asked => {
                if !answer.context("unplanned question")? {
                    rows = room.scripts[label()?].as_array().context("declined")?;
                }
            }
            "sjump" => {
                assert_eq!(original[0]["command"], "writetext");
                assert_eq!(
                    room.scripts[label()?].as_array().context("resume")?,
                    &original[2..]
                );
                break;
            }
            "end" => {
                assert_ne!(original[0]["command"], "writetext");
                break;
            }
            "faceplayer" | "opentext" | "closetext" | "waitbutton" | "promptbutton" => {}
            other => anyhow::bail!("unexpected action {other} in {start}"),
        }
    }
    assert_eq!(asked, answer.is_some(), "{start}");
    Ok(heard)
}

#[test]
#[ignore = "requires dialogue v1 CRYSTAL_DIALOGUE_PARENT and v2 CRYSTAL_DIALOGUE_PACK"]
fn compiled_visits_keep_trainer_guards_fallbacks_and_scene_exits() -> Result<()> {
    let old = read_verified_compiled_game_pack(
        std::env::var_os("CRYSTAL_DIALOGUE_PARENT").context("v1")?,
    )?;
    let new =
        read_verified_compiled_game_pack(std::env::var_os("CRYSTAL_DIALOGUE_PACK").context("v2")?)?;
    assert!(old.data().story_event_script_constants == new.data().story_event_script_constants);
    for (id, conversations) in super::source()?.return_conversations {
        let before = &old.data().maps[&id];
        let after = &new.data().maps[&id];
        assert!(
            before.objects == after.objects && before.trainer_scripts == after.trainer_scripts,
            "{id}"
        );
        for (script, conversation) in conversations {
            let first = before.scripts[&script].as_array().context("parent talk")?;
            let revised = after.scripts[&script].as_array().context("new talk")?;
            let at = first
                .iter()
                .position(|r| r["args"][0] == conversation.original)
                .context("anchor")?;
            assert_eq!(&revised[..at], &first[..at], "{script}");
            let mut rest = &revised[at..];
            for visit in conversation.visits {
                assert_eq!(rest[0], command("checkevent", &[&visit.when]), "{script}");
                assert_eq!(rest[1]["command"], "iftrue");
                let target = rest[1]["args"][0].as_str().context("branch")?;
                let say = compile(&visit.say)?;
                if let Some(answers) = visit.answers {
                    for (choice, reply) in [(false, answers.no), (true, answers.yes)] {
                        let heard = speech(after, target, Some(choice), &first[at..])?;
                        assert_eq!(heard, [say.clone(), compile(&reply)?], "{target}");
                    }
                } else {
                    assert_eq!(
                        speech(after, target, None, &first[at..])?,
                        [say],
                        "{target}"
                    );
                }
                rest = &rest[2..];
            }
            assert_eq!(rest, &first[at..], "{script}");
        }
    }
    Ok(())
}
