//! A reply at the intake and a family sketchbook in Winona.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring};

const SOURCE: &str = include_str!("../../../planning/minnesota/revisions/echoes-v01/story.json");
const INTAKE: &str = "MnBoundaryIntake";
const BEDROOM: &str = "MnWinonaHome2F";
const REPLY: &str = "EVENT_MN_ANSWERED_KETTLURK";

// The save keeps the historic flag names for the first choice. Looking at the
// current party or dex would give the wrong answer after trading or evolution.
const SKETCHES: [(&str, &str); 3] = [
    ("EVENT_MN_WINONA_CHIKORITA", "MnEchoesPouchid"),
    ("EVENT_MN_WINONA_CYNDAQUIL", "MnEchoesKindlit"),
    ("EVENT_MN_WINONA_TOTODILE", "MnEchoesBirchit"),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Story {
    dialogue: Value,
    extras: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>,
    welcome: BTreeMap<String, Vec<AuthoredDialoguePage>>,
}

/// Install the authored pages and two optional conversations on Fieldwork.
/// Rejects changed branch anchors, occupied labels and malformed native pages.
pub(super) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let story: Story = serde_json::from_str(SOURCE)?;
    crate::northstar_journey_revision::install_dialogue_section(pack, &story.dialogue)?;
    ensure!(
        story
            .welcome
            .keys()
            .map(String::as_str)
            .eq(["OakText2", "OakText3", "OakText4", "OakText5"]),
        "expected the four Jiglet passages"
    );
    for (label, pages) in &story.welcome {
        let text = pack
            .data
            .runtime_title_screen
            .program
            .text
            .iter_mut()
            .find(|text| text.id == *label)
            .with_context(|| format!("missing Northstar welcome {label}"))?;
        crate::northstar_intro_polish::replace_welcome(text, pages)?;
    }

    northstar_lair_authoring::flag(pack, REPLY)?;
    for (flag, _) in SKETCHES {
        ensure!(
            pack.data
                .story_event_script_constants
                .global
                .contains_key(flag),
            "missing Winona choice {flag}"
        );
    }
    for name in [INTAKE, BEDROOM] {
        let mut room = pack.data.maps.get(name).context(name)?.clone();
        for (label, pages) in story.extras.get(name).context(name)? {
            ensure!(
                label.starts_with("MnEchoes")
                    && !pack.data.map_scripts.contains_key(label)
                    && !room.scripts.contains_key(label),
                "occupied story label {name}/{label}"
            );
            let body = authored_dialogue::compile(pages)
                .with_context(|| format!("native dialogue {name}/{label}"))?;
            room.scripts.insert(label.clone(), body);
        }
        if name == INTAKE {
            intake(&mut room)?;
        } else {
            sketchbook(&mut room)?;
        }
        crate::northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

fn add(room: &mut MapModule, label: &str, commands: Vec<Value>) -> Result<()> {
    ensure!(
        room.scripts
            .insert(label.into(), Value::Array(commands))
            .is_none(),
        "occupied story branch {}/{label}",
        room.id
    );
    Ok(())
}

fn intake(room: &mut MapModule) -> Result<()> {
    // MnArcIntakeEntry calls the witness, then resumes the same Verdigrim
    // exposure from either answer. The reply never gates a control or battle.
    let witness = room
        .scripts
        .get_mut("MnArcIntakeWitness")
        .and_then(Value::as_array_mut)
        .context("first sight of Kettlurk")?;
    let ending = [
        command("opentext", &[]),
        command("writetext", &["MnArcIntakeSeenText"]),
        command("promptbutton", &[]),
        command("closetext", &[]),
        command("end", &[]),
    ];

    ensure!(
        witness.ends_with(&ending),
        "changed Kettlurk introduction: {witness:?}"
    );
    witness.truncate(witness.len() - 3);
    witness.extend([
        command("yesorno", &[]),
        command("iffalse", &["MnEchoesListen"]),
        command("writetext", &["MnEchoesAnswerText"]),
        command("promptbutton", &[]),
        command("setevent", &[REPLY]),
        command("closetext", &[]),
        command("end", &[]),
    ]);
    add(
        room,
        "MnEchoesListen",
        vec![
            command("writetext", &["MnEchoesWaitText"]),
            command("promptbutton", &[]),
            command("closetext", &[]),
            command("end", &[]),
        ],
    )?;

    // Cases that predate this choice keep the original escape and crew
    // sequence. Only a reply adds the two rings after Kettlurk dives.
    let release = room
        .scripts
        .get_mut("MnVerdigrimBypass")
        .and_then(Value::as_array_mut)
        .context("intake release")?;
    let after_dive = release
        .windows(2)
        .position(|rows| {
            rows == [
                command("disappear", &["MN_ARC_KETTLURK"]),
                command("setevent", &["EVENT_MN_KETTLURK_RELEASED"]),
            ]
        })
        .context("Kettlurk escape before crew rescue")?
        + 2;
    release.insert(after_dive, command("scall", &["MnEchoesReturn"]));
    let mut reply = vec![
        command("checkevent", &[REPLY]),
        command("iffalse", &["MnArcIntakeEnd"]),
    ];
    reply.extend([
        command("opentext", &[]),
        command("writetext", &["MnEchoesCurrentText"]),
        command("promptbutton", &[]),
        command("closetext", &[]),
    ]);
    reply.push(command("end", &[]));
    add(room, "MnEchoesReturn", reply)
}

fn sketchbook(room: &mut MapModule) -> Result<()> {
    for stage in ["Starter", "Restored", "Champion"] {
        let branch = format!("MnWinonaCousin{stage}");
        let label = format!("{branch}Text");
        ensure!(
            room.scripts.get(&branch) == Some(&json!([command("jumptext", &[&label])])),
            "changed cousin branch {branch}"
        );
    }

    let mut first = Vec::new();
    for (flag, branch) in SKETCHES {
        first.extend([command("checkevent", &[flag]), command("iftrue", &[branch])]);
        add(
            room,
            branch,
            vec![command("jumptext", &[&format!("{branch}Text")])],
        )?;
    }
    first.push(command("jumptext", &["MnWinonaCousinStarterText"]));
    room.scripts
        .insert("MnWinonaCousinStarter".into(), Value::Array(first));

    room.scripts.insert(
        "MnWinonaCousinRestored".into(),
        json!([
            command("checkevent", &[REPLY]),
            command("iftrue", &["MnEchoesRipples"]),
            command("jumptext", &["MnWinonaCousinRestoredText"]),
        ]),
    );
    add(
        room,
        "MnEchoesRipples",
        vec![command("jumptext", &["MnEchoesRipplesText"])],
    )?;

    // Both pages remain available on every post-title visit. No flag, reward
    // or party slot is written by this conversation.
    room.scripts.insert(
        "MnWinonaCousinChampion".into(),
        json!([
            command("opentext", &[]),
            command("writetext", &["MnWinonaCousinChampionText"]),
            command("yesorno", &[]),
            command("iffalse", &["MnEchoesLast"]),
            command("closetext", &[]),
            command("sjump", &["MnWinonaCousinStarter"]),
        ]),
    );
    add(
        room,
        "MnEchoesLast",
        vec![
            command("writetext", &["MnEchoesLastText"]),
            command("promptbutton", &[]),
            command("closetext", &[]),
            command("end", &[]),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::{BEDROOM, INTAKE, SKETCHES, SOURCE, Story};
    use crate::authored_dialogue::{self, AuthoredDialoguePage};

    #[test]
    fn echoes_story_native_pages_and_memories() {
        let story: Story = serde_json::from_str(SOURCE).expect("authored story");
        for (map, labels) in story.dialogue.as_object().expect("story maps") {
            for (label, raw) in labels.as_object().expect("scene labels") {
                let pages: Vec<AuthoredDialoguePage> =
                    serde_json::from_value(raw.clone()).expect("native pages");
                authored_dialogue::compile(&pages).unwrap_or_else(|e| panic!("{map}/{label}: {e}"));
            }
        }
        for labels in story.extras.values() {
            for (label, pages) in labels {
                authored_dialogue::compile(pages).unwrap_or_else(|e| panic!("{label}: {e}"));
            }
        }
        for (label, pages) in &story.welcome {
            for line in pages.iter().flat_map(|p| &p.lines) {
                assert!(
                    line.replace("#MON", "POKEMON").len() <= 18,
                    "{label}: {line}"
                );
            }
        }
        for (_, sketch) in SKETCHES {
            assert!(story.extras[BEDROOM].contains_key(&format!("{sketch}Text")));
        }
        for label in [
            "MnEchoesWaitText",
            "MnEchoesAnswerText",
            "MnEchoesCurrentText",
        ] {
            assert!(story.extras[INTAKE].contains_key(label));
        }
    }
}
