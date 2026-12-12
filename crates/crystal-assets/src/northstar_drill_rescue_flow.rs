//! Keep the mine rescue on the Drill Core's eastern aisle.

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use crate::authored_town_geometry::kind;
use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, authored_town_publication};

const CORE: &str = "MnIronDrillCore";
const STOP: &str = "MnNDrillStop";
const FINN: &str = "MN_NDRILL_FINN";
const STOPPED: &str = "EVENT_MN_DRILL_STOPPED";
const PLAYER_STAGE: [u16; 2] = [17, 8];
const FINN_STAGE: [u16; 2] = [17, 9];

fn movement(
    pack: &CompiledGamePack,
    room: &MapModule,
    actor: &str,
    path: &[[u16; 2]],
) -> Result<Value> {
    let mut rows = Vec::new();
    for &at in path {
        ensure!(
            kind(pack, room, at)? == "FLOOR"
                && room.objects.iter().all(|object| {
                    [object.x, object.y] != at || object.object_identifier.as_deref() == Some(actor)
                })
                && room.events.warps.iter().all(|warp| [warp.x, warp.y] != at),
            "obstructed Drill Core rescue path for {actor} at {at:?}"
        );
    }
    for [from, to] in path.windows(2).map(|pair| [pair[0], pair[1]]) {
        let direction = match (from, to) {
            ([x, y], [a, b]) if a == x && b == y + 1 => "DOWN",
            ([x, y], [a, b]) if a == x && b + 1 == y => "UP",
            ([x, y], [a, b]) if a + 1 == x && b == y => "LEFT",
            _ => bail!("nonadjacent Drill Core rescue step {from:?} -> {to:?}"),
        };
        rows.push(command("step", &[direction]));
    }
    rows.push(command("step_end", &[]));
    Ok(Value::Array(rows))
}

/// Stage Finn on the same reachable tile on shutdown and on reentry. The
/// shutdown sequence hands off to his existing, retryable meter conversation.
///
/// Rejects a changed motor, a stale scene program or obstructed routes.
pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let mut room = pack.data.maps.get(CORE).context(CORE)?.clone();
    let motor = room
        .events
        .bg_events
        .iter()
        .find(|event| event.script == STOP)
        .context("Drill Core motor")?;
    ensure!(
        [motor.x, motor.y] == [18, 4]
            && motor.event_type == "BGEVENT_READ"
            && kind(pack, &room, [19, 4])? == "WALL"
            && room.objects.iter().any(|actor| {
                actor.object_identifier.as_deref() == Some(FINN) && [actor.x, actor.y] == [17, 11]
            }),
        "expected the cave revision's motor and crew anchors"
    );
    let arrive = room
        .events
        .warps
        .iter()
        .find(|warp| warp.index == 2)
        .context("Drill Core arrival")?;
    let reachable =
        crate::northstar_cave_geometry::resting_tiles(pack, &room, [arrive.x, arrive.y], false)?;
    let aisle = [[17, 5], [17, 6], [17, 7], PLAYER_STAGE];
    for (branch, path) in [
        ("MnMineRoundMotor", [[18, 3], [17, 3], [17, 4]].as_slice()),
        ("MnMineWalkWestAisle", [[17, 4], [17, 5]].as_slice()),
        ("MnMineWalkSouthAisle", [[18, 5], [17, 5]].as_slice()),
        ("MnNDrillPlayerToCrew", aisle.as_slice()),
    ] {
        ensure!(
            path.iter().all(|at| reachable.contains(at)),
            "unreachable motor approach in {branch}"
        );
        let rows = movement(pack, &room, "PLAYER", path)?;
        room.scripts.insert(branch.into(), rows);
    }
    let crew = movement(pack, &room, FINN, &[[17, 11], [17, 10], FINN_STAGE])?;
    room.scripts.insert("MnNDrillCrewOut".into(), crew);
    // Check y before x, since the north and south approaches share x18.
    for (label, rows) in [
        (
            "MnMineWalkToCrew",
            json!([
                command("readvar", &["VAR_YCOORD"]),
                command("ifequal", &["3", "MnMineFromMotorNorth"]),
                command("readvar", &["VAR_XCOORD"]),
                command("ifequal", &["17", "MnMineFromMotorWest"]),
                command("applymovement", &["PLAYER", "MnMineWalkSouthAisle"]),
                command("sjump", &["MnMineFromMotorFront"]),
            ]),
        ),
        (
            "MnMineFromMotorNorth",
            json!([
                command("applymovement", &["PLAYER", "MnMineRoundMotor"]),
                command("sjump", &["MnMineFromMotorWest"]),
            ]),
        ),
        (
            "MnMineFromMotorWest",
            json!([
                command("applymovement", &["PLAYER", "MnMineWalkWestAisle"]),
                command("sjump", &["MnMineFromMotorFront"]),
            ]),
        ),
    ] {
        let previous = room.scripts.insert(label.into(), rows);
        ensure!(
            previous.is_some() == (label == "MnMineWalkToCrew"),
            "unexpected Drill Core program {label}"
        );
    }

    let shutdown = room
        .scripts
        .get_mut(STOP)
        .and_then(Value::as_array_mut)
        .context("motor shutdown sequence")?;
    ensure!(
        shutdown.contains(&command("scall", &["MnMineWalkToCrew"]))
            && shutdown.ends_with(&[command("setevent", &[STOPPED]), command("end", &[])]),
        "expected shutdown flag after the crew acknowledgement"
    );
    shutdown.pop();
    shutdown.extend([command("setlasttalked", &[FINN]), command("sjump", &[FINN])]);

    let return_to_crew = room
        .scripts
        .get_mut("MnNDrillCoreActors")
        .and_then(Value::as_array_mut)
        .and_then(|rows| {
            rows.iter_mut()
                .find(|row| **row == command("moveobject", &[FINN, "8", "7"]))
        })
        .context("prior Finn reentry position")?;
    *return_to_crew = command(
        "moveobject",
        &[FINN, &FINN_STAGE[0].to_string(), &FINN_STAGE[1].to_string()],
    );

    // Only script-derived mirrors change. The original event table, the
    // stop's two prerequisites and the meter receipt stay in place.
    let scripts = &room.scripts;
    room.script_control_commands = crate::parse_script_control_commands(CORE, scripts)?;
    room.script_flag_commands = crate::parse_script_flag_commands(CORE, scripts)?;
    room.script_runtime_commands = crate::parse_script_runtime_commands(CORE, scripts)?;
    room.script_variable_commands = crate::parse_script_variable_commands(CORE, scripts)?;
    room.script_object_commands = crate::parse_script_object_commands(CORE, scripts)?;
    room.script_movements =
        crate::parse_script_movements(CORE, scripts, &room.script_object_commands)?;
    authored_town_publication::replace(pack, room)
}
