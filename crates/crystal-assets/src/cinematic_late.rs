mod basin_interlock;
mod depot_directory;
mod studio_playback;
mod manor_echoes;
use crate::runtime_script_authoring::{command as c, refresh_event_section, say, scene_text};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::map::{CoordEvent, MapScene, MapScriptSectionCommand, ObjectEvent};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const DEPOT: &str = "EVENT_MN_DEPOT_CLEARED";
const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
const ALERT: &str = "EVENT_MN_RADIO_ICE_ALERT";
const CLEAR: &str = "EVENT_MN_RADIO_ICE_CLEAR";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const TITLE: &str = "EVENT_MN_LEAGUE_CHAMPION";
const BRIEF: &str = "EVENT_MN_N2_NORTH_BELL_BRIEFED";
const DECK: &str = "EVENT_MN_N2_NORTH_BELL_DECK_SEEN";
const GUARD: &str = "EVENT_MN_N2_NORTH_BELL_GUARD_WON";
const SHIP: &str = "EVENT_MN_N2_NORTH_BELL_CLEARED";
const DEPOT_INTRO: &str = "EVENT_MN_N2_DEPOT_INTRO_SEEN";
const SORT: &str = "EVENT_MN_N2_SORTING_SEEN";
const STUDIO: &str = "EVENT_MN_N2_STUDIO_SEEN";
const YARD: &str = "EVENT_MN_N2_YARD_SEEN";
const TOWER: &str = "EVENT_MN_N2_TRANSMITTER_SEEN";
const HANDOFF: &str = "EVENT_MN_N2_GALE_RESCUE_HANDOFF";
const CEDAR: &str = "EVENT_MN_N2_CEDAR_INTRO_SEEN";
const B1: &str = "EVENT_MN_N2_LANDING_SEEN";
const B2: &str = "EVENT_MN_N2_RESERVOIR_SEEN";
const B3: &str = "EVENT_MN_N2_CROSSING_SEEN";
const B4: &str = "EVENT_MN_N2_INTAKE_SEEN";
const HARBOR: &str = "EVENT_MN_N2_HARBOR_RESTORED_SEEN";
const ELY: &str = "EVENT_MN_N2_ELY_ARRIVAL_SEEN";
const HOME: &str = "EVENT_MN_N2_HOME_FINALE_SEEN";
const CHIEF: &str = "EVENT_MN_SURVEY_CHIEF_DEFEATED";
const LATCH: &str = "EVENT_MN_BASIN_LATCH";
const LINK: &str = "EVENT_MN_ARC_LINK_SENT";

fn put(room: &mut MapModule, key: &str, rows: Vec<Value>) {
    room.scripts.insert(key.into(), Value::Array(rows));
}
fn end() -> Vec<Value> {
    vec![c("end", &[])]
}
fn guard(flag: &str, wanted: bool, dest: &str) -> Vec<Value> {
    vec![
        c("checkevent", &[flag]),
        c(if wanted { "iffalse" } else { "iftrue" }, &[dest]),
    ]
}
fn section(room: &mut MapModule, command: &str, args: &[&str], index: usize) {
    room.map_script_section_commands.insert(
        index,
        MapScriptSectionCommand {
            command: command.into(),
            args: args.iter().map(|s| (*s).into()).collect(),
            command_index: index,
        },
    );
    for (n, row) in room.map_script_section_commands.iter_mut().enumerate() {
        row.command_index = n;
    }
}
fn scene_table(
    data: &mut GameDataSet,
    room: &mut MapModule,
    prefix: &str,
    conds: &[(&str, bool)],
    body: &str,
) {
    // Each current scene keeps its ID and its original fallback. This also
    // wraps the early-story overlay if it already owns the arrival scene.
    if room.scenes.scenes.is_empty() {
        let id = format!("SCENE_MN_N2_LATE_{}", prefix.to_uppercase());
        let fallback = format!("MnN2Late{prefix}Empty");
        put(room, &fallback, end());
        data.story_event_script_constants
            .maps
            .entry(room.id.clone())
            .or_default()
            .insert(id.clone(), 0);
        if !room
            .map_script_section_commands
            .iter()
            .any(|r| r.command == "def_scene_scripts")
        {
            section(room, "def_scene_scripts", &[], 0);
            if !room
                .map_script_section_commands
                .iter()
                .any(|r| r.command == "def_callbacks")
            {
                section(room, "def_callbacks", &[], 1);
            }
        }
        let at = room
            .map_script_section_commands
            .iter()
            .position(|r| r.command == "def_callbacks")
            .unwrap_or(1);
        section(room, "scene_script", &[&fallback, &id], at);
        room.scenes.scenes.push(MapScene {
            scene_id: id,
            script_name: Some(fallback),
        });
    }
    for index in 0..room.scenes.scenes.len() {
        let old = room.scenes.scenes[index]
            .script_name
            .clone()
            .unwrap_or_default();
        let fallback = if old.is_empty() {
            let label = format!("MnN2Late{prefix}Empty{index}");
            put(room, &label, end());
            label
        } else {
            old.clone()
        };
        let wrapper = format!("MnN2Late{prefix}Dispatch{index}");
        let mut rows = Vec::new();
        for &(flag, wanted) in conds {
            rows.extend(guard(flag, wanted, &fallback));
        }
        if body.ends_with("Scene") {
            rows.push(c("scall", &[body]));
            rows.push(c("sjump", &[&fallback]));
        } else {
            rows.push(c("sjump", &[body]));
        }
        put(room, &wrapper, rows);
        room.scenes.scenes[index].script_name = Some(wrapper.clone());
        if let Some(row) = room
            .map_script_section_commands
            .iter_mut()
            .filter(|r| matches!(r.command.as_str(), "scene_script" | "scene_const"))
            .nth(index)
        {
            if row.command == "scene_const" {
                row.command = "scene_script".into();
                row.args.insert(0, wrapper);
            } else if row.args.is_empty() {
                row.args.push(wrapper);
            } else {
                row.args[0] = wrapper;
            }
        }
    }
}
fn floor(data: &GameDataSet, room: &MapModule, x: u16, y: u16) -> bool {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return false;
    }
    let Some(block) = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))
    else {
        return false;
    };
    let Some(roles) = data
        .tilesets
        .get(&room.attributes.tileset_name)
        .and_then(|t| t.collision.get(&format!("{block:02x}")))
    else {
        return false;
    };
    matches!(
        roles
            .get(usize::from(y % 2 * 2 + x % 2))
            .map(String::as_str),
        Some("FLOOR")
    ) && !room.objects.iter().any(|o| o.x == x && o.y == y)
        && !room.events.warps.iter().any(|o| o.x == x && o.y == y)
        && !room.events.bg_events.iter().any(|o| o.x == x && o.y == y)
        && !room
            .events
            .coord_events
            .iter()
            .any(|o| o.x == x && o.y == y)
}

// Native event bytecode ends an scall callee with end; the interpreter consumes the end and pops the caller frame.
fn stage(
    data: &GameDataSet,
    room: &mut MapModule,
    prefix: &str,
    sprite: &str,
    line: &str,
) -> String {
    // Select a clear two-tile lane near the arrival based on the actual
    // player position; no guessed coordinates on a resized map. Actors
    // are transient and cannot occupy the player's cell or a door.
    let root = format!("MnN2Late{prefix}Stage");
    let actor = format!("MN_N2_LATE_{}", prefix.to_uppercase());
    let hide = format!("MnN2Late{prefix}Hide");
    let none = format!("MnN2Late{prefix}NoLane");
    put(room, &none, vec![c("end", &[])]);
    let (w, h) = (room.attributes.width * 2, room.attributes.height * 2);
    let mut row_routes = vec![c("readvar", &["VAR_YCOORD"])];
    let mut origin = None;
    for y0 in (0..h).step_by(6) {
        let row = format!("{root}Y{y0}");
        row_routes.push(c("ifless", &[&(y0 + 6).to_string(), &row]));
        let mut routes = vec![c("readvar", &["VAR_XCOORD"])];
        for x0 in (0..w).step_by(6) {
            let mut choices = Vec::new();
            let mid = (i32::from(x0) + 2, i32::from(y0) + 2);
            for y in y0.saturating_sub(4)..(y0 + 10).min(h) {
                for x in x0.saturating_sub(4)..(x0 + 10).min(w) {
                    let outside = |x: u16, y: u16| x < x0 || x >= x0 + 6 || y < y0 || y >= y0 + 6;
                    if !outside(x, y) || !floor(data, room, x, y) {
                        continue;
                    }
                    for (dx, dy, dir) in [
                        (1, 0, "RIGHT"),
                        (-1, 0, "LEFT"),
                        (0, 1, "DOWN"),
                        (0, -1, "UP"),
                    ] {
                        let sx = i32::from(x) - dx;
                        let sy = i32::from(y) - dy;
                        if sx < 0 || sy < 0 {
                            continue;
                        }
                        let (sx, sy) = (sx as u16, sy as u16);
                        if !outside(sx, sy) || !floor(data, room, sx, sy) {
                            continue;
                        }
                        let distance = (i32::from(x) - mid.0).abs() + (i32::from(y) - mid.1).abs();
                        choices.push((distance, x, y, sx, sy, dir));
                    }
                }
            }
            let dest = format!("{root}Y{y0}X{x0}");
            if let Some(&(_, x, y, sx, sy, dir)) = choices.iter().min() {
                origin.get_or_insert((sx, sy));
                let movement = format!("{root}{dir}");
                put(room, &movement, vec![c("step", &[dir]), c("step_end", &[])]);
                let face = if (i32::from(x) - mid.0).abs() > (i32::from(y) - mid.1).abs() {
                    if i32::from(x) > mid.0 {
                        "LEFT"
                    } else {
                        "RIGHT"
                    }
                } else if i32::from(y) > mid.1 {
                    "UP"
                } else {
                    "DOWN"
                };
                put(
                    room,
                    &dest,
                    vec![
                        c("moveobject", &[&actor, &sx.to_string(), &sy.to_string()]),
                        c("appear", &[&actor]),
                        c("applymovement", &[&actor, &movement]),
                        c("turnobject", &[&actor, face]),
                        c("showemote", &["EMOTE_SHOCK", &actor, "12"]),
                        c("setlasttalked", &[&actor]),
                        c("end", &[]),
                    ],
                );
                routes.push(c("ifless", &[&(x0 + 6).to_string(), &dest]));
            } else {
                routes.push(c("ifless", &[&(x0 + 6).to_string(), &none]));
            }
        }
        routes.push(c("end", &[]));
        put(room, &row, routes);
    }
    row_routes.push(c("end", &[]));
    put(room, &root, row_routes);
    if let Some((x, y)) = origin {
        let idle = format!("MnN2Late{prefix}Actor");
        put(room, &idle, vec![c("jumptext", &[line])]);
        room.objects.push(ObjectEvent {
            sprite: sprite.into(),
            sprite_has_facings: true,
            x,
            y,
            spritemovedata: "SPRITEMOVEDATA_STANDING_DOWN".into(),
            move_range_x: 0,
            move_range_y: 0,
            hram_x: -1,
            hram_y: -1,
            pal: 0,
            object_type: "OBJECTTYPE_SCRIPT".into(),
            radius: 0,
            script: idle,
            label: Some(actor.clone()),
            event_flag: "-1".into(),
            object_identifier: Some(actor.clone()),
            sightline_direction_override: None,
        });
        put(
            room,
            &hide,
            vec![c("disappear", &[&actor]), c("endcallback", &[])],
        );
        if !room
            .map_script_section_commands
            .iter()
            .any(|r| r.command == "def_scene_scripts")
        {
            section(room, "def_scene_scripts", &[], 0);
        }
        if !room
            .map_script_section_commands
            .iter()
            .any(|r| r.command == "def_callbacks")
        {
            let at = room.map_script_section_commands.len();
            section(room, "def_callbacks", &[], at);
        }
        let at = room.map_script_section_commands.len();
        section(room, "callback", &["MAPCALLBACK_OBJECTS", &hide], at);
    } else {
        put(room, &root, vec![c("end", &[])]);
    }
    root
}
fn intro(
    data: &mut GameDataSet,
    room: &mut MapModule,
    prefix: &str,
    sprite: &str,
    conds: &[(&str, bool)],
    mark: &str,
) -> Result<()> {
    let body = format!("MnN2Late{prefix}Scene");
    let line = format!("MnN2Late{prefix}Text");
    scene_text(room, &line)?;
    let pose = stage(data, room, prefix, sprite, &line);
    let mut rows = vec![c("scall", &[&pose])];
    rows.extend(say(&line));
    rows.extend([
        c("setevent", &[mark]),
        c(
            "disappear",
            &[&format!("MN_N2_LATE_{}", prefix.to_uppercase())],
        ),
        c("end", &[]),
    ]);
    put(room, &body, rows);
    let mut checks = conds.to_vec();
    checks.push((mark, false));
    scene_table(data, room, prefix, &checks, &body);
    Ok(())
}
// Let a second actual character enter after the first speaker leaves.
// The new receipt stays at the end of the complete exchange.
fn followup(
    data: &GameDataSet,
    room: &mut MapModule,
    body: &str,
    mark: &str,
    first: &str,
    prefix: &str,
    sprite: &str,
) -> Result<()> {
    let label = format!("MnN2Late{prefix}Text");
    scene_text(room, &label)?;
    let pose = stage(data, room, prefix, sprite, &label);
    let rows = room
        .scripts
        .get_mut(body)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("follow-up {body}"))?;
    let at = rows
        .iter()
        .position(|row| row == &c("setevent", &[mark]))
        .context("follow-up receipt")?;
    let mut extra = vec![c("disappear", &[first]), c("scall", &[&pose])];
    extra.extend(say(&label));
    extra.push(c(
        "disappear",
        &[&format!("MN_N2_LATE_{}", prefix.to_uppercase())],
    ));
    rows.splice(at..at, extra);
    Ok(())
}
/// The depot arrival must have exactly the same eligibility as the existing
/// emergency staff callback. This is also a legacy-save guard: players who
/// already reached the intake or cleared the broadcast must not be sent back
/// to an evacuated station whose emergency actors/hatch were not installed.
fn align_depot_arrival_with_emergency_staff(room: &mut MapModule) -> Result<bool> {
    let Some(staff) = room.scripts.get("MnRadioStaff").and_then(Value::as_array) else {
        return Ok(false);
    };
    let mut checks = Vec::new();
    for pair in staff.chunks_exact(2) {
        if !matches!(
            pair[0]["command"].as_str(),
            Some("checkflag" | "checkevent")
        ) || !matches!(pair[1]["command"].as_str(), Some("iftrue" | "iffalse"))
        {
            break;
        }
        checks.push((
            pair[0].clone(),
            pair[1]["command"].as_str().unwrap_or_default().to_string(),
        ));
    }
    // The actual callback's retired/eligible/outside guards must all exist,
    // including the final CLEAR check. Never infer eligibility from a partial
    // or unfamiliar script -- in that case the witness is not installed.
    if checks.len() < 10 || checks.last().map(|(row, _)| row) != Some(&c("checkevent", &[CLEAR])) {
        return Ok(false);
    }
    let dispatchers = room
        .scenes
        .scenes
        .iter()
        .filter_map(|scene| scene.script_name.as_deref())
        .filter(|label| label.starts_with("MnN2LateDepotDispatch"))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for label in dispatchers {
        let rows = room
            .scripts
            .get_mut(&label)
            .and_then(Value::as_array_mut)
            .with_context(|| format!("depot arrival {label}"))?;
        let fallback = rows
            .last()
            .filter(|row| row["command"] == "sjump")
            .and_then(|row| row["args"][0].as_str())
            .context("depot arrival fallback")?
            .to_owned();
        let start = rows
            .iter()
            .position(|row| row == &c("scall", &["MnN2LateDepotScene"]))
            .context("depot arrival main scene")?;
        rows.splice(
            start..start,
            checks
                .iter()
                .flat_map(|(condition, branch)| [condition.clone(), c(branch, &[&fallback])]),
        );
    }
    Ok(true)
}

/// An existing commuter or shore resident reacts to a real emergency, then
/// returns to the previously authored station. The canonical arrival alone
/// guarantees the actor can walk here without occupying the player. Other
/// entrance paths still hear the original unavoidable main speaker.
fn resident_reaction(
    data: &GameDataSet,
    room: &mut MapModule,
    prefix: &str,
    body: &str,
    pose: &str,
    receipt: &str,
    actor: &str,
    source: (u16, u16),
    origin: (u16, u16),
    callback: Option<&str>,
    steps: &[&str],
    restore_facing: &str,
    arrivals_x: &[u16],
    arrivals_y: &[u16],
) -> Result<()> {
    if !room.objects.iter().any(|o| {
        o.object_identifier.as_deref() == Some(actor)
            && (o.x, o.y) == source
            && o.move_range_x == 0
            && o.move_range_y == 0
    }) {
        return Ok(());
    }
    // The emergency depot callback deliberately gathers evacuees around the
    // benches. Verify its actual relocation instead of assuming the passive
    // Guide source coordinates are the current actor coordinates.
    if let Some(label) = callback {
        let expected = c(
            "moveobject",
            &[actor, &origin.0.to_string(), &origin.1.to_string()],
        );
        if !room
            .scripts
            .get(label)
            .and_then(Value::as_array)
            .is_some_and(|rows| rows.contains(&expected))
        {
            return Ok(());
        }
    } else if source != origin {
        return Ok(());
    }
    let mut at = origin;
    let mut reverse = Vec::new();
    for direction in steps {
        let (dx, dy, opposite) = match *direction {
            "RIGHT" => (1, 0, "LEFT"),
            "LEFT" => (-1, 0, "RIGHT"),
            "DOWN" => (0, 1, "UP"),
            "UP" => (0, -1, "DOWN"),
            _ => return Ok(()),
        };
        let (x, y) = (i32::from(at.0) + dx, i32::from(at.1) + dy);
        let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else {
            return Ok(());
        };
        if !floor(data, room, x, y) || (arrivals_x.contains(&x) && arrivals_y.contains(&y)) {
            return Ok(());
        }
        at = (x, y);
        reverse.push(opposite);
    }
    reverse.reverse();
    let name = |suffix: &str| format!("MnN2Late{prefix}{suffix}");
    let text_label = name("Text");
    let walk = name("Approach");
    let back = name("Return");
    scene_text(room, &text_label)?;
    for (label, directions) in [(&walk, steps), (&back, reverse.as_slice())] {
        let mut moves = directions
            .iter()
            .map(|direction| c("step", &[*direction]))
            .collect::<Vec<_>>();
        moves.push(c("step_end", &[]));
        put(room, label, moves);
    }
    for (phase, target) in [("Before", name("Act")), ("After", name("Restore"))] {
        let root = name(phase);
        let y = format!("{root}Y");
        let mut check_x = vec![c("readvar", &["VAR_XCOORD"])];
        for x in arrivals_x {
            check_x.push(c("ifequal", &[&x.to_string(), &y]));
        }
        check_x.push(c("end", &[]));
        put(room, &root, check_x);
        let mut check_y = vec![c("readvar", &["VAR_YCOORD"])];
        for at in arrivals_y {
            check_y.push(c("ifequal", &[&at.to_string(), &target]));
        }
        check_y.push(c("end", &[]));
        put(room, &y, check_y);
    }
    let mut react = vec![
        c("applymovement", &[actor, &walk]),
        c("faceobject", &[actor, "PLAYER"]),
        c("showemote", &["EMOTE_SHOCK", actor, "15"]),
        c("setlasttalked", &[actor]),
    ];
    react.extend(say(&text_label));
    react.extend([c("setlasttalked", &["-1"]), c("end", &[])]);
    put(room, &name("Act"), react);
    let response = name("ResponseText");
    scene_text(room, &response)?;
    let mut restore = vec![
        c("faceobject", &[actor, "PLAYER"]),
        c("setlasttalked", &[actor]),
    ];
    restore.extend(say(&response));
    restore.extend([
        c("setlasttalked", &["-1"]),
        c("applymovement", &[actor, &back]),
        c("turnobject", &[actor, restore_facing]),
        c("end", &[]),
    ]);
    put(room, &name("Restore"), restore);
    let rows = room
        .scripts
        .get_mut(body)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("reaction body {body}"))?;
    let start = rows
        .iter()
        .position(|r| r == &c("scall", &[pose]))
        .context("canonical reaction before main speaker")?;
    rows.insert(start, c("scall", &[&name("Before")]));
    let end = rows
        .iter()
        .position(|r| r == &c("setevent", &[receipt]))
        .context("canonical reaction cleanup before receipt")?;
    rows.insert(end, c("scall", &[&name("After")]));
    Ok(())
}

fn edit<F>(data: &mut GameDataSet, id: &str, run: F) -> Result<()>
where
    F: FnOnce(&mut GameDataSet, &mut MapModule) -> Result<()>,
{
    let mut room = data
        .maps
        .remove(id)
        .with_context(|| format!("late cinematic map {id}"))?;
    let old = room.scripts.clone();
    run(data, &mut room)?;
    refresh_event_section(&mut room);
    let name = &room.id;
    let body = &room.scripts;
    let changed: BTreeSet<String> = body
        .iter()
        .filter(|(label, source)| old.get(label.as_str()) != Some(*source))
        .map(|(label, _)| label.clone())
        .collect();
    // Only replace changed programs; other overlays may provide typed
    // commands or text whose source mirror intentionally differs.
    macro_rules! update {
        ($field:ident,$parse:ident) => {{
            room.$field.retain(|r| !changed.contains(&r.source_script));
            room.$field.extend(
                crate::$parse(name, body)?
                    .into_iter()
                    .filter(|r| changed.contains(&r.source_script)),
            );
        }};
    }
    update!(script_flag_commands, parse_script_flag_commands);
    update!(script_control_commands, parse_script_control_commands);
    update!(script_text_commands, parse_script_text_commands);
    room.script_text_bodies.extend(
        crate::parse_script_text_bodies(name, body)?
            .into_iter()
            .filter(|(key, _)| changed.contains(key)),
    );
    update!(script_object_commands, parse_script_object_commands);
    update!(script_runtime_commands, parse_script_runtime_commands);
    update!(script_variable_commands, parse_script_variable_commands);
    update!(script_audio_commands, parse_script_audio_commands);
    update!(script_block_changes, parse_script_block_changes);
    update!(scripted_trainer_battles, parse_scripted_trainer_battles);
    // Reload after a real battle is a typed map mutation (not a generic
    // runtime command). This keeps native win/whiteout/reentry semantics.
    let names = data
        .runtime_map_metadata
        .values()
        .map(|m| (m.constant.clone(), m.name.clone()))
        .collect::<BTreeMap<_, _>>();
    room.script_map_commands
        .retain(|r| !changed.contains(&r.source_script));
    room.script_map_commands.extend(
        crate::parse_script_map_commands(name, body, &names)?
            .into_iter()
            .filter(|r| changed.contains(&r.source_script)),
    );
    room.script_movements
        .retain(|r| !changed.contains(&r.label));
    room.script_movements.extend(
        crate::parse_script_movements(name, body, &room.script_object_commands)?
            .into_iter()
            .filter(|r| changed.contains(&r.label)),
    );
    room.trainer_scripts.extend(
        crate::parse_trainer_scripts(name, body)?
            .into_iter()
            .filter(|(k, _)| changed.contains(k)),
    );
    // Imported radio scripts can exist in more than one map. Do not let
    // an unchanged copy in a later map overwrite another map's updated
    // source label in the shared split manifest.
    let mut split = room.clone();
    split.scripts.retain(|key, _| changed.contains(key));
    split
        .script_text_bodies
        .retain(|key, _| changed.contains(key));
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        id,
        room.attributes
            .map_scripts_label
            .as_deref()
            .context("late script section")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("late event section")?,
        &split,
    )?;
    data.maps.insert(id.into(), room);
    Ok(())
}
impl GameDataSet {
    pub fn materialize_cinematic_late(
        &mut self,
        _files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        let constants = &mut self.story_event_script_constants;
        let last = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .filter_map(|(_, v)| u16::try_from(*v).ok())
            .max()
            .context("late flags")?;
        for (i, key) in [
            BRIEF,
            DECK,
            GUARD,
            SHIP,
            DEPOT_INTRO,
            SORT,
            STUDIO,
            YARD,
            TOWER,
            HANDOFF,
            CEDAR,
            B1,
            B2,
            B3,
            B4,
            HARBOR,
            ELY,
            HOME,
        ]
        .iter()
        .enumerate()
        {
            ensure!(
                constants
                    .global
                    .insert(
                        (*key).into(),
                        i64::from(
                            last.checked_add(i as u16 + 1)
                                .context("event flag capacity")?
                        )
                    )
                    .is_none(),
                "duplicate late flag {key}"
            );
        }
        // The cargo encounter has an independent trainer identity, with the
        // same established battle art/AI and locally appropriate partners.
        let mut guard_trainer = self
            .trainers
            .get("MN_RADIO_PAX")
            .context("freight guard template")?
            .clone();
        let class = guard_trainer.trainer_class.clone();
        let number = self
            .trainers
            .trainers
            .values()
            .filter(|t| t.trainer_class == class)
            .filter_map(|t| self.story_event_script_constants.global.get(&t.trainer_id))
            .copied()
            .max()
            .context("freight trainer number")?
            + 1;
        ensure!(number <= 255, "freight guard trainer capacity");
        guard_trainer.trainer_id = "MN_N2_NORTH_BELL_GUARD".into();
        guard_trainer.name = "VOSS".into();
        let partner = guard_trainer.party.get_mut(1).context("freight partner")?;
        let mon = self.create_pokemon("TROLLURE", partner.level, partner.dvs)?;
        partner.species = "TROLLURE".into();
        partner.moves = mon.moves;
        self.trainers.insert(guard_trainer)?;
        self.story_event_script_constants
            .global
            .insert("MN_N2_NORTH_BELL_GUARD".into(), number);

        edit(self, "MnDuluth", |data, room| {
            intro(
                data,
                room,
                "DuluthCargo",
                "SPRITE_SCIENTIST",
                &[
                    (DEPOT, true),
                    (SIGNAL, false),
                    (RESTORED, false),
                    ("EVENT_MN_GYM_8_DEFEATED", false),
                ],
                BRIEF,
            )?;
            followup(
                data,
                room,
                "MnN2LateDuluthCargoScene",
                BRIEF,
                "MN_N2_LATE_DULUTHCARGO",
                "DockCaptain",
                "SPRITE_COOLTRAINER_F",
            )?;
            intro(
                data,
                room,
                "HarborThanks",
                "SPRITE_SCIENTIST",
                &[(RESTORED, true)],
                HARBOR,
            )?;
            Ok(())
        })?;
        edit(self, "MnDuluthOreDeck", |data, room| {
            intro(
                data,
                room,
                "NorthBellDeck",
                "SPRITE_SAILOR",
                &[
                    (DEPOT, true),
                    (SIGNAL, false),
                    (RESTORED, false),
                    ("EVENT_MN_GYM_8_DEFEATED", false),
                ],
                DECK,
            )?;
            let scene = room
                .scripts
                .get_mut("MnN2LateNorthBellDeckScene")
                .and_then(Value::as_array_mut)
                .context("deck brief scene")?;
            let at = scene
                .iter()
                .position(|row| row == &c("setevent", &[DECK]))
                .context("deck brief receipt")?;
            scene.insert(at, c("setevent", &[BRIEF]));
            Ok(())
        })?;
        edit(self, "MnDuluthOreHold", |data, room| {
            const BATTLE: &str = "MnN2LateFreightBattle";
            const DONE: &str = "MnN2LateFreightCleared";
            scene_text(room, "MnN2LateFreightText")?;
            scene_text(room, "MnN2LateFreightWon")?;
            scene_text(room, "MnN2LateFreightLost")?;
            let pose = stage(
                data,
                room,
                "FreightGuard",
                "SPRITE_ROCKET",
                "MnN2LateFreightText",
            );
            let mut rows = guard(GUARD, true, "MnN2LateFreightConfront");
            rows.push(c("sjump", &[DONE]));
            put(room, BATTLE, rows);
            let mut confrontation = vec![c("scall", &[&pose])];
            confrontation.extend(say("MnN2LateFreightText"));
            confrontation.extend([
                c(
                    "winlosstext",
                    &["MnN2LateFreightWon", "MnN2LateFreightLost"],
                ),
                c("loadtrainer", &[&class, "MN_N2_NORTH_BELL_GUARD"]),
                c("startbattle", &[]),
                c("reloadmapafterbattle", &[]),
                c("setevent", &[GUARD]),
                c("sjump", &[DONE]),
            ]);
            put(room, "MnN2LateFreightConfront", confrontation);
            scene_text(room, "MnN2LateCaptainText")?;
            let captain = stage(
                data,
                room,
                "FreightCaptain",
                "SPRITE_COOLTRAINER_F",
                "MnN2LateCaptainText",
            );
            let mut done = vec![c("disappear", &["MN_N2_LATE_FREIGHTGUARD"])];
            // The captain's existing manifest now has a real local source:
            // the permanent loader hands over his copied cargo tag after
            // Voss's genuine defeat. Keep the three optional conveyor
            // controls, their item flags and the player's landing unchanged.
            const LOADER:&str="MnBellLoader";
            let show_loader=(room.attributes.width,room.attributes.height)==(10,6)
                && room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(LOADER)&&o.script==LOADER
                    && (o.x,o.y)==(2,7)&&o.move_range_x==0&&o.move_range_y==0)
                && [(3,7),(4,7),(5,7),(6,7),(6,8)].into_iter().all(|(x,y)|floor(data,room,x,y))
                && room.events.bg_events.iter().any(|e|(e.x,e.y)==(10,5)&&e.script=="MnBellGold");
            if show_loader {
                for (label,steps) in [("MnN2LateFreightLoaderWalk",&["RIGHT","RIGHT","RIGHT","RIGHT","DOWN"][..]),
                    ("MnN2LateFreightLoaderReturn",&["UP","LEFT","LEFT","LEFT","LEFT"][..])] {
                    let mut moves=steps.iter().map(|dir|c("step", &[*dir])).collect::<Vec<_>>();moves.push(c("step_end", &[]));
                    put(room,label,moves);
                }
                put(room,"MnN2LateFreightLoaderEnd",end());
                for (label,local) in [("MnN2LateFreightLoaderIfLocal","MnN2LateFreightLoaderAct"),
                    ("MnN2LateFreightLoaderReturnIfLocal","MnN2LateFreightLoaderRestore")] {
                    put(room,label,vec![c("readvar", &["VAR_XCOORD"]),c("ifnotequal", &["8","MnN2LateFreightLoaderEnd"]),
                        c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["10","MnN2LateFreightLoaderEnd"]),c("sjump", &[local])]);
                }
                scene_text(room, "MnN2LateFreightLoaderText")?;
                let mut acted=vec![c("appear", &[LOADER]),c("applymovement", &[LOADER,"MnN2LateFreightLoaderWalk"]),
                    c("faceobject", &[LOADER,"PLAYER"]),c("showemote", &["EMOTE_HAPPY",LOADER,"12"]),c("setlasttalked", &[LOADER])];
                acted.extend(say("MnN2LateFreightLoaderText"));acted.push(c("end", &[]));put(room,"MnN2LateFreightLoaderAct",acted);
                put(room,"MnN2LateFreightLoaderRestore",vec![c("applymovement", &[LOADER,"MnN2LateFreightLoaderReturn"]),
                    c("turnobject", &[LOADER,"RIGHT"]),c("setlasttalked", &["-1"]),c("end", &[])]);
                done.push(c("scall", &["MnN2LateFreightLoaderIfLocal"]));
            }
            done.push(c("scall", &[&captain]));
            done.extend(say("MnN2LateCaptainText"));
            done.extend([
                c("setevent", &[BRIEF]),
                c("setevent", &[SHIP]),
                c("disappear", &["MN_N2_LATE_FREIGHTCAPTAIN"]),
            ]);
            if show_loader {done.push(c("scall", &["MnN2LateFreightLoaderReturnIfLocal"]));}
            done.push(c("end", &[]));
            put(room, DONE, done);
            scene_table(
                data,
                room,
                "Freight",
                &[
                    (DEPOT, true),
                    (SIGNAL, false),
                    (RESTORED, false),
                    ("EVENT_MN_GYM_8_DEFEATED", false),
                    (SHIP, false),
                ],
                BATTLE,
            );
            for existing in ["MnBellLoader", "MnBellCadet"] {
                let old = room
                    .scripts
                    .remove(existing)
                    .with_context(|| format!("cargo contact {existing}"))?;
                let fallback = format!("MnN2Late{existing}Ordinary");
                room.scripts.insert(fallback.clone(), old);
                let mut rows = guard(DEPOT, true, &fallback);
                rows.extend(guard(SIGNAL, false, &fallback));
                rows.extend(guard(RESTORED, false, &fallback));
                rows.extend(guard(SHIP, false, &fallback));
                rows.push(c("sjump", &[BATTLE]));
                put(room, existing, rows);
            }
            Ok(())
        })?;
        edit(self, "MnDuluthHarborWorkshop", |data, room| {
            let original = room
                .scripts
                .get_mut("MN_HARBOR_RECEIVER")
                .and_then(Value::as_array_mut)
                .context("harbor receiver")?;
            let at = original
                .iter()
                .position(|row| row == &c("opentext", &[]))
                .context("harbor evidence scene")?;
            original.splice(
                at..at,
                [
                    c("checkevent", &[RESTORED]),
                    c("iftrue", &["MnN2LateReceiverAccept"]),
                    c("checkflag", &["ENGINE_RISINGBADGE"]),
                    c("iftrue", &["MnN2LateReceiverAccept"]),
                    c("checkevent", &[SHIP]),
                    c("iffalse", &["MnN2LateReceiverShip"]),
                    c("sjump", &["MnN2LateReceiverAccept"]),
                ],
            );
            let accept = original.split_off(at + 7);
            // The accepted native manifest can now be physically compared at
            // the real receiver. This scene is still on the original required
            // interaction, not an additional flag, errand or hidden note.
            const ENGINEER: &str = "MN_HARBOR_RECEIVER";
            let origin_ok = room.objects.iter().any(|actor| {
                actor.object_identifier.as_deref() == Some(ENGINEER)
                    && (actor.x, actor.y) == (11,5)
                    && actor.move_range_x == 0 && actor.move_range_y == 0
            });
            let console_role = room.blocks.get(3 * usize::from(room.attributes.width) + 6)
                .and_then(|block| data.tilesets.get(&room.attributes.tileset_name)
                    .and_then(|bank| bank.collision.get(&format!("{block:02x}"))))
                .and_then(|roles| roles.first()).map(String::as_str);
            let console_ok = floor(data, room, 12, 5)
                && matches!(console_role, Some("WALL" | "RADIO"));
            if origin_ok && console_ok {
                // Only the last branch is the new, genuine North Bell receipt.
                // All retired, alternate-player and previously-restored paths
                // retain their existing original receiver script and timings.
                let root = room.scripts.get_mut("MN_HARBOR_RECEIVER")
                    .and_then(Value::as_array_mut).context("harbor acceptance")?;
                ensure!(root.last() == Some(&c("sjump", &["MnN2LateReceiverAccept"])),
                    "harbor manifest acceptance preimage");
                *root.last_mut().unwrap() = c("sjump", &["MnN2LateReceiverStage"]);
                put(room,"MnN2LateReceiverStage",vec![
                    c("readvar", &["VAR_XCOORD"]),
                    c("ifequal", &["10","MnN2LateReceiverStageY"]),
                    c("sjump", &["MnN2LateReceiverAccept"]),
                ]);
                put(room,"MnN2LateReceiverStageY",vec![
                    c("readvar", &["VAR_YCOORD"]),
                    c("ifequal", &["5","MnN2LateReceiverAct"]),
                    c("sjump", &["MnN2LateReceiverAccept"]),
                ]);
                put(room,"MnN2LateReceiverMoveIn",vec![c("step", &["RIGHT"]),c("step_end", &[])]);
                put(room,"MnN2LateReceiverMoveOut",vec![c("step", &["LEFT"]),c("step_end", &[])]);
                scene_text(room, "MnN2LateReceiverManifestText")?;
                scene_text(room, "MnN2LateReceiverSignalText")?;
                let mut acted = say("MnN2LateReceiverManifestText");
                acted.extend([
                    c("applymovement", &[ENGINEER,"MnN2LateReceiverMoveIn"]),
                    c("turnobject", &[ENGINEER,"DOWN"]),
                    c("showemote", &["EMOTE_SHOCK",ENGINEER,"12"]),
                ]);
                acted.extend(say("MnN2LateReceiverSignalText"));
                acted.extend([
                    c("applymovement", &[ENGINEER,"MnN2LateReceiverMoveOut"]),
                    c("faceobject", &[ENGINEER,"PLAYER"]),
                    c("sjump", &["MnN2LateReceiverAccept"]),
                ]);
                put(room,"MnN2LateReceiverAct",acted);
            }
            put(room, "MnN2LateReceiverAccept", accept);
            scene_text(room, "MnN2LateReceiverShipText")?;
            let mut reject = say("MnN2LateReceiverShipText");
            reject.extend([c("setevent", &[BRIEF]), c("end", &[])]);
            put(room, "MnN2LateReceiverShip", reject);
            scene_text(room, "MN_HARBOR_RECEIVERText")?;
            // The distress call predates the false-evacuation intervention.
            // Do not send the player directly to Hale before Gale can stop
            // the evacuation. Preserve both older intake/restored return
            // programs and their existing receipt order.
            let next = room.scripts.get_mut("MN_HARBOR_RECEIVERDone")
                .and_then(Value::as_array_mut).context("actual harbor return program")?;
            ensure!(next.last()==Some(&c("jumptextfaceplayer", &["MN_HARBOR_RECEIVERDoneText"]))
                && next.contains(&c("checkevent", &[RESTORED])) && next.contains(&c("checkevent", &[LINK])),
                "actual harbor return receipt order changed");
            let last=next.len()-1;
            next.splice(last..last,[
                c("checkevent", &[CLEAR]),c("iftrue", &["MnN2LateHarborRadioClear"]),
                c("checkevent", &[ALERT]),c("iftrue", &["MnN2LateHarborAlarmActive"]),
            ]);
            for (branch,label) in [("MnN2LateHarborRadioClear","MnN2LateHarborRadioClearText"),
                ("MnN2LateHarborAlarmActive","MnN2LateHarborAlarmActiveText")] {
                put(room,branch,vec![c("jumptextfaceplayer", &[label])]);
            }
            scene_text(room, "MnOverhaulHarborDirectionsText")?;
            scene_text(room, "MN_HARBOR_RECEIVERDoneText")?;
            scene_text(room, "MnN2LateHarborAlarmActiveText")?;
            scene_text(room, "MnHarborIntakeReturnText")?;
            scene_text(room, "MnN2LateHarborRadioClearText")?;
            Ok(())
        })?;
        edit(self, "MnGrandMarais", |data, room| {
            // MnRadioAlert is also imported by Cedar Tackle for a legacy
            // save. The compiled interpreter resolves script labels globally,
            // so this fully staged shore alarm needs a genuinely unique body.
            let legacy = room
                .scripts
                .get("MnRadioAlert")
                .context("legacy shore alarm")?
                .clone();
            room.scripts.insert("MnN2LateMaraisAlert".into(), legacy);
            for scene in &mut room.scenes.scenes {
                if scene.script_name.as_deref() == Some("MnRadioAlert") {
                    scene.script_name = Some("MnN2LateMaraisAlert".into());
                }
            }
            for row in &mut room.map_script_section_commands {
                if row.command == "scene_script"
                    && row.args.first().is_some_and(|a| a == "MnRadioAlert")
                {
                    row.args[0] = "MnN2LateMaraisAlert".into();
                }
            }
            if let Some(josie) = room
                .scripts
                .get_mut("MN_RADIO_JOSIE")
                .and_then(Value::as_array_mut)
            {
                for row in josie {
                    if row == &c("scall", &["MnRadioAlert"]) {
                        *row = c("scall", &["MnN2LateMaraisAlert"]);
                    }
                }
            }
            scene_text(room, "MnN2LateMaraisAlarmText")?;
            let pose = stage(
                data,
                room,
                "MaraisAlarm",
                "SPRITE_SCIENTIST",
                "MnN2LateMaraisAlarmText",
            );
            let original = room
                .scripts
                .get_mut("MnN2LateMaraisAlert")
                .and_then(Value::as_array_mut)
                .context("Grand Marais alert")?;
            for row in original.iter_mut() {
                if row == &c("writetext", &["MnRadioAlarmText"]) {
                    *row = c("writetext", &["MnN2LateMaraisAlarmText"]);
                }
            }
            let at = original
                .iter()
                .position(|row| row == &c("opentext", &[]))
                .context("Marais alarm text")?;
            original.splice(
                at..at,
                [
                    // Sound the warning before the resident reacts, not
                    // after the explanation by Gale.
                    c("playsound", &["SFX_HEAL_BELL"]),
                    c("waitsfx", &[]),
                    c("scall", &[&pose]),
                ],
            );
            let done = original
                .iter()
                .position(|row| row == &c("setevent", &[ALERT]))
                .context("real alarm receipt")?;
            original.insert(done + 1, c("disappear", &["MN_N2_LATE_MARAISALARM"]));
            followup(
                data,
                room,
                "MnN2LateMaraisAlert",
                ALERT,
                "MN_N2_LATE_MARAISALARM",
                "AlarmJosie",
                "SPRITE_MN_TRAIL_PHOTOGRAPHER",
            )?;
            let alert = room
                .scripts
                .get_mut("MnN2LateMaraisAlert")
                .and_then(Value::as_array_mut)
                .context("alarm Lena handoff")?;
            let at = alert
                .iter()
                .position(|row| row == &c("scall", &["MnN2LateAlarmJosieStage"]))
                .context("alarm Lena staging")?;
            alert.insert(at, c("disappear", &["MN_RADIO_JOSIE"]));
            let at = alert
                .iter()
                .position(|row| row == &c("disappear", &["MN_N2_LATE_ALARMJOSIE"]))
                .context("alarm Lena exit")?;
            alert.insert(at + 1, c("appear", &["MN_RADIO_JOSIE"]));
            resident_reaction(
                data,
                room,
                "MaraisShoreWitness",
                "MnN2LateMaraisAlert",
                &pose,
                ALERT,
                "MNGRANDMARAIS_NPC3",
                (12, 11),
                (12, 11),
                None,
                &["RIGHT"],
                "DOWN",
                &[15],
                &[9],
            )?;
            intro(
                data,
                room,
                "GaleHandoff",
                "SPRITE_SCIENTIST",
                &[(CLEAR, true), (RESTORED, false)],
                HANDOFF,
            )?;
            // Pay off the exact earlier frightened resident, not another
            // disposable generic witness. The pilot lands (15,11), while
            // the genuine Center exit lands (15,9). Same authentic short
            // path as the earlier alarm, with no blocked actor/warp cell.
            resident_reaction(data,room,"MaraisShoreReturn","MnN2LateGaleHandoffScene","MnN2LateGaleHandoffStage",HANDOFF,
                "MNGRANDMARAIS_NPC3",(12,11),(12,11),None,&["RIGHT"],"DOWN",&[15],&[9,11],
            )?;
            if let Some(acted)=room.scripts.get_mut("MnN2LateMaraisShoreReturnAct").and_then(Value::as_array_mut) {
                let emote=acted.iter_mut().find(|r|**r==c("showemote", &["EMOTE_SHOCK","MNGRANDMARAIS_NPC3","15"]))
                    .context("the returning student really shows relief")?;
                *emote=c("showemote", &["EMOTE_HAPPY","MNGRANDMARAIS_NPC3","15"]);
            }
            Ok(())
        })?;
        edit(self, "MnStPaulUnionDepot", |data, room| {
            intro(
                data,
                room,
                "Depot",
                "SPRITE_POKEFAN_F",
                &[
                    (ALERT, true),
                    (SIGNAL, true),
                    (CLEAR, false),
                    (RESTORED, false),
                    ("EVENT_MN_GYM_8_DEFEATED", false),
                    ("EVENT_MN_INTAKE_FIRST_SEEN", false),
                    ("EVENT_MN_REED_BOUNDARY_DEFEATED", false),
                    ("EVENT_MN_BASIN_BACKSTAIR", false),
                ],
                DEPOT_INTRO,
            )?;
            if align_depot_arrival_with_emergency_staff(room)? {
                resident_reaction(
                    data,
                    room,
                    "DepotPassengerWitness",
                    "MnN2LateDepotScene",
                    "MnN2LateDepotStage",
                    DEPOT_INTRO,
                    "MN_ST_PAUL_DEPOT_WAITING_PASSENGER",
                    (12, 20),
                    (13, 16),
                    Some("MnRadioStaff"),
                    &["RIGHT", "RIGHT", "DOWN", "DOWN", "DOWN", "DOWN"],
                    "RIGHT",
                    &[14, 15, 16, 17],
                    &[22, 23],
                )?;
            }
            Ok(())
        })?;
        edit(self, "MnDepotSorting", |data, room| {
            intro(
                data,
                room,
                "Sorting",
                "SPRITE_CLERK",
                &[
                    (ALERT, true),
                    (CLEAR, false),
                    ("EVENT_MN_RADIO_ICE_POWER", false),
                ],
                SORT,
            )?;
            depot_directory::sorting(room)?;
            Ok(())
        })?;
        edit(self, "MnDepotExchange", |_, room| {
            depot_directory::exchange(room)?;
            ensure!(room.scripts.contains_key("MnRadioROOKAfterText")
                && room.events.bg_events.iter().any(|e| (e.x,e.y,e.script.as_str())==(27,13,"MnRadioBreaker")),
                "actual Exchange breaker above Rook");
            Ok(())
        })?;
        edit(self, "MnDepotVault", |_, room| {
            ensure!(room.scripts.contains_key("MnRadioPAXAfterText")
                && room.events.warps.iter().any(|e| (e.x,e.y)==(3,3)),"actual west vault lift");
            Ok(())
        })?;
        edit(self, "MnIceStudio", |data, room| {
            intro(
                data,
                room,
                "Studio",
                "SPRITE_SCIENTIST",
                &[(ALERT, true), (CLEAR, false)],
                STUDIO,
            )?;
            studio_playback::install(data, room)?;
            Ok(())
        })?;
        manor_echoes::install(self)?;
        edit(self, "MnDepotYard", |data, room| {
            intro(
                data,
                room,
                "Yard",
                "SPRITE_SAILOR",
                &[("EVENT_MN_RADIO_ICE_FEED", true), (CLEAR, false)],
                YARD,
            )?;
            ensure!(room.events.bg_events.iter().any(|e|(e.x,e.y,e.script.as_str())==(43,19,"MnRadioShunt"))
                && room.events.warps.iter().any(|w|(w.x,w.y)==(41,3)),
                "actual red token slot and northeast uplink");
            Ok(())
        })?;
        edit(self, "MnDepotRings", |_, room| {
            ensure!(room.events.warps.iter().any(|w|(w.x,w.y)==(5,31))
                && room.events.warps.iter().any(|w|(w.x,w.y)==(41,3)), "actual sorting loop lift endpoints");
            Ok(())
        })?;
        edit(self, "MnDepotUplink", |_, room| {
            ensure!(room.events.warps.iter().any(|w|(w.x,w.y)==(41,31))
                && room.events.warps.iter().any(|w|(w.x,w.y)==(5,31))
                && room.events.warps.iter().any(|w|(w.x,w.y)==(21,3)), "actual separated uplink doors");
            Ok(())
        })?;
        edit(self, "MnIceTransmitter", |data, room| {
            intro(
                data,
                room,
                "Tower",
                "SPRITE_SCIENTIST",
                &[
                    ("EVENT_MN_RADIO_ICE_FEED", true),
                    ("EVENT_MN_RADIO_ICE_TRAIN", true),
                    (CLEAR, false),
                ],
                TOWER,
            )?;
            put(
                room,
                "MnN2LateBellApproach",
                vec![
                    c("checkevent", &["EVENT_MN_RADIO_ICE_BELL"]),
                    c("iftrue", &["MnN2LateBellEnd"]),
                    c("setlasttalked", &["MN_RADIO_BELL"]),
                    c("sjump", &["MN_RADIO_BELL"]),
                ],
            );
            put(room, "MnN2LateBellEnd", end());
            for (x, y) in [(9, 8), (8, 7), (10, 7), (9, 9)] {
                if floor(data, room, x, y) {
                    room.events.coord_events.push(CoordEvent {
                        x,
                        y,
                        scene_id: String::new(),
                        script_name: "MnN2LateBellApproach".into(),
                    });
                }
            }
            scene_text(room, "MnN2LateTowerTechText")?;
            let pose = stage(
                data,
                room,
                "TowerTech",
                "SPRITE_SCIENTIST",
                "MnN2LateTowerTechText",
            );
            let mut after = vec![c("disappear", &["MN_RADIO_BELL"])];
            after.extend(say("MnRadioBellText"));
            after.push(c("scall", &[&pose]));
            after.extend(say("MnN2LateTowerTechText"));
            after.extend([c("disappear", &["MN_N2_LATE_TOWERTECH"]), c("end", &[])]);
            put(room, "MnRadioBellDone", after);
            // After Bell falls, the same technician who pointed out the
            // microphone returns to witness the actual transmission. Only
            // install the acted version on the clear canonical control lane:
            // changing the lamp must not move a player or any game event.
            const TECH: &str = "MN_N2_LATE_TOWERTECH";
            let tech_origin = room.objects.iter()
                .find(|o| o.object_identifier.as_deref() == Some(TECH))
                .map(|o| (o.x,o.y));
            if let Some((ox,oy)) = tech_origin
                && [(5,6),(6,6),(7,6)].into_iter().all(|(x,y)| floor(data,room,x,y))
            {
                let mut mic = room.scripts.get("MnRadioMic").and_then(Value::as_array)
                    .context("transmitter microphone")?.clone();
                let at = mic.iter().position(|r| r == &c("scall", &["MnRadioLights"]))
                    .context("transmitter lamp control")?;
                let fallback = mic.split_off(at);
                // Authenticate the whole old successful sequence: preserve
                // the actual lamp change and broadcast before the CLEAR receipt.
                let mut expected = vec![c("scall", &["MnRadioLights"]),c("refreshmap", &[])];
                expected.extend(say("MnRadioLiveText"));
                expected.extend([c("setevent", &[CLEAR]),c("jumptext", &["MnRadioReturnText"])]);
                ensure!(fallback == expected, "unexpected transmitter broadcast preimage");
                put(room,"MnN2LateRadioMicFallback", fallback);
                mic.extend([
                    c("readvar", &["VAR_XCOORD"]),
                    c("ifequal", &["9","MnN2LateRadioMicY"]),
                    c("sjump", &["MnN2LateRadioMicFallback"]),
                ]);
                put(room,"MnRadioMic",mic);
                put(room,"MnN2LateRadioMicY",vec![
                    c("readvar", &["VAR_YCOORD"]),
                    c("ifequal", &["6","MnN2LateRadioMicAct"]),
                    c("sjump", &["MnN2LateRadioMicFallback"]),
                ]);
                put(room,"MnN2LateRadioTechIn",vec![c("step", &["RIGHT"]),c("step", &["RIGHT"]),c("step_end", &[])]);
                put(room,"MnN2LateRadioTechOut",vec![c("step", &["LEFT"]),c("step", &["LEFT"]),c("step_end", &[])]);
                scene_text(room, "MnN2LateRadioTechReadyText")?;
                scene_text(room, "MnN2LateRadioTechClearText")?;
                let mut acted = vec![
                    c("moveobject", &[TECH,"5","6"]),
                    c("appear", &[TECH]),
                    c("applymovement", &[TECH,"MnN2LateRadioTechIn"]),
                    c("turnobject", &[TECH,"UP"]),
                    c("setlasttalked", &[TECH]),
                ];
                acted.extend(say("MnN2LateRadioTechReadyText"));
                acted.extend([c("scall", &["MnRadioLights"]),c("refreshmap", &[])]);
                acted.extend(say("MnRadioLiveText"));
                acted.extend([
                    c("setevent", &[CLEAR]),
                    c("faceobject", &[TECH,"PLAYER"]),
                    c("showemote", &["EMOTE_HAPPY",TECH,"12"]),
                ]);
                acted.extend(say("MnN2LateRadioTechClearText"));
                acted.extend(say("MnRadioReturnText"));
                acted.extend([
                    c("setlasttalked", &["-1"]),
                    c("applymovement", &[TECH,"MnN2LateRadioTechOut"]),
                    c("disappear", &[TECH]),
                    c("moveobject", &[TECH,&ox.to_string(),&oy.to_string()]),
                    c("end", &[]),
                ]);
                put(room,"MnN2LateRadioMicAct",acted);
            }
            Ok(())
        })?;
        for (id, prefix) in [
            ("MnMaraisCedarApproach", "CedarApproach"),
            ("MnBoundaryWaters", "BoundaryApproach"),
        ] {
            edit(self, id, |data, room| {
                // The Cedar route's upper stone stair reaches the optional
                // Kettle; the rescue must pass west through the shore gate
                // and use the *upper* west exit of Route 12, not Ely.
                intro(
                    data,
                    room,
                    prefix,
                    "SPRITE_FISHER",
                    &[(CLEAR, true), (RESTORED, false)],
                    HANDOFF,
                )?;
                Ok(())
            })?;
        }
        edit(self, "MnBoundaryWatersSurveyShelter", |data, room| {
            intro(
                data,
                room,
                "Cedar",
                "SPRITE_SCIENTIST",
                &[(CLEAR, true), (RESTORED, false), (CHIEF, false)],
                CEDAR,
            )?;
            let pose = stage(
                data,
                room,
                "CedarReveal",
                "SPRITE_SCIENTIST",
                "MnN2LateCedarRevealText",
            );
            scene_text(room, "MnN2LateCedarRevealText")?;
            let mut reveal = vec![
                c("checkevent", &[LINK]),
                c("iftrue", &["MnCedarSteps"]),
                c("checkevent", &[CHIEF]),
                c("iffalse", &["MnN2LateCedarRevealWait"]),
            ];
            reveal.extend(say("MnArcLinkText"));
            reveal.push(c("setevent", &[LATCH]));
            reveal.push(c("scall", &[&pose]));
            reveal.extend(say("MnN2LateCedarRevealText"));
            reveal.extend([
                c("setevent", &[LINK]),
                c("changeblock", &["12", "8", "10"]),
                c("refreshmap", &[]),
                c("disappear", &["MN_N2_LATE_CEDARREVEAL"]),
                c("jumptext", &["MnCedarOpenedText"]),
            ]);
            // Give the rack reveal to the permanent shop assistant. The
            // actor must stand on the floor immediately west of the rack
            // when it changes. Retain the old scene for unusual radio entry
            // positions or a future altered interior layout.
            const ASSISTANT: &str = "MN_BOUNDARY_SURVEY_ASSISTANT";
            let path = [(4,3),(5,3),(6,3),(7,3),(8,3),(9,3),(10,3),(11,3),
                (11,4),(11,5),(11,6),(11,7),(11,8)];
            if room.objects.iter().any(|o| {
                o.object_identifier.as_deref() == Some(ASSISTANT)
                    && (o.x,o.y) == (3,3)
                    && o.move_range_x == 0 && o.move_range_y == 0
            }) && path.into_iter().all(|(x,y)| floor(data,room,x,y)) {
                for (label, steps) in [
                    ("MnN2LateCedarAssistantRack", ["RIGHT","RIGHT","RIGHT","RIGHT","RIGHT","RIGHT","RIGHT","RIGHT","DOWN","DOWN","DOWN","DOWN","DOWN"]),
                    ("MnN2LateCedarAssistantDesk", ["UP","UP","UP","UP","UP","LEFT","LEFT","LEFT","LEFT","LEFT","LEFT","LEFT","LEFT"]),
                ] {
                    let mut moves = steps.into_iter().map(|dir| c("step", &[dir])).collect::<Vec<_>>();
                    moves.push(c("step_end", &[]));
                    put(room,label,moves);
                }
                // After the distress call and LATCH, choose the authored
                // staging only from an actual front-door or Hale encounter
                // square. Not from the assistant's own aisle.
                let after_call = reveal.iter().position(|row| row == &c("scall", &[&pose]))
                    .context("Cedar reveal staging")?;
                let fallback = reveal.split_off(after_call);
                put(room,"MnN2LateCedarRevealFallback",fallback);
                reveal.push(c("readvar", &["VAR_XCOORD"]));
                for (x, ys) in [(8, &[5,11][..]), (9,&[4,6,11][..]), (10,&[5][..]),(12,&[4][..])] {
                    let label = format!("MnN2LateCedarRackX{x}");
                    reveal.push(c("ifequal", &[&x.to_string(),&label]));
                    let mut checks = vec![c("readvar", &["VAR_YCOORD"])];
                    for y in ys {
                        checks.push(c("ifequal", &[&y.to_string(),"MnN2LateCedarAssistantReveal"]));
                    }
                    checks.push(c("sjump", &["MnN2LateCedarRevealFallback"]));
                    put(room,&label,checks);
                }
                reveal.push(c("sjump", &["MnN2LateCedarRevealFallback"]));
                let mut acted = vec![
                    c("appear", &[ASSISTANT]),
                    c("applymovement", &[ASSISTANT,"MnN2LateCedarAssistantRack"]),
                    c("faceobject", &[ASSISTANT,"PLAYER"]),
                    c("setlasttalked", &[ASSISTANT]),
                ];
                acted.extend(say("MnN2LateCedarRevealText"));
                acted.extend([
                    c("turnobject", &[ASSISTANT,"RIGHT"]),
                    c("showemote", &["EMOTE_SHOCK",ASSISTANT,"12"]),
                    c("setevent", &[LINK]),
                    c("changeblock", &["12","8","10"]),
                    c("refreshmap", &[]),
                    c("turnobject", &[ASSISTANT,"LEFT"]),
                ]);
                acted.extend(say("MnCedarOpenedText"));
                acted.extend([
                    c("setlasttalked", &["-1"]),
                    c("applymovement", &[ASSISTANT,"MnN2LateCedarAssistantDesk"]),
                    c("turnobject", &[ASSISTANT,"RIGHT"]),
                    c("end", &[]),
                ]);
                put(room,"MnN2LateCedarAssistantReveal",acted);
            }
            put(room, "MnShelterBoatOnAir", reveal);
            put(
                room,
                "MnN2LateCedarRevealWait",
                vec![c("jumptext", &["MnN2LateCedarRevealWaitText"])],
            );
            scene_text(room, "MnN2LateCedarRevealWaitText")?;
            scene_table(
                data,
                room,
                "CedarLegacy",
                &[
                    (CLEAR, true),
                    (CHIEF, true),
                    (LINK, false),
                    (RESTORED, false),
                ],
                "MnShelterBoatOnAir",
            );
            Ok(())
        })?;
        for (id, prefix, flag) in [
            ("MnBoundaryLanding", "Landing", B1),
            ("MnBoundaryReservoir", "Reservoir", B2),
            ("MnBoundaryCrossing", "Crossing", B3),
            ("MnBoundaryIntake", "Intake", B4),
        ] {
            edit(self, id, |data, room| {
                intro(
                    data,
                    room,
                    prefix,
                    if prefix == "Intake" {
                        "SPRITE_TEACHER"
                    } else {
                        "SPRITE_SAILOR"
                    },
                    &[(CLEAR, true), (LINK, true), (RESTORED, false)],
                    flag,
                )?;
                Ok(())
            })?;
        }
        edit(self, "MnEly", |data, room| {
            // The existing league registration script remains the authority
            // on badge ownership; an old save skips all new prerequisites.
            scene_text(room, "MnN2LateElyText")?;
            intro(
                data,
                room,
                "ElyArrival",
                "SPRITE_FISHER",
                &[(RESTORED, true), ("EVENT_MN_GYM_8_DEFEATED", true)],
                ELY,
            )?;
            // North trail arrivals face south into town. The old "straight
            // north" instruction sent them back out the very seam they used.
            // Eino is already stationed by the trail; no new resident.
            const EINO: &str = "MN_ELY_EINO";
            if room.objects.iter().any(|o| {
                o.object_identifier.as_deref() == Some(EINO)
                    && (o.x, o.y) == (21, 5)
                    && o.move_range_x == 0 && o.move_range_y == 0
            }) && [(21,4),(22,4),(22,3),(22,2),(23,2)]
                .into_iter().all(|(x,y)| floor(data, room, x,y))
            {
                for (label, steps) in [
                    ("MnN2LateEinoApproach", ["UP","RIGHT","UP","UP","RIGHT"]),
                    ("MnN2LateEinoReturn", ["LEFT","DOWN","DOWN","LEFT","DOWN"]),
                ] {
                    let mut moves = steps.into_iter().map(|dir| c("step", &[dir])).collect::<Vec<_>>();
                    moves.push(c("step_end", &[]));
                    put(room, label, moves);
                }
                scene_text(room, "MnN2LateEinoArrivalText")?;
                let mut approach = vec![
                    c("appear", &[EINO]),
                    c("applymovement", &[EINO,"MnN2LateEinoApproach"]),
                    c("faceobject", &[EINO,"PLAYER"]),
                    c("showemote", &["EMOTE_HAPPY",EINO,"15"]),
                    c("setlasttalked", &[EINO]),
                ];
                approach.extend(say("MnN2LateEinoArrivalText"));
                approach.extend([
                    c("setlasttalked", &["-1"]),
                    c("applymovement", &[EINO,"MnN2LateEinoReturn"]),
                    c("turnobject", &[EINO,"UP"]),
                    c("setevent", &[ELY]),
                    c("end", &[]),
                ]);
                put(room, "MnN2LateEinoArrival", approach);
                let fallback = room.scripts["MnN2LateElyArrivalScene"].clone();
                room.scripts.insert("MnN2LateElyArrivalFallback".into(), fallback);
                put(room, "MnN2LateElyArrivalScene", vec![
                    c("readvar", &["VAR_XCOORD"]),
                    c("ifequal", &["24","MnN2LateEinoNorth"]),
                    c("ifequal", &["25","MnN2LateEinoNorth"]),
                    c("sjump", &["MnN2LateElyArrivalFallback"]),
                ]);
                put(room, "MnN2LateEinoNorth", vec![
                    c("readvar", &["VAR_YCOORD"]),
                    c("ifequal", &["0","MnN2LateEinoArrival"]),
                    c("sjump", &["MnN2LateElyArrivalFallback"]),
                ]);
            }
            Ok(())
        })?;
        edit(self, "MnDuluthGym", |data, room| {
            scene_text(room, "MnDuluthGymLeaderSeenText")?;
            scene_text(room, "MnDuluthGymLeaderWonText")?;
            // The workshop already gave the restored-water payoff BEFORE
            // this challenge. Never send the player there for a second errand.
            scene_text(room, "MnDuluthGymLeaderGiftText")?;
            scene_text(room, "MnDuluthGymLeaderFullText")?;
            scene_text(room, "MnDuluthGymRematchBeforeChampionVisit0Text")?;
            const NOREK:&str="MnDuluthGymLeader";
            if room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(NOREK)
                && (o.x,o.y)==(9,2) && o.sprite=="SPRITE_MN_LEADER_NOREK")
                && [(8,2),(8,3)].into_iter().all(|(x,y)|floor(data,room,x,y))
            {
                let old=room.scripts.get_mut(NOREK).and_then(Value::as_array_mut).context("Norek victory")?;
                let index=old.iter().position(|row|*row==c("setflag", &["ENGINE_RISINGBADGE"]))
                    .context("existing eighth badge receipt")?;
                ensure!(index>0 && old[index-1]==c("reloadmapafterbattle", &[])
                    && old.get(index+1)==Some(&c("setevent", &["EVENT_MN_GYM_8_DEFEATED"])));
                old.insert(index,c("scall", &["MnN2LateNorekBadgeIfLocal"]));
                put(room,"MnN2LateNorekBadgeIfLocal",vec![
                    c("checkevent", &[RESTORED]),c("iffalse", &["MnN2LateNorekBadgeEnd"]),
                    c("readvar", &["VAR_XCOORD"]),c("ifnotequal", &["9","MnN2LateNorekBadgeEnd"]),
                    c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["3","MnN2LateNorekBadgeEnd"]),
                    c("sjump", &["MnN2LateNorekBadgeAct"]),
                ]);
                put(room,"MnN2LateNorekBadgeEnd",end());
                for (label,steps) in [("MnN2LateNorekBadgeWalk",["LEFT","DOWN"]),
                    ("MnN2LateNorekBadgeReturn",["UP","RIGHT"])] {
                    let mut moves=steps.into_iter().map(|dir|c("step", &[dir])).collect::<Vec<_>>();
                    moves.push(c("step_end", &[]));put(room,label,moves);
                }
                scene_text(room, "MnN2LateNorekBadgeText")?;
                let mut acted=vec![c("applymovement", &[NOREK,"MnN2LateNorekBadgeWalk"]),
                    c("faceobject", &[NOREK,"PLAYER"]),c("showemote", &["EMOTE_HAPPY",NOREK,"15"]),
                    c("setlasttalked", &[NOREK])];
                acted.extend(say("MnN2LateNorekBadgeText"));
                acted.extend([c("applymovement", &[NOREK,"MnN2LateNorekBadgeReturn"]),
                    c("faceobject", &[NOREK,"PLAYER"]),c("end", &[])]);
                put(room,"MnN2LateNorekBadgeAct",acted);
            }
            Ok(())
        })?;
        edit(self, "MnLeagueChampion", |data, room| {
            scene_text(room, "MnLeagueChampionBeforeText")?;
            scene_text(room, "MnLeagueChampionWonText")?;
            // Casey's old win line promised to come along, although the
            // recorder says she went outside. Give her an actual farewell
            // and clear the central aisle once, after the native gate opens.
            const CASEY:&str="MNLEAGUECHAMPION_NPC1";
            if room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(CASEY)
                && o.script=="MnLeagueChampionChallenge" && o.sprite=="SPRITE_MN_CASEY" && (o.x,o.y)==(13,8))
                && [(13,7),(14,7),(15,7)].into_iter().all(|(x,y)|floor(data,room,x,y))
            {
                let battle=room.scripts.get_mut("MnLeagueChampionBattleStart").and_then(Value::as_array_mut)
                    .context("actual first Champion victory")?;
                let at=battle.iter().position(|r|*r==c("sjump", &["MnLeagueChampionAfter"]))
                    .context("actual Champion after-win handoff")?;
                ensure!(at>0 && battle[at-1]==c("refreshmap", &[])
                    && battle[..at].contains(&c("loadmem", &["wMnLeagueRun","5"])));
                battle.insert(at,c("scall", &["MnN2LateCaseyFarewellIfLocal"]));
                put(room,"MnN2LateCaseyFarewellEnd",end());
                put(room,"MnN2LateCaseyFarewellIfLocal",vec![
                    c("checkevent", &[TITLE]),c("iftrue", &["MnN2LateCaseyFarewellEnd"]),
                    c("readvar", &["VAR_XCOORD"]),c("ifnotequal", &["13","MnN2LateCaseyFarewellEnd"]),
                    c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["9","MnN2LateCaseyFarewellEnd"]),
                    c("sjump", &["MnN2LateCaseyFarewellAct"]),
                ]);
                let mut moves=["UP","RIGHT","RIGHT"].into_iter().map(|dir|c("step", &[dir])).collect::<Vec<_>>();
                moves.push(c("step_end", &[]));put(room,"MnN2LateCaseyYieldWalk",moves);
                scene_text(room, "MnN2LateCaseyFarewellText")?;
                let mut acted=vec![c("applymovement", &[CASEY,"MnN2LateCaseyYieldWalk"]),
                    c("faceobject", &[CASEY,"PLAYER"]),c("showemote", &["EMOTE_HAPPY",CASEY,"15"]),
                    c("setlasttalked", &[CASEY])];
                acted.extend(say("MnN2LateCaseyFarewellText"));acted.push(c("end", &[]));
                put(room,"MnN2LateCaseyFarewellAct",acted);
            }
            Ok(())
        })?;
        edit(self, "MnWinona", |data, room| {
            intro(
                data,
                room,
                "Home",
                "SPRITE_MN_PROF_TAMARACK",
                &[(TITLE, true), (RESTORED, true)],
                HOME,
            )?;
            followup(
                data,
                room,
                "MnN2LateHomeScene",
                HOME,
                "MN_N2_LATE_HOME",
                "HomeJosie",
                "SPRITE_MN_TRAIL_PHOTOGRAPHER",
            )?;
            put(
                room,
                "MnN2LateHomeJosieRestore",
                vec![
                    c("checkevent", &["EVENT_MN_JOSIE_LEAGUE_WON"]),
                    c("iffalse", &["MnN2LateHomeJosieRestoreEnd"]),
                    c("appear", &["MN_FRIEND_WINONA"]),
                    c("end", &[]),
                ],
            );
            put(room, "MnN2LateHomeJosieRestoreEnd", end());
            let finale = room
                .scripts
                .get_mut("MnN2LateHomeScene")
                .and_then(Value::as_array_mut)
                .context("home Lena handoff")?;
            let at = finale
                .iter()
                .position(|row| row == &c("scall", &["MnN2LateHomeJosieStage"]))
                .context("home Lena staging")?;
            finale.insert(at, c("disappear", &["MN_FRIEND_WINONA"]));
            let at = finale
                .iter()
                .position(|row| row == &c("disappear", &["MN_N2_LATE_HOMEJOSIE"]))
                .context("home Lena exit")?;
            finale.insert(at + 1, c("scall", &["MnN2LateHomeJosieRestore"]));
            Ok(())
        })?;
        Ok(())
    }
}

impl GameDataSet {
    /// Improve the already-installed courses and the basin's last return.
    /// No new story flags, map IDs, object IDs, or required trainers.
    pub fn materialize_dungeon_quality(&mut self) -> Result<()> {
        for (id, labels) in [
            ("MnMankatoGym", &["GuideText", "ProgressWestText", "SunText", "MoonText", "StarText"][..]),
            ("MnMinneapolisGym", &[
                "GuideText", "ProgressWestText", "ProgressEastText", "SunText", "MoonText", "StarText",
            ][..]),
            ("MnDuluthGym", &["GuideText", "ProgressUpperText", "SunText", "MoonText", "StarText"][..]),
        ] {
            edit(self, id, |_, room| {
                for suffix in labels {
                    let label = format!("{id}{suffix}");
                    ensure!(
                        room.scripts.contains_key(&label)
                            || room.script_text_bodies.contains_key(&label),
                        "missing course plaque {label}"
                    );
                    scene_text(room, &label)?;
                }
                Ok(())
            })?;
        }
        edit(self, "MnBoundaryLanding", |data, room| {
            // The permanent worker holds the actual west lock, not the
            // generic brief-stage sailor. Let him approach its controls
            // while the player remains on the ordinary adjacent talk tile.
            const WORKER:&str="MN_BASIN_WORKER";
            let native_gate=room.events.bg_events.iter().any(|e|(e.x,e.y)==(32,51)&&e.script=="MnBasinWestGate");
            if native_gate && room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(WORKER)&&o.script==WORKER
                && (o.x,o.y)==(39,49)&&o.move_range_x==0&&o.move_range_y==0)
                && [(38,49),(38,50),(37,50),(36,50),(35,50)].into_iter().all(|(x,y)|floor(data,room,x,y))
            {
                let worker=room.scripts.get_mut(WORKER).and_then(Value::as_array_mut).context("actual west sluice worker")?;
                let gate=worker.iter().position(|r|*r==c("setevent", &["EVENT_MN_BASIN_WORKER"])).context("real west lock receipt")?;
                ensure!(worker[gate+1..].starts_with(&[c("changeblock", &["32","50","1"]),c("refreshmap", &[])])
                    && worker.last()==Some(&c("jumptext", &["MnBasinWorkerText"])),"west lock source changed");
                worker.insert(gate,c("scall", &["MnN2LateBasinWorkerLocalIn"]));
                worker.pop();worker.push(c("scall", &["MnN2LateBasinWorkerLocalClick"]));
                worker.extend(say("MnBasinWorkerText"));
                worker.extend([c("scall", &["MnN2LateBasinWorkerLocalOut"]),c("end", &[])]);
                put(room,"MnN2LateBasinWorkerEnd",end());
                for (local,body) in [("MnN2LateBasinWorkerLocalIn","MnN2LateBasinWorkerApproach"),
                    ("MnN2LateBasinWorkerLocalClick","MnN2LateBasinWorkerClick"),("MnN2LateBasinWorkerLocalOut","MnN2LateBasinWorkerRestore")] {
                    put(room,local,vec![c("readvar", &["VAR_XCOORD"]),c("ifnotequal", &["39","MnN2LateBasinWorkerEnd"]),
                        c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["50","MnN2LateBasinWorkerEnd"]),c("sjump", &[body])]);
                }
                for (label,steps) in [("MnN2LateBasinWorkerWalk",&["LEFT","DOWN","LEFT","LEFT","LEFT"][..]),
                    ("MnN2LateBasinWorkerBack",&["RIGHT","RIGHT","RIGHT","UP","RIGHT"][..])] {
                    let mut movement=steps.iter().map(|dir|c("step", &[*dir])).collect::<Vec<_>>();movement.push(c("step_end", &[]));put(room,label,movement);
                }
                put(room,"MnN2LateBasinWorkerApproach",vec![c("applymovement", &[WORKER,"MnN2LateBasinWorkerWalk"]),
                    c("turnobject", &[WORKER,"LEFT"]),c("setlasttalked", &[WORKER]),c("end", &[])]);
                put(room,"MnN2LateBasinWorkerClick",vec![c("playsound", &["SFX_STRENGTH"]),c("waitsfx", &[]),c("pause", &["8"]),c("end", &[])]);
                put(room,"MnN2LateBasinWorkerRestore",vec![c("applymovement", &[WORKER,"MnN2LateBasinWorkerBack"]),
                    c("faceobject", &[WORKER,"PLAYER"]),c("setlasttalked", &["-1"]),c("end", &[])]);
            }
            // The real captive should respond visibly to the player before
            // swimming away. Keep the existing Yes/No, opened net and native
            // swim route; do not award RESCUE until that motion completes.
            const FISH:&str="MN_BASIN_FISH";
            if room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(FISH)&&o.script==FISH
                && o.sprite=="SPRITE_BARBELISK"&&(o.x,o.y)==(19,29))
            {
                let fish=room.scripts.get_mut(FISH).and_then(Value::as_array_mut).context("actual Barbelisk rescue")?;
                let swim=fish.iter().position(|r|*r==c("applymovement", &[FISH,"MnBasinSwim"])).context("native Barbelisk swim")?;
                ensure!(swim>0&&fish[swim-1]==c("refreshmap", &[])
                    && fish[..swim].contains(&c("changeblock", &["16","28","6"]))
                    && fish[..swim].contains(&c("changeblock", &["18","28","6"]))
                    && fish[swim..].contains(&c("setevent", &["EVENT_MN_BASIN_RESCUE"])),"real net and rescue ordering");
                fish.splice(swim..swim,[c("faceobject", &[FISH,"PLAYER"]),c("cry", &["BARBELISK"]),
                    c("showemote", &["EMOTE_HAPPY",FISH,"15"]),c("opentext", &[]),
                    c("writetext", &["MnN2LateBasinFishReliefText"]),c("waitbutton", &[]),c("closetext", &[])]);
                scene_text(room, "MnN2LateBasinFishReliefText")?;
            }
            Ok(())
        })?;
        edit(self, "MnBoundaryReservoir", |data, room| {
            // The native pilot actually signals from the authored mooring
            // side after the real winch raises the pontoon. No extra crew,
            // new gate or invented rescue flag; the existing launch is
            // acknowledged before the NE service lift opens.
            const PILOT:&str="MN_BASIN_PILOT";
            if room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(PILOT)&&o.script==PILOT
                && (o.x,o.y)==(57,9)&&o.move_range_x==0&&o.move_range_y==0)
                && [(58,9),(59,9),(59,10),(60,10),(61,10)].into_iter().all(|(x,y)|floor(data,room,x,y))
                && room.events.bg_events.iter().any(|e|(e.x,e.y)==(60,7)&&e.script=="MnBasinDockNotice")
            {
                let pilot=room.scripts.get_mut(PILOT).and_then(Value::as_array_mut).context("actual evacuation pilot")?;
                let at=pilot.iter().position(|r|*r==c("setevent", &["EVENT_MN_BASIN_EVAC"])).context("actual evacuation receipt")?;
                ensure!(at>=2&&pilot[..at].contains(&c("checkevent", &["EVENT_MN_BASIN_PONTOON"]))
                    && pilot[at+1..].starts_with(&[c("changeblock", &["78","2","5"]),c("refreshmap", &[])])
                    && pilot.last()==Some(&c("jumptext", &["MnBasinPilotText"])),"native pilot gate sequence changed");
                pilot.insert(at,c("scall", &["MnN2LateBasinPilotLocalIn"]));
                pilot.pop();pilot.extend(say("MnBasinPilotText"));
                pilot.extend([c("scall", &["MnN2LateBasinPilotLocalOut"]),c("end", &[])]);
                put(room,"MnN2LateBasinPilotEnd",end());
                for (local,body) in [("MnN2LateBasinPilotLocalIn","MnN2LateBasinPilotSignal"),
                    ("MnN2LateBasinPilotLocalOut","MnN2LateBasinPilotRestore")] {
                    put(room,local,vec![c("readvar", &["VAR_XCOORD"]),c("ifnotequal", &["57","MnN2LateBasinPilotEnd"]),
                        c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["10","MnN2LateBasinPilotEnd"]),c("sjump", &[body])]);
                }
                for (label,steps) in [("MnN2LateBasinPilotWalk",&["RIGHT","RIGHT","DOWN","RIGHT","RIGHT"][..]),
                    ("MnN2LateBasinPilotBack",&["LEFT","LEFT","UP","LEFT","LEFT"][..])] {
                    let mut movement=steps.iter().map(|dir|c("step", &[*dir])).collect::<Vec<_>>();movement.push(c("step_end", &[]));put(room,label,movement);
                }
                put(room,"MnN2LateBasinPilotSignal",vec![c("applymovement", &[PILOT,"MnN2LateBasinPilotWalk"]),
                    c("turnobject", &[PILOT,"UP"]),c("showemote", &["EMOTE_HAPPY",PILOT,"15"]),
                    c("setlasttalked", &[PILOT]),c("end", &[])]);
                put(room,"MnN2LateBasinPilotRestore",vec![c("applymovement", &[PILOT,"MnN2LateBasinPilotBack"]),
                    c("faceobject", &[PILOT,"PLAYER"]),c("setlasttalked", &["-1"]),c("end", &[])]);
            }
            Ok(())
        })?;
        edit(self, "MnBoundaryCrossing", |_, room| {
            basin_interlock::install(room)?;
            // The REEDS panel is at the end of the west winding path, not
            // directly across the water from LAKE. The opened east walk is
            // reached by returning to the cross passage at the lock bridge.
            ensure!(room.events.bg_events.iter().any(|e|(e.x,e.y,e.script.as_str())==(41,9,"MnBasinReedbed"))
                && room.events.bg_events.iter().any(|e|(e.x,e.y,e.script.as_str())==(57,11,"MnBasinLake"))
                && room.scripts.contains_key("MnBasinReedbedDoneText")
                && room.scripts.contains_key("MnBasinReedsFullText"),"actual twin creek return path");
            let program = room
                .scripts
                .get_mut("MnBasinLake")
                .and_then(Value::as_array_mut)
                .context("LAKE control")?;
            let index = program
                .windows(2)
                .position(|pair| {
                    pair[0] == c("checkevent", &["EVENT_MN_BASIN_LAKE"])
                        && (pair[1] == c("iftrue", &["MnBasinLakeSafe"])
                            || pair[1] == c("iftrue", &["MnQualityBasinServiceLift"]))
                })
                .context("LAKE solved branch")?;
            // Preserve every preceding retired/compatibility check. Change only
            // the destination of the already-completed lake flag branch.
            program[index + 1] = c("iftrue", &["MnQualityBasinServiceLift"]);
            put(
                room,
                "MnQualityBasinServiceLift",
                vec![
                    c("checkevent", &["EVENT_MN_BASIN_LAKE"]),
                    c("iffalse", &["MnBasinLakeSafe"]),
                    c("opentext", &[]),
                    c("writetext", &["MnQualityBasinServiceLiftText"]),
                    c("yesorno", &[]),
                    c("iffalse", &["MnBasinDecline"]),
                    c("closetext", &[]),
                    c("warp", &["MN_BOUNDARY_LANDING", "70", "10"]),
                    c("end", &[]),
                ],
            );
            scene_text(room, "MnQualityBasinServiceLiftText")?;
            Ok(())
        })?;
        edit(self, "MnBoundaryIntake", |_, room| {
            // Older packs show the joint breaking just after the wolf moves.
            // Keep the pack's tile ID and all dialogue and event offsets.
            if let Some(reveal) = room
                .scripts
                .get_mut("MnVerdigrimExposure")
                .and_then(Value::as_array_mut)
                && let Some(start) = reveal.windows(5).position(|ops| {
                    ops[0] == c("appear", &["MN_VERDIGRIM_INTAKE"])
                        && ops[1] == c("cry", &["VERDIGRIM"])
                        && ops[2] == c("applymovement", &["MN_VERDIGRIM_INTAKE", "MnVerdigrimPaw"])
                        && ops[3]["command"] == "changeblock"
                        && ops[3]["args"][0] == "22"
                        && ops[3]["args"][1] == "10"
                        && ops[4] == c("refreshmap", &[])
                })
            {
                reveal[start..start + 5].rotate_right(2);
            }
            // Target the bypass's existing completed branch, not the shared
            // repeat handler for the other two controls. This preserves the
            // entire rescue program and every saved instruction offset.
            let program = room
                .scripts
                .get_mut("MnVerdigrimBypass")
                .and_then(Value::as_array_mut)
                .context("clean bypass control")?;
            let index = program
                .windows(2)
                .position(|pair| {
                    pair[0] == c("checkevent", &["EVENT_MN_VERDIGRIM_CLEAN_BYPASS"])
                        && (pair[1] == c("iftrue", &["MnVerdigrimAlready"])
                            || pair[1] == c("iftrue", &["MnQualityIntakeReturn"]))
                })
                .context("clean bypass completed branch")?;
            program[index + 1] = c("iftrue", &["MnQualityIntakeReturn"]);
            put(
                room,
                "MnQualityIntakeReturn",
                vec![
                    c("checkevent", &["EVENT_MN_KETTLURK_RELEASED"]),
                    c("iffalse", &["MnVerdigrimAlready"]),
                    c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
                    c("iffalse", &["MnVerdigrimAlready"]),
                    c("opentext", &[]),
                    c("writetext", &["MnQualityIntakeReturnText"]),
                    c("yesorno", &[]),
                    c("iffalse", &["MnQualityIntakeStay"]),
                    c("closetext", &[]),
                    c("warp", &["MN_BOUNDARY_WATERS_SURVEY_SHELTER", "8", "6"]),
                    c("end", &[]),
                ],
            );
            put(
                room,
                "MnQualityIntakeStay",
                vec![c("closetext", &[]), c("end", &[])],
            );
            scene_text(room, "MnQualityIntakeReturnText")?;
            scene_text(room, "MnArcIntakeDoneText")?;
            Ok(())
        })?;
        Ok(())
    }
}
