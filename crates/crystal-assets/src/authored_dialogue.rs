//! Explicit native dialogue pages. Finished prose is never silently reflowed.
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::MapModule;
use crate::grand_marais_modpack::authoring::command;

#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub(crate) struct AuthoredDialoguePage {
    pub lines: Vec<String>,
}

/// Installs a Minnesota conversation without reflowing its reviewed pages.
pub(crate) fn install_canonical(map: &mut MapModule, label: &str) -> Result<()> {
    static SOURCE: OnceLock<Value> = OnceLock::new();
    let source = SOURCE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))
            .expect("canonical Minnesota story must be valid JSON")
    });
    let pages: Vec<AuthoredDialoguePage> =
        serde_json::from_value(source["dialogue_overhaul"]["texts"][&map.id][label].clone())
            .with_context(|| format!("canonical dialogue {}/{label}", map.id))?;
    map.scripts.insert(label.into(), compile(&pages)?);
    Ok(())
}

/// Applies reviewed challenge and outcome text to a trainer already on the map.
pub(crate) fn install_canonical_trainer(map: &mut MapModule, trainer: &str) -> Result<()> {
    for suffix in ["Seen", "Won", "Lost"] {
        let label = format!("{trainer}{suffix}");
        if crate::northstar_story_revision::owns_text(&map.id, &label) {
            install_canonical(map, &label)?;
        }
    }
    Ok(())
}

pub(crate) fn compile(pages: &[AuthoredDialoguePage]) -> Result<Value> {
    ensure!(!pages.is_empty(), "dialogue needs at least one page");
    let mut commands = Vec::new();
    for (page_index, page) in pages.iter().enumerate() {
        ensure!(
            (1..=2).contains(&page.lines.len()),
            "native page needs one or two lines"
        );
        for (line_index, line) in page.lines.iter().enumerate() {
            ensure!(
                !line.is_empty()
                    && line.is_ascii()
                    && line.len() <= 18
                    && !line
                        .chars()
                        .any(|c| c.is_control() || matches!(c, '"' | '<' | '>')),
                "invalid native dialogue line: {line:?}"
            );
            let opcode = if line_index == 1 {
                "line"
            } else if page_index == 0 {
                "text"
            } else {
                "para"
            };
            commands.push(command(opcode, &[&format!("\"{line}\"")]));
        }
    }
    commands.push(command("done", &[]));
    Ok(Value::Array(commands))
}

#[cfg(test)]
mod tests {
    use super::{AuthoredDialoguePage, compile};

    #[test]
    fn canonical_dialogue_fits_native_pages() {
        let source: serde_json::Value =
            serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))
                .expect("canonical story JSON");
        let request: Vec<AuthoredDialoguePage> =
            serde_json::from_value(source["field_notes_lighthouse"].clone())
                .expect("lighthouse request");
        compile(&request).expect("native lighthouse request");
        for dialogue in [
            &source["dialogue_overhaul"]["texts"],
            &source["trail_discovery_dialogue"],
            &source["trail_ice_dialogue"],
            &source["field_notes_dialogue"],
            &source["friend_dialogue"],
            &source["boundary_calls_dialogue"],
            &source["journey_revision_dialogue"],
            &source["gym_challenge_revision"]["dialogue"],
            &source["fieldwork_route_dialogue"],
            &source["journey_aftermath_dialogue"],
            &source["journey_reminder_dialogue"],
            &source["gym_course_dialogue"],
            &source["gym_halls_dialogue"],
            &source["grandstand_dialogue"],
            &source["afterglow_dialogue"],
            &source["current_investigation"]["dialogue"],
            &source["current_places"],
            &source["current_champion"],
            &source["current_shores"],
            &source["current_battles"],
            &source["polish_battle_dialogue"],
            &source["current_travel"],
            &source["current_calls"],
            &source["beacon_dialogue"],
            &source["beacon_ice_evidence"],
            &source["polish_world_dialogue"],
            &source["beacon_fair"],
            &source["beacon_places"],
            &source["beacon_trails"],
        ] {
            for (map, labels) in dialogue.as_object().expect("authored dialogue maps") {
                for (label, raw_pages) in labels.as_object().expect("dialogue labels") {
                    let pages: Vec<AuthoredDialoguePage> =
                        serde_json::from_value(raw_pages.clone())
                            .unwrap_or_else(|error| panic!("{map}/{label}: {error}"));
                    compile(&pages).unwrap_or_else(|error| panic!("{map}/{label}: {error}"));
                }
            }
        }
        for (label, raw_pages) in source["fieldwork_farm_dialogue"]
            .as_object()
            .expect("farm replies")
        {
            let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(raw_pages.clone())
                .unwrap_or_else(|error| panic!("{label}: {error}"));
            compile(&pages).unwrap_or_else(|error| panic!("{label}: {error}"));
        }
        for (map, replies) in source["journey_town_aftermath"]
            .as_object()
            .expect("aftermath towns")
        {
            for (resident, reply) in replies.as_object().expect("aftermath residents") {
                let pages: Vec<AuthoredDialoguePage> =
                    serde_json::from_value(reply["pages"].clone())
                        .unwrap_or_else(|error| panic!("{map}/{resident}: {error}"));
                compile(&pages).unwrap_or_else(|error| panic!("{map}/{resident}: {error}"));
            }
        }
    }

    #[test]
    fn authored_dialogue_preserves_one_line_pages_and_rejects_overflow() {
        let pages = vec![
            AuthoredDialoguePage {
                lines: vec!["Take your time.".into()],
            },
            AuthoredDialoguePage {
                lines: vec!["I will wait here.".into(), "Come back anytime.".into()],
            },
        ];
        let body = compile(&pages).expect("valid native pages");
        let commands = body.as_array().expect("commands");
        assert_eq!(commands[1]["command"], "para");
        assert_eq!(commands[2]["command"], "line");
        assert!(
            compile(&[AuthoredDialoguePage {
                lines: vec!["This line is much too long.".into()]
            }])
            .is_err()
        );
        assert!(
            compile(&[AuthoredDialoguePage {
                lines: vec!["One".into(), "Two".into(), "Three".into()]
            }])
            .is_err()
        );
    }
}
