//! A first badge requires every trainer win. The map callback and the
//! leader both consult the same qualification program, including on import.

use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::MapModule;
use crate::grand_marais_modpack::authoring::command;

pub(super) fn install(room: &mut MapModule, slot: usize) -> Result<()> {
    let map = &room.id;
    let flag = format!("EVENT_MN_GYM_{slot}");
    let accepted = format!("{map}V2QualifyAccepted");
    let denied = format!("{map}V2QualifyDenied");
    let mut checks = vec![
        command("checkevent", &[&format!("{flag}_DEFEATED")]),
        command("iftrue", &[&accepted]),
    ];
    for trainer in room.trainer_scripts.values() {
        checks.push(command("checkevent", &[&trainer.event_flag]));
        checks.push(command("iffalse", &[&denied]));
    }
    if slot == 3 {
        for bank in ["WEST", "EAST"] {
            checks.push(command(
                "checkevent",
                &[&format!("{flag}_V2_{bank}_FEED_ON")],
            ));
            checks.push(command("iffalse", &[&denied]));
        }
    }
    checks.push(command("sjump", &[&accepted]));
    *room
        .scripts
        .get_mut(&format!("{map}V2Qualify"))
        .context("court program")? = Value::Array(checks);

    // Keep the offsets of the trainer battle and reward commands stable.
    // Old saves may have the open flag after just one win, or none at all.
    let check = format!("{map}CheckTeam");
    let leader = room
        .scripts
        .get_mut(&format!("{map}Leader"))
        .and_then(Value::as_array_mut)
        .context("leader challenge")?;
    let court = if slot == 1 { 7 } else { 5 };
    ensure!(
        leader.first() == Some(&command("faceplayer", &[]))
            && leader.get(court) == Some(&command("checkevent", &[&format!("{flag}_COURT_OPEN")])),
        "unexpected leader challenge"
    );
    leader[0] = command("scall", &[&check]);
    if slot == 6 {
        leader[court + 1] = command("iffalse", &["MnBrainerdGymCourtRequirements"]);
        prompt(room, "MnBrainerdGymCourtRequirements", "jumptext")?;
    } else if slot == 4 {
        let label = "MnStPaulGymCourtRequirements";
        let current = room.scripts.remove(label).context("council guide")?;
        ensure!(current == json!([command("jumptext", &["MnStPaulGymGuideText"])]));
        prompt(room, label, "jumptext")?;
    }
    let refresh = format!("{}RefreshGates", room.id);
    ensure!(
        room.scripts
            .insert(
                check,
                json!([
                    command("faceplayer", &[]),
                    command("scall", &[&refresh]),
                    command("end", &[]),
                ])
            )
            .is_none()
    );
    guide(room, slot, &flag)?;
    retain_live_programs(room)
}

// A parent can carry disconnected switch programs, hints and empty gates.
// Walk the native scene, callback and event references before publishing both
// the local and global script tables. This includes Josie's entry scene.
fn retain_live_programs(room: &mut MapModule) -> Result<()> {
    crate::grand_marais_modpack::authoring::refresh_event_section(room);
    let mut pending: Vec<_> = room
        .map_script_section_commands
        .iter()
        .flat_map(|row| &row.args)
        .chain(
            room.map_event_section_commands
                .iter()
                .flat_map(|row| &row.args),
        )
        .map(String::as_str)
        .collect();
    let mut live = BTreeSet::new();
    while let Some(label) = pending.pop() {
        let Some(program) = room.scripts.get(label) else {
            continue;
        };
        if !live.insert(label.to_owned()) {
            continue;
        }
        for op in program.as_array().context("gym script commands")? {
            pending.extend(
                op["args"]
                    .as_array()
                    .context("gym script arguments")?
                    .iter()
                    .filter_map(Value::as_str),
            );
        }
    }
    ensure!(
        live.contains(&format!("{}Leader", room.id))
            && live.contains(&format!("{}RefreshGates", room.id))
    );
    room.scripts.retain(|label, _| live.contains(label));
    Ok(())
}

fn prompt(room: &mut MapModule, label: &str, op: &str) -> Result<()> {
    let text = format!("{label}Text");
    ensure!(
        room.scripts
            .insert(label.to_owned(), json!([command(op, &[&text])]))
            .is_none()
    );
    ensure!(
        room.scripts
            .insert(text, json!([command("done", &[])]))
            .is_none()
    );
    Ok(())
}

fn guide(room: &mut MapModule, slot: usize, flag: &str) -> Result<()> {
    // The original guide handles badge holders first. Add the intermediate
    // direction after that branch and before the general route description.
    let (suffix, when, label) = match slot {
        1 => ("COURT_OPEN", "ProgressOpen", "MnRochesterGymProgressElvik"),
        4 => ("COURT_OPEN", "ProgressArchive", "MnStPaulGymProgressOpen"),
        8 => (
            "TRAINER_2_DEFEATED",
            "ProgressUpper",
            "MnDuluthGymProgressAnver",
        ),
        7 => {
            let leader = room
                .scripts
                .get_mut("MnGardenLeader")
                .context("garden guide")?;
            *leader = json!([
                command("checkevent", &[&format!("{flag}_TRAINER_3_DEFEATED")]),
                command("iffalse", &["MnGardenBrindel"]),
                command("jumptextfaceplayer", &["MnGardenLeaderText"]),
            ]);
            return prompt(room, "MnGardenBrindel", "jumptextfaceplayer");
        }
        _ => return Ok(()),
    };
    let program = room
        .scripts
        .get_mut(&format!("{}CircuitBeforeChampion", room.id))
        .and_then(Value::as_array_mut)
        .context("gym guide")?;
    let next = format!("{}{when}", room.id);
    let at = program
        .iter()
        .position(|op| op == &command("iftrue", &[&next]))
        .and_then(|i| i.checked_sub(1))
        .context("guide progression")?;
    let destination = if slot == 1 {
        program[at + 1] = command("iftrue", &[label]);
        next.as_str()
    } else {
        label
    };
    program.splice(
        at..at,
        [
            command("checkevent", &[&format!("{flag}_{suffix}")]),
            command("iftrue", &[destination]),
        ],
    );
    prompt(room, label, "jumptextfaceplayer")
}
