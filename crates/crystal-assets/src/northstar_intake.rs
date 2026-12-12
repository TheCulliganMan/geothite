//! Refit the Boundary intake without moving the rescue or changing its receipts.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, authored_town_geometry,
    northstar_intake_art, northstar_journey_revision, northstar_rival_arc,
    northstar_story_revision,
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
const ROOM: &str = "MnBoundaryIntake";
const PANELS: [(u16, u16, &str); 3] = [
    (17, 11, "MnArcIntakeStop"),
    (21, 19, "MnVerdigrimOutlet"),
    (13, 11, "MnVerdigrimBypass"),
];

#[derive(Deserialize)]
struct Story {
    intake_workshop_dialogue: BTreeMap<String, Vec<AuthoredDialoguePage>>,
}

/// Builds the standard and hosted intake revisions with Gyms save compatibility.
///
/// # Errors
/// Rejects unknown parents, mismatched control scripts or geography, invalid
/// artwork or dialogue, and disagreement between the hosted composition paths.
pub fn build_northstar_intake(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        GYMS,
        18,
        "northstar-intake-v1",
        install,
    )
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    crate::northstar_control_faces::install(pack)?;
    let mut room = pack.data.maps.get(ROOM).context("missing intake")?.clone();
    let story: Story =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    for (label, pages) in story.intake_workshop_dialogue {
        ensure!(
            room.script_text_bodies.contains_key(&label),
            "missing intake text {label}"
        );
        room.scripts.insert(
            label.clone(),
            authored_dialogue::compile(&pages).with_context(|| label)?,
        );
    }
    for (x, y, script) in PANELS {
        let mut left = room
            .events
            .bg_events
            .iter()
            .find(|e| (e.x, e.y) == (x, y) && e.event_type == "BGEVENT_UP" && e.script == script)
            .with_context(|| format!("missing panel {script}"))?
            .clone();
        left.x -= 1;
        ensure!(
            !room
                .events
                .bg_events
                .iter()
                .any(|e| (e.x, e.y) == (left.x, y)),
            "occupied panel face {script}"
        );
        room.events.bg_events.push(left);
    }
    frame_gate(&mut room)?;
    // A return visit to a completed machine should point to the next task.
    // Reuse the actual receipts so a declined prompt never advances the hint.
    northstar_rival_arc::put(
        &mut room,
        "MnVerdigrimAlready",
        vec![
            command("checkevent", &["EVENT_MN_VERDIGRIM_CLEAN_BYPASS"]),
            command("iftrue", &["MnIntakeSafe"]),
            command("checkevent", &["EVENT_MN_VERDIGRIM_OUTLET_CLOSED"]),
            command("iftrue", &["MnFlowFinnBypass"]),
            command("sjump", &["MnFlowFinnOutlet"]),
        ],
    );
    northstar_rival_arc::jump(&mut room, "MnIntakeSafe", "MnVerdigrimAlreadyText");
    northstar_intake_art::install(pack, &mut room)?;
    let deck = authored_town_geometry::reachable(pack, &room, [4, 18], false)?;
    for (x, y, script) in PANELS {
        for face in [x - 1, x] {
            ensure!(
                authored_town_geometry::kind(pack, &room, [face, y])? == "WALL"
                    && deck.contains(&[face, y + 1]),
                "unusable {script} face at {face},{y}"
            );
        }
    }
    northstar_story_revision::publish(pack, room)
}

fn frame_gate(room: &mut MapModule) -> Result<()> {
    // Align the camera only after accepting the bypass. Replacing one command
    // in place preserves the program counters of existing mid-rescue saves.
    let bypass = room
        .scripts
        .get_mut("MnVerdigrimBypass")
        .and_then(Value::as_array_mut)
        .context("bypass sequence")?;
    let look = command("applymovement", &["PLAYER", "MnVerdigrimLook"]);
    let cue = bypass
        .iter_mut()
        .find(|row| **row == look)
        .context("bypass camera")?;
    *cue = command("scall", &["MnIntakeFrameGate"]);
    northstar_rival_arc::put(
        room,
        "MnIntakeFrameGate",
        vec![
            command("readvar", &["VAR_XCOORD"]),
            command("ifequal", &["12", "MnIntakeFromLeft"]),
            look,
            command("end", &[]),
        ],
    );
    northstar_rival_arc::put(
        room,
        "MnIntakeFromLeft",
        vec![
            command("applymovement", &["PLAYER", "MnIntakeLookFromLeft"]),
            command("end", &[]),
        ],
    );
    northstar_rival_arc::movement(room, "MnIntakeLookFromLeft", &[("RIGHT", 7), ("UP", 1)]);
    Ok(())
}
