//! Two unsafe crossings and four Gym challenges on the installed Shores maps.
//! Travel is never evidence of a rescue. Routes check the eastbound approach
//! only, so returning from the far side is safe even on an older save.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result};
use crystal_core::map::{CoordEvent, MapEventSectionCommand};
use serde_json::{Value, json};

use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

type Scripts = BTreeMap<String, Value>;
const ELLIS: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const DATE: &str = "EVENT_MN_DEEP_BORE_MANIFEST_READ";
const SERA: &str = "EVENT_MN_REED_WORKER_RELEASED";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
const METER: &str = "EVENT_MN_MINE_INSTRUMENT_RECOVERED";
const DEPOT: &str = "EVENT_MN_DEPOT_CLEARED";
const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
const WATER: &str = "EVENT_MN_SURVEY_RESTORED";

struct Challenge {
    city: &'static str,
    sign: &'static str,
    slot: u8,
    // A signed report in an earlier edition predates some witness flags.
    legacy: &'static [&'static str],
    needs: &'static [&'static str],
    // First outstanding local lead. No mention of the culprit before the
    // depot, or the location of the pumps before the harbor has called.
    leads: &'static [(&'static str, &'static str)],
}

const CHALLENGES: &[Challenge] = &[
    Challenge {
        city: "MnMinneapolis",
        sign: "MN_MP_GYM_SIGN",
        slot: 3,
        legacy: &[REPORT, WATER],
        needs: &[ELLIS],
        leads: &[(ELLIS, "MnRescueDispatchText")],
    },
    Challenge {
        city: "MnStCloud",
        sign: "MN_ST_CLOUD_GYM",
        slot: 5,
        legacy: &[REPORT, WATER],
        needs: &[DATE, SERA],
        leads: &[
            (ELLIS, "MnRescueRadioText"),
            ("EVENT_MN_COURIER_DEFEATED", "MnRescueDepotText"),
            ("EVENT_MN_REED_STPAUL_DEFEATED", "MnRescueMinaText"),
            (DATE, "MnRescueDateText"),
            (SERA, "MnRescueStationText"),
        ],
    },
    Challenge {
        city: "MnBemidji",
        sign: "MN_BEMIDJI_GYM",
        slot: 7,
        legacy: &["EVENT_MN_DEPOT_FOREMAN_DEFEATED", WATER],
        needs: &[crate::ice_broadcast::CLEAR],
        leads: &[(crate::ice_broadcast::CLEAR, "MnRescueBroadcastText")],
    },
    Challenge {
        city: "MnDuluth",
        sign: "MnDuluth_GYM_SIGN",
        slot: 8,
        legacy: &[],
        needs: &[WATER],
        leads: &[
            (REPORT, "MnRescueReportText"),
            (METER, "MnRescueMineText"),
            (DEPOT, "MnRescueMeterText"),
            (SIGNAL, "MnRescueHarborText"),
            (WATER, "MnRescueBoatsText"),
        ],
    },
];

fn check(program: &mut Vec<Value>, flag: &str, branch: &str, target: &str) {
    program.push(command("checkevent", &[flag]));
    program.push(command(branch, &[target]));
}

impl Challenge {
    fn notice(&self, open: &str, lines: &Scripts, scripts: &mut Scripts) -> Result<Value> {
        let mut steps = Vec::new();
        for flag in self.legacy {
            check(&mut steps, flag, "iftrue", open);
        }
        // Later proof may already be present on a migrated save.
        let mut prerequisites = Vec::new();
        let explain = format!("{open}Explain");
        for flag in self.needs {
            check(&mut steps, flag, "iffalse", &explain);
        }
        steps.push(command("sjump", &[open]));
        for &(flag, text) in self.leads {
            let label = format!("{open}{}", text.trim_end_matches("Text"));
            check(&mut prerequisites, flag, "iffalse", &label);
            scripts.insert(label, json!([command("jumptext", &[text])]));
            scripts.insert(text.into(), lines.get(text).with_context(|| text)?.clone());
        }
        prerequisites.push(command("sjump", &[open]));
        scripts.insert(explain, Value::Array(prerequisites));
        Ok(Value::Array(steps))
    }

    fn leader(&self, room: &MapModule, lines: &Scripts) -> Result<Scripts> {
        let root = format!("{}GymLeader", self.city);
        let court = format!("EVENT_MN_GYM_{}_COURT_OPEN", self.slot);
        let Some(mut program) = room.scripts.get(&root).cloned() else {
            return Ok(Scripts::new());
        };
        // Keep the reward shortcut, previous badge check, battle command
        // indices and in-flight text cursors exactly where they were.
        let Some(requirements) = program[6]["args"][0].as_str().map(str::to_owned) else {
            return Ok(Scripts::new());
        };
        if program[5] != command("checkevent", &[&court])
            || program[6] != command("iffalse", &[&requirements])
            || !room.scripts.contains_key(&requirements)
        {
            return Ok(Scripts::new());
        }
        let prefix = format!("MnRescue{}", self.slot);
        let ready = format!("{prefix}Ready");
        let notice = format!("{prefix}Notice");
        let test = format!("{prefix}Court");
        let denied = format!("{prefix}Hold");
        let mut steps = Vec::new();
        for flag in self.legacy {
            check(&mut steps, flag, "iftrue", &test);
        }
        for flag in self.needs {
            check(&mut steps, flag, "iffalse", &denied);
        }
        steps.push(command("sjump", &[&test]));
        program[5] = command("scall", &[&ready]);
        program[6] = command("iffalse", &[&notice]);
        let mut scripts = Scripts::from([
            (root, program),
            (ready, Value::Array(steps)),
            (denied, json!([command("end", &[])])),
            (
                test,
                json!([command("checkevent", &[&court]), command("end", &[])]),
            ),
        ]);
        let hold = self.notice(&requirements, lines, &mut scripts)?;
        scripts.insert(notice, hold);
        Ok(scripts)
    }

    fn board(&self, room: &MapModule, lines: &Scripts) -> Result<Scripts> {
        let mut scripts = Scripts::new();
        let Some(sign) = room.scripts.get(self.sign) else {
            return Ok(scripts);
        };
        if sign[0]["command"] != "jumptext" || sign.as_array().is_none_or(|a| a.len() != 1) {
            return Ok(scripts);
        }
        let open = format!("MnRescue{}Sign", self.slot);
        let won = format!("EVENT_MN_GYM_{}_DEFEATED", self.slot);
        let mut steps = Vec::new();
        check(&mut steps, &won, "iftrue", &open);
        if self.slot == 7 {
            steps.push(command("checkflag", &["ENGINE_MINERALBADGE"]));
            steps.push(command("iffalse", &[&open]));
        }
        let status = format!("MnRescue{}Status", self.slot);
        steps.push(command("sjump", &[&status]));
        let notice = self.notice(&open, lines, &mut scripts)?;
        scripts.insert(self.sign.into(), Value::Array(steps));
        scripts.insert(open, sign.clone());
        scripts.insert(status, notice);
        Ok(scripts)
    }
}

struct Crossing {
    number: u8,
    map: &'static str,
    x: u16,
    y: u16,
    keeper: &'static str,
    clears: &'static [&'static str],
}

const CROSSINGS: &[Crossing] = &[
    Crossing {
        number: 4,
        map: "MnR04C00R00",
        x: 54,
        y: 18,
        keeper: "MN_R04_BRIDGE_KEEPER",
        clears: &[ELLIS, "EVENT_MN_GYM_3_DEFEATED", REPORT, WATER],
    },
    Crossing {
        number: 9,
        map: "MnR09C01R00",
        x: 62,
        y: 24,
        keeper: "MN_R09_RAIL_KEEPER",
        clears: &["EVENT_MN_DRILL_STOPPED", METER, DEPOT, SIGNAL, WATER],
    },
];

impl Crossing {
    fn install(&self, room: &mut MapModule, lines: &Scripts) -> Result<Scripts> {
        let name = format!("MnRescueEast{}", self.number);
        let mut scripts = Scripts::new();
        if room.scripts.contains_key(&name)
            || room.attributes.width * 2 != self.x + 2
            || room
                .events
                .coord_events
                .iter()
                .any(|e| e.x == self.x && e.y / 2 == self.y / 2)
        {
            return Ok(scripts);
        }
        let end = format!("{name}Open");
        let text = format!("{name}Text");
        let retreat = format!("{name}Back");
        let mut steps = vec![
            command("readvar", &["VAR_FACING"]),
            command("ifnotequal", &["RIGHT", &end]),
        ];
        // The keeper can warn the player before the last bend, and reports
        // what changed after the rescue. The park and mine stay accessible.
        let mut warning = Vec::new();
        let normal = format!("{name}KeeperClear");
        for flag in self.clears {
            check(&mut steps, flag, "iftrue", &end);
            check(&mut warning, flag, "iftrue", &normal);
        }
        let original = format!("{}Text", self.keeper);
        if room.scripts.get(self.keeper)
            == Some(&json!([command("jumptextfaceplayer", &[&original])]))
        {
            let alert = format!("{name}KeeperText");
            warning.push(command("jumptextfaceplayer", &[&alert]));
            scripts.insert(self.keeper.into(), Value::Array(warning));
            scripts.insert(
                alert.clone(),
                lines.get(&alert).with_context(|| alert)?.clone(),
            );
            scripts.insert(normal, json!([command("jumptextfaceplayer", &[&original])]));
        }
        steps.extend([
            command("opentext", &[]),
            command("writetext", &[&text]),
            command("waitbutton", &[]),
            command("closetext", &[]),
            command("applymovement", &["PLAYER", &retreat]),
            command("end", &[]),
        ]);
        scripts.insert(
            text.clone(),
            lines.get(&text).with_context(|| text)?.clone(),
        );
        scripts.insert(
            retreat,
            json!([command("step", &["LEFT"]), command("step_end", &[])]),
        );
        scripts.insert(end, json!([command("end", &[])]));
        scripts.insert(name.clone(), Value::Array(steps));
        let rows = &mut room.map_event_section_commands;
        let index = rows
            .iter()
            .position(|r| r.command == "def_bg_events")
            .context("route background section")?;
        for y in [self.y, self.y + 1] {
            let x = self.x;
            room.events.coord_events.push(CoordEvent {
                x,
                y,
                scene_id: "-1".into(),
                script_name: name.clone(),
            });
            rows.insert(
                index + usize::from(y - self.y),
                MapEventSectionCommand {
                    command: "coord_event".into(),
                    args: vec![x.to_string(), y.to_string(), "-1".into(), name.clone()],
                    command_index: 0,
                },
            );
        }
        for (i, row) in rows.iter_mut().enumerate() {
            row.command_index = i;
        }
        Ok(scripts)
    }
}

// Update both the native command indexes and the script/Guide source. No
// existing movement, battle, gift or trainer command changes its position.
fn bind(data: &mut GameDataSet, map: &str, changes: Scripts) -> Result<()> {
    if changes.is_empty() {
        return Ok(());
    }
    let room = data.maps.get_mut(map).context("story room")?;
    room.script_control_commands
        .retain(|c| !changes.contains_key(&c.source_script));
    room.script_flag_commands
        .retain(|c| !changes.contains_key(&c.source_script));
    room.script_text_commands
        .retain(|c| !changes.contains_key(&c.source_script));
    room.script_runtime_commands
        .retain(|c| !changes.contains_key(&c.source_script));
    room.script_object_commands
        .retain(|c| !changes.contains_key(&c.source_script));
    let objects = crate::parse_script_object_commands(map, &changes)?;
    room.script_movements
        .extend(crate::parse_script_movements(map, &changes, &objects)?);
    room.script_object_commands.extend(objects);
    room.script_flag_commands
        .extend(crate::parse_script_flag_commands(map, &changes)?);
    room.script_text_commands
        .extend(crate::parse_script_text_commands(map, &changes)?);
    room.script_text_bodies
        .extend(crate::parse_script_text_bodies(map, &changes)?);
    room.script_runtime_commands
        .extend(crate::parse_script_runtime_commands(map, &changes)?);
    room.script_variable_commands
        .extend(crate::parse_script_variable_commands(map, &changes)?);
    let ids = changes.keys().cloned().collect::<BTreeSet<_>>();
    room.scripts.extend(changes);
    let control = crate::parse_script_control_commands(map, &room.scripts)?;
    room.script_control_commands.extend(
        control
            .into_iter()
            .filter(|c| ids.contains(&c.source_script)),
    );
    let attributes = &room.attributes;
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        map,
        attributes
            .map_scripts_label
            .as_deref()
            .context("story map scripts")?,
        attributes
            .map_events_label
            .as_deref()
            .context("story map events")?,
        room,
    )
}

impl GameDataSet {
    /// Bind Shores' local emergencies to roads, signs and first challenges.
    /// Returns an error when a required new line or map program is malformed.
    pub fn materialize_rescue_routes(&mut self) -> Result<()> {
        let lines: Scripts = serde_json::from_slice(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/rescue_dialogue.json"
        )))?;
        for gate in CHALLENGES {
            if gate.slot == 7 && !self.maps.contains_key(crate::ice_broadcast::LINE) {
                continue;
            }
            let gym = format!("{}Gym", gate.city);
            if let Some(room) = self.maps.get(&gym) {
                let changes = gate.leader(room, &lines)?;
                bind(self, &gym, changes)?;
            }
            if let Some(room) = self.maps.get(gate.city) {
                let changes = gate.board(room, &lines)?;
                bind(self, gate.city, changes)?;
            }
        }
        for road in CROSSINGS {
            if let Some(room) = self.maps.get_mut(road.map) {
                let changes = road.install(room, &lines)?;
                bind(self, road.map, changes)?;
            }
        }
        Ok(())
    }
}
