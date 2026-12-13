//! Supply missing native walks in installed campaigns without changing archive
//! identity, saved dialogue positions, or the callbacks that restore a room.

use std::collections::BTreeMap;

use anyhow::Result;
use crystal_core::world::map::Direction::{self, Down, Left, Right, Up};
use serde_json::{Value, json};

use crate::northstar_friend::STOPS;
use crate::{GameDataSet, MapModule};

type Path = &'static [(Direction, u8)];

struct Departure {
    map: &'static str,
    script: &'static str,
    actor: &'static str,
    start: (u16, u16),
    direct: Path,
    around: Path,
}

// Each route has a second lane for a player standing on the first step.
// Both lanes converge at the same exit. Winona's photographer stays for rematches.
const DEPARTURES: [Departure; 8] = [
    Departure {
        map: "MnR01C00R00",
        script: "MnJosieTrailPlan",
        actor: STOPS[0].actor,
        start: (60, 23),
        direct: &[
            (Down, 1),
            (Left, 8),
            (Up, 1),
            (Left, 2),
            (Up, 4),
            (Left, 1),
            (Up, 4),
        ],
        around: &[
            (Right, 1),
            (Down, 2),
            (Left, 9),
            (Up, 2),
            (Left, 2),
            (Up, 4),
            (Left, 1),
            (Up, 4),
        ],
    },
    Departure {
        map: "MnR01Farmhouse",
        script: STOPS[1].actor,
        actor: STOPS[1].actor,
        start: (8, 4),
        direct: &[(Left, 1), (Down, 4), (Left, 2), (Down, 1)],
        around: &[(Down, 1), (Left, 1), (Down, 3), (Left, 2), (Down, 1)],
    },
    Departure {
        map: "MnR01C00R00",
        script: "MnJosieFarmVictory",
        actor: STOPS[2].actor,
        start: (29, 13),
        direct: &[(Down, 2), (Left, 11), (Down, 2)],
        around: &[(Left, 1), (Down, 2), (Left, 10), (Down, 2)],
    },
    Departure {
        map: "MnR02C00R00",
        script: "MnJosiePrairieVictory",
        actor: STOPS[3].actor,
        start: (33, 24),
        // Cross the bridge and leave the camera through the west grass.
        direct: &[(Left, 13)],
        around: &[(Down, 1), (Left, 13), (Up, 1)],
    },
    Departure {
        map: "MnBrainerd",
        script: "MnJosieLakeVictory",
        actor: STOPS[4].actor,
        start: (46, 22),
        direct: &[(Down, 2), (Right, 5), (Up, 1)],
        around: &[(Right, 1), (Down, 2), (Right, 4), (Up, 1)],
    },
    Departure {
        map: "MnDuluth",
        script: "MnJosieHarborVictory",
        actor: STOPS[5].actor,
        start: (47, 60),
        direct: &[(Left, 8), (Up, 9)],
        around: &[(Up, 1), (Left, 8), (Up, 8)],
    },
    Departure {
        map: "MnEly",
        script: "MnJosieLeagueVictory",
        actor: STOPS[6].actor,
        start: (24, 16),
        direct: &[(Up, 1), (Right, 1), (Up, 2)],
        around: &[(Right, 1), (Up, 3)],
    },
    Departure {
        map: "MnStPaulUnionDepot",
        script: "MnArcSPBattle",
        actor: REED,
        start: (22, 17),
        direct: &[(Down, 2), (Left, 5), (Down, 4)],
        around: &[
            (Right, 1),
            (Up, 4),
            (Left, 5),
            (Down, 2),
            (Left, 1),
            (Down, 8),
        ],
    },
];

const REED: &str = "MN_ARC_SP_REED";
const KEEPER: &str = "MN_TALE_BUNJANT";

impl GameDataSet {
    /// Adds walking programs to otherwise instantaneous NPC scene changes.
    /// Existing walks, unrelated scripts and map setup are left alone.
    ///
    /// # Errors
    /// Returns an error if the edited map's native commands cannot be compiled.
    pub fn materialize_npc_walks(&mut self) -> Result<()> {
        for departure in &DEPARTURES {
            if let Some(room) = self.maps.get_mut(departure.map) {
                departure.install(room, &mut self.map_scripts)?;
            }
        }
        if let Some(room) = self.maps.get_mut("MnStPaulUnionDepot") {
            depot_arrival(room, &mut self.map_scripts)?;
        }
        if let Some(room) = self.maps.get_mut("MnTallTaleTrail") {
            keeper_visits_log(room, &mut self.map_scripts)?;
        }
        Ok(())
    }
}

fn steps(path: Path) -> Value {
    let mut rows = Vec::new();
    for &(direction, count) in path {
        let token = crate::direction_script_token(direction);
        for _ in 0..count {
            rows.push(json!({"command":"step", "args":[token]}));
        }
    }
    rows.push(json!({"command":"step_end", "args":[]}));
    Value::Array(rows)
}

impl Departure {
    fn install(&self, room: &mut MapModule, scripts: &mut BTreeMap<String, Value>) -> Result<()> {
        if !starts_at(room, self.actor, self.start) {
            return Ok(());
        };
        let Some(rows) = room.scripts.get(self.script).and_then(Value::as_array) else {
            return Ok(());
        };
        let hide = json!({"command":"disappear", "args":[self.actor]});
        let Some(index) = rows.iter().position(|row| row == &hide) else {
            return Ok(());
        };
        if rows[..index]
            .iter()
            .any(|row| row["command"] == "applymovement" && row["args"][0] == self.actor)
        {
            return Ok(());
        }
        let (dx, dy) = self.direct[0].0.delta();
        let (variable, blocked) = if dx == 0 {
            ("VAR_YCOORD", i32::from(self.start.1) + i32::from(dy))
        } else {
            ("VAR_XCOORD", i32::from(self.start.0) + i32::from(dx))
        };
        let leave = format!("{}Leave", self.script);
        let pass = format!("{leave}Around");
        let direct = format!("{leave}Steps");
        let detour = format!("{pass}Steps");
        if [&leave, &pass, &direct, &detour]
            .iter()
            .any(|label| room.scripts.contains_key(*label))
        {
            return Ok(());
        }
        // Replace just the one opcode. In particular, a saved return cursor
        // for the conversation after a fight still addresses the same row.
        let mut source = rows.clone();
        source[index] = json!({"command":"scall", "args":[leave]});
        install(
            room,
            scripts,
            [
                (self.script.into(), Value::Array(source)),
                (
                    leave,
                    json!([
                        {"command":"readvar", "args":[variable]},
                        {"command":"ifequal", "args":[blocked.to_string(), pass]},
                        {"command":"applymovement", "args":[self.actor, direct]},
                        hide,
                        {"command":"end", "args":[]}
                    ]),
                ),
                (
                    pass,
                    json!([
                        {"command":"applymovement", "args":[self.actor, detour]},
                        hide,
                        {"command":"end", "args":[]}
                    ]),
                ),
                (direct, steps(self.direct)),
                (detour, steps(self.around)),
            ],
        )
    }
}

fn starts_at(room: &MapModule, id: &str, tile: (u16, u16)) -> bool {
    room.objects
        .iter()
        .any(|o| o.object_identifier.as_deref() == Some(id) && (o.x, o.y) == tile)
}

fn depot_arrival(room: &mut MapModule, scripts: &mut BTreeMap<String, Value>) -> Result<()> {
    const COURIER: &str = "MN_ST_PAUL_DEPOT_COURIER";
    let Some(rows) = room.scripts.get(COURIER).and_then(Value::as_array) else {
        return Ok(());
    };
    if !starts_at(room, REED, (22, 17))
        || room.scripts.contains_key("MnDepotReedArrives")
        || room.scripts.contains_key("MnDepotReedEnters")
        || rows
            .iter()
            .any(|row| row["command"] == "applymovement" && row["args"][0] == REED)
        || !rows.ends_with(&[
            json!({"command":"setevent","args":["EVENT_MN_COURIER_DEFEATED"]}),
            json!({"command":"sjump","args":["MnSPCourierAfter"]}),
        ])
    {
        return Ok(());
    }
    // The courier victory is the only visit where Reed isn't waiting at
    // the garden already. A later conversation with Mina must not replay it.
    let mut source = rows.clone();
    source.pop();
    source.push(json!({"command":"sjump","args":["MnDepotReedArrives"]}));
    install(
        room,
        scripts,
        [
            (COURIER.into(), Value::Array(source)),
            (
                "MnDepotReedArrives".into(),
                json!([
                    {"command":"moveobject","args":[REED,"17","23"]},
                    {"command":"appear","args":[REED]},
                    {"command":"applymovement","args":[REED,"MnDepotReedEnters"]},
                    {"command":"writeobjectxy","args":[REED]},
                    {"command":"turnobject","args":[REED,"DOWN"]},
                    {"command":"sjump","args":["MnSPCourierAfter"]}
                ]),
            ),
            (
                "MnDepotReedEnters".into(),
                steps(&[(Up, 4), (Right, 5), (Up, 2)]),
            ),
        ],
    )
}

fn keeper_visits_log(room: &mut MapModule, scripts: &mut BTreeMap<String, Value>) -> Result<()> {
    const ARRIVE: &str = "MnTaleKeeperAtLog";
    const LEAVE: &str = "MnTaleKeeperReturnsToCamp";
    if !starts_at(room, KEEPER, (30, 8))
        || room.scripts.contains_key("MnTaleFromCamp")
        || room.scripts.contains_key("MnTaleToCamp")
        || room.scripts.get(ARRIVE)
            != Some(&json!([
                {"command":"moveobject","args":[KEEPER,"29","15"]},
                {"command":"appear","args":[KEEPER]},
                {"command":"turnobject","args":[KEEPER,"DOWN"]},
                {"command":"end","args":[]}
            ]))
        || room.scripts.get(LEAVE)
            != Some(&json!([
                {"command":"disappear","args":[KEEPER]},
                {"command":"moveobject","args":[KEEPER,"30","8"]},
                {"command":"end","args":[]}
            ]))
    {
        return Ok(());
    }
    install(
        room,
        scripts,
        [
            (
                ARRIVE.into(),
                json!([
                    {"command":"appear","args":[KEEPER]},
                    {"command":"applymovement","args":[KEEPER,"MnTaleFromCamp"]},
                    {"command":"end","args":[]}
                ]),
            ),
            (
                LEAVE.into(),
                json!([
                    {"command":"applymovement","args":[KEEPER,"MnTaleToCamp"]},
                    {"command":"writeobjectxy","args":[KEEPER]},
                    {"command":"disappear","args":[KEEPER]},
                    {"command":"end","args":[]}
                ]),
            ),
            (
                "MnTaleFromCamp".into(),
                steps(&[(Down, 1), (Left, 1), (Down, 6)]),
            ),
            (
                "MnTaleToCamp".into(),
                steps(&[(Up, 6), (Right, 1), (Up, 1)]),
            ),
        ],
    )
}

fn install(
    room: &mut MapModule,
    scripts: &mut BTreeMap<String, Value>,
    updates: impl IntoIterator<Item = (String, Value)>,
) -> Result<()> {
    for (label, rows) in updates {
        scripts.insert(label.clone(), rows.clone());
        room.scripts.insert(label, rows);
    }
    let name = &room.id;
    let body = &room.scripts;
    room.script_control_commands = crate::parse_script_control_commands(name, body)?;
    room.script_variable_commands = crate::parse_script_variable_commands(name, body)?;
    room.script_object_commands = crate::parse_script_object_commands(name, body)?;
    room.script_movements =
        crate::parse_script_movements(name, body, &room.script_object_commands)?;
    Ok(())
}
