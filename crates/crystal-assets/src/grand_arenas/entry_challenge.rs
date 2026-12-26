//! Direct walk-up League challenge. Entering the court stays player-driven;
//! standing next to a ready member invokes the existing interaction.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::map::CoordEvent;
use serde_json::{Value, json};

use super::kind;
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};

const RUN_ACTIVE: &str = "EVENT_MN_LEAGUE_RUN_ACTIVE";
const WINS: &str = "wMnLeagueRun";

/// Preserve the original member battle and recovery scripts and all command
/// indices. Only adjacent, directly walkable challenge positions auto-start
/// the same interaction; there is no scripted walking or lateral escort.
pub(super) fn install(data: &GameDataSet, room: &mut MapModule) -> Result<()> {
    let prior_wins = match room.id.as_str() {
        "MnLeagueRoom1" => "0",
        "MnLeagueRoom2" => "1",
        "MnLeagueRoom3" => "2",
        "MnLeagueRoom4" => "3",
        "MnLeagueChampion" => "4",
        _ => return Ok(()),
    };
    let challenge = format!("{}Challenge", room.id);
    let actor = room.objects.iter().find(|actor| actor.script == challenge)
        .context("existing League challenge actor")?;
    let object_id = actor.object_identifier.clone().context("League actor identifier")?;
    let (ax, ay) = (actor.x, actor.y);
    let original = room.scripts.get(&challenge).context("League challenge body")?.clone();
    let body = original.as_array().context("League challenge program")?;
    ensure!(
        body.contains(&c("checkevent", &[RUN_ACTIVE])) && body.contains(&c("readmem", &[WINS])),
        "existing League challenge safeguards {}", room.id
    );
    ensure!(room.events.coord_events.is_empty(), "existing League coordinate scripts");
    let prefix = format!("{}WalkUp", room.id);
    let done = format!("{prefix}Done");
    let mut edits = BTreeMap::from([(done.clone(), json!([c("end", &[])]))]);
    let positions = [(ax, ay + 1, "UP"), (ax - 1, ay, "RIGHT"), (ax + 1, ay, "LEFT")];
    for (x, y, facing) in positions {
        ensure!(kind(data, room, [x, y])? == "FLOOR"
            && !room.objects.iter().any(|o| [o.x,o.y] == [x,y])
            && !room.events.warps.iter().any(|w| [w.x,w.y] == [x,y]),
            "{} challenge approach {x},{y}", room.id
        );
        let trigger = format!("{prefix}At{x}x{y}");
        edits.insert(trigger.clone(), json!([
            c("checkevent", &[RUN_ACTIVE]),
            c("iffalse", &[&done]),
            c("readmem", &[WINS]),
            c("ifnotequal", &[prior_wins, &done]),
            c("turnobject", &["PLAYER", facing]),
            c("setlasttalked", &[&object_id]),
            c("sjump", &[&challenge])
        ]));
        room.events.coord_events.push(CoordEvent {
            x, y, scene_id: "-1".into(), script_name: trigger,
        });
    }
    ensure!(edits.keys().all(|key| !room.scripts.contains_key(key)),
        "duplicate League approach script {}", room.id);
    room.script_object_commands.extend(crate::parse_script_object_commands(&room.id, &edits)?);
    room.script_flag_commands.extend(crate::parse_script_flag_commands(&room.id, &edits)?);
    room.script_variable_commands.extend(crate::parse_script_variable_commands(&room.id, &edits)?);
    room.script_runtime_commands.extend(crate::parse_script_runtime_commands(&room.id, &edits)?);
    room.scripts.extend(edits.clone());
    let controls = crate::parse_script_control_commands(&room.id, &room.scripts)?;
    room.script_control_commands.extend(controls.into_iter().filter(|row| edits.contains_key(&row.source_script)));
    ensure!(room.scripts.get(&challenge) == Some(&original), "League challenge program changed");
    refresh_event_section(room);
    Ok(())
}

/// The existing registrar continues to explain the run and recovery. Clarify
/// that the player can prepare on entry and approach on their own.
pub(super) fn hint(data: &mut GameDataSet) -> Result<()> {
    const LOBBY: &str = "MnLeagueLobby";
    const TEXT: &str = "MnElyRegistrationText";
    let Some(room) = data.maps.get_mut(LOBBY) else { return Ok(()) };
    let Some(body) = room.scripts.get_mut(TEXT).and_then(Value::as_array_mut) else { return Ok(()) };
    let question = c("para", &["\"Sign you in?\""]);
    let Some(index) = body.iter().position(|row| *row == question) else { return Ok(()) };
    body.splice(index..index, [
        c("para", &["\"Prep in each hall.\""]),
        c("line", &["\"Walk up to your\""]),
        c("para", &["\"next opponent.\""]),
    ]);
    let updated = Value::Array(body.clone());
    let edits = BTreeMap::from([(TEXT.to_owned(), updated.clone())]);
    room.script_text_bodies.extend(crate::parse_script_text_bodies(LOBBY, &edits)?);
    data.map_scripts.insert(TEXT.to_owned(), updated);
    Ok(())
}
