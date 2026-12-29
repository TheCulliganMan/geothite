//! Main-journey cinematics. These flags record heard dialogue separately
//! from existing battle, item and quest outcomes.
use crate::minnesota_talk::street_homes::resident;
use crate::runtime_script_authoring::{command as c, text};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::map::{CoordEvent, MapEventSectionCommand, MapScene, MapScriptSectionCommand};
use serde_json::Value;
use std::collections::BTreeMap;

const IVY: &str = "EVENT_MN_N2_IVY_REPORT_SENT";
const DEBRIEF: &str = "EVENT_MN_N2_TAMARACK_DEBRIEF";
const B1: &str = "EVENT_MN_N2_B1_HANDOFF";
const WITNESS: &str = "EVENT_MN_N2_ROUTE2_WITNESS";
const ACTIVE: &str = "EVENT_MN_N2_R3_CONVOY_ACTIVE";
const LEFT: &str = "EVENT_MN_N2_CONVOY_LEFT";
const TAIL: &str = "EVENT_MN_N2_CONVOY_TAIL_DEFEATED";
const JO: &str = "EVENT_MN_N2_JO_MET";
const SEARCH: &str = "EVENT_MN_N2_JO_SEARCH_STARTED";
const REUNION: &str = "EVENT_MN_N2_ELLIS_REUNION";
const MINA: &str = "EVENT_MN_N2_MINA_MET";
const DELIVERED: &str = "EVENT_MN_DELIVERED_ROCHESTER_PARCEL";
const RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const JOINED: &str = "EVENT_MN_REED_JOINED_ICE";
const NOTE: &str = "EVENT_MN_DISPATCH_NOTE";
const CARE: &str = "ENGINE_ZEPHYRBADGE";
const PRAIRIE: &str = "ENGINE_HIVEBADGE";
const DONE: &str = "MnN2SouthEnd";

fn put(room: &mut MapModule, label: &str, rows: Vec<Value>) {
    room.scripts.insert(label.into(), Value::Array(rows));
}
fn rows<'a>(room: &'a mut MapModule, label: &str) -> Result<&'a mut Vec<Value>> {
    room.scripts
        .get_mut(label)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing story script {label}"))
}
fn end() -> Value {
    c("end", &[])
}
fn page(label: &str) -> Vec<Value> {
    vec![
        c("opentext", &[]),
        c("writetext", &[label]),
        c("waitbutton", &[]),
        c("closetext", &[]),
    ]
}
fn seen(room: &mut MapModule, label: &str, flag: &str, lines: &[&str]) {
    let txt = format!("{label}Text");
    text(room, &txt, lines);
    let mut s = page(&txt);
    s.extend([c("setevent", &[flag]), end()]);
    put(room, label, s);
}
fn speaker(room: &mut MapModule, script: &str, actor: &str) -> Result<()> {
    let s = rows(room, script)?;
    let pos = s
        .iter()
        .position(|r| r == &c("opentext", &[]))
        .context("cinematic text start")?;
    s.insert(pos, c("setlasttalked", &[actor]));
    let pos = s
        .iter()
        .rposition(|r| r == &c("closetext", &[]))
        .context("cinematic text end")?;
    s.insert(pos + 1, c("setlasttalked", &["-1"]));
    Ok(())
}
fn conclude(room: &mut MapModule) {
    put(room, DONE, vec![end()]);
}

fn open_scene(data: &mut GameDataSet, room: &mut MapModule, cue: &str) {
    // Wrap every existing scene, including old save scene IDs. Never replace
    // existing scene state or assume a single entrance tile.
    if room.scenes.scenes.is_empty() {
        let id = format!("SCENE_{}_N2_SOUTH", room.id.to_uppercase());
        data.story_event_script_constants
            .maps
            .entry(room.id.clone())
            .or_default()
            .insert(id.clone(), 0);
        room.scenes.scenes.push(MapScene {
            scene_id: id.clone(),
            script_name: Some(cue.into()),
        });
        if !room
            .map_script_section_commands
            .iter()
            .any(|r| r.command == "def_scene_scripts")
        {
            room.map_script_section_commands.insert(
                0,
                MapScriptSectionCommand {
                    command: "def_scene_scripts".into(),
                    args: vec![],
                    command_index: 0,
                },
            );
        }
        let pos = room
            .map_script_section_commands
            .iter()
            .position(|r| r.command == "def_scene_scripts")
            .unwrap()
            + 1;
        room.map_script_section_commands.insert(
            pos,
            MapScriptSectionCommand {
                command: "scene_script".into(),
                args: vec![cue.into(), id],
                command_index: pos,
            },
        );
    } else {
        for (i, scene) in room.scenes.scenes.clone().into_iter().enumerate() {
            let wrapper = format!("{cue}Entry{i}");
            let mut body = vec![c("scall", &[cue])];
            body.push(match scene.script_name.as_deref() {
                Some(original) => c("sjump", &[original]),
                None => end(),
            });
            put(room, &wrapper, body);
            room.scenes.scenes[i].script_name = Some(wrapper.clone());
            if let Some(decl) = room
                .map_script_section_commands
                .iter_mut()
                .find(|r| r.command == "scene_script" && r.args.get(1) == Some(&scene.scene_id))
            {
                decl.args[0] = wrapper;
            }
        }
    }
    for (i, cmd) in room.map_script_section_commands.iter_mut().enumerate() {
        cmd.command_index = i;
    }
}
fn actor(
    room: &mut MapModule,
    id: &str,
    sprite: &str,
    at: (u16, u16),
    facing: &str,
    hide: Option<&str>,
) {
    let (mut a, raw) = resident(id, sprite, at, facing);
    if let Some(flag) = hide {
        a.event_flag = flag.into();
    }
    let mut args: Vec<String> =
        serde_json::from_value(raw["args"].clone()).expect("resident fields");
    args[12] = a.event_flag.clone();
    room.map_event_section_commands
        .push(MapEventSectionCommand {
            command: "object_event".into(),
            args,
            command_index: room.map_event_section_commands.len(),
        });
    room.objects.push(a);
}
fn movement(room: &mut MapModule, label: &str, steps: &[&str]) {
    let mut body: Vec<_> = steps.iter().map(|s| c("step", &[*s])).collect();
    body.push(c("step_end", &[]));
    put(room, label, body);
}
/// A cinematic movement path must be native floor, not a guess from a
/// screenshot. Only explicitly named, callback-hidden props may occupy it.
fn staging_floor(data: &GameDataSet, room: &MapModule, x: u16, y: u16, hidden: &[&str]) -> bool {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return false;
    }
    let Some(block) = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))
    else {
        return false;
    };
    data.tilesets
        .get(&room.attributes.tileset_name)
        .and_then(|set| set.collision.get(&format!("{block:02x}")))
        .and_then(|roles| roles.get(usize::from(y % 2 * 2 + x % 2)))
        .is_some_and(|role| role == "FLOOR")
        && !room.objects.iter().any(|o| {
            o.x == x
                && o.y == y
                && !hidden
                    .iter()
                    .any(|id| o.object_identifier.as_deref() == Some(*id))
        })
        && !room.events.warps.iter().any(|o| o.x == x && o.y == y)
        && !room.events.bg_events.iter().any(|o| o.x == x && o.y == y)
}
fn coordinate(room: &mut MapModule, x: u16, y: u16, script: &str) {
    if !room
        .events
        .coord_events
        .iter()
        .any(|e| e.x == x && e.y == y && e.script_name == script)
    {
        room.events.coord_events.push(CoordEvent {
            x,
            y,
            scene_id: "-1".into(),
            script_name: script.into(),
        });
    }
    let args = vec![x.to_string(), y.to_string(), "-1".into(), script.into()];
    // The original Mankato road potion added typed coord rows at runtime
    // only. Mirror them into the compiled event section as well so any
    // later map reassembly/Guide reload sees the same traversable trigger.
    if !room
        .map_event_section_commands
        .iter()
        .any(|r| r.command == "coord_event" && r.args == args)
    {
        let pos = room
            .map_event_section_commands
            .iter()
            .position(|r| r.command == "def_bg_events")
            .expect("background events section");
        room.map_event_section_commands.insert(
            pos,
            MapEventSectionCommand {
                command: "coord_event".into(),
                args,
                command_index: pos,
            },
        );
    }
    for (i, r) in room.map_event_section_commands.iter_mut().enumerate() {
        r.command_index = i;
    }
}

fn sync(data: &mut GameDataSet, original: MapModule, mut room: MapModule) -> Result<()> {
    // Native moveobject writes map memory, not the loaded sprite. Stage each
    // newly authored relocation by deleting the old live object struct and
    // recreating it at the new position. Do not rewrite existing programs.
    for (label, body) in room
        .scripts
        .iter_mut()
        .filter(|(label, _)| label.starts_with("MnN2South"))
    {
        let Some(program) = body.as_array_mut() else {
            continue;
        };
        if !program.iter().any(|r| r["command"] == "moveobject") {
            continue;
        }
        let mut staged = Vec::with_capacity(program.len() + 4);
        for row in program.iter() {
            if row["command"] == "moveobject" {
                let id = row["args"][0]
                    .as_str()
                    .with_context(|| format!("cinematic relocation {label}"))?;
                staged.extend([c("disappear", &[id]), row.clone(), c("appear", &[id])]);
            } else {
                staged.push(row.clone());
            }
        }
        *program = staged;
    }
    // Update only the changed programs. Preserve the final candidate geometry,
    // generated typed-only records, NPC schedule and existing warp indices.
    let map = room.id.clone();
    let changes: BTreeMap<String, Value> = room
        .scripts
        .iter()
        .filter(|(k, v)| original.scripts.get(*k) != Some(*v))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    macro_rules! rebind {
        ($field:ident, $parser:ident) => {{
            room.$field
                .retain(|r| !changes.contains_key(&r.source_script));
            room.$field.extend(crate::$parser(&map, &changes)?);
        }};
    }
    room.script_control_commands
        .retain(|r| !changes.contains_key(&r.source_script));
    room.script_control_commands.extend(
        crate::parse_script_control_commands(&map, &room.scripts)?
            .into_iter()
            .filter(|r| changes.contains_key(&r.source_script)),
    );
    rebind!(script_item_grants, parse_script_item_grants);
    rebind!(script_economy_commands, parse_script_economy_commands);
    rebind!(script_scene_commands, parse_script_scene_commands);
    rebind!(script_audio_commands, parse_script_audio_commands);
    rebind!(script_block_changes, parse_script_block_changes);
    rebind!(scripted_wild_battles, parse_scripted_wild_battles);
    let (checks, takes) = crate::parse_script_item_accesses(&map, &changes)?;
    room.script_item_checks
        .retain(|r| !changes.contains_key(&r.source_script));
    room.script_item_takes
        .retain(|r| !changes.contains_key(&r.source_script));
    room.script_item_checks.extend(checks);
    room.script_item_takes.extend(takes);
    let map_names = data.map_name_by_constant_from_attributes()?;
    room.script_map_commands
        .retain(|r| !changes.contains_key(&r.source_script));
    room.script_map_commands
        .extend(crate::parse_script_map_commands(
            &map, &changes, &map_names,
        )?);
    rebind!(script_flag_commands, parse_script_flag_commands);
    rebind!(script_text_commands, parse_script_text_commands);
    rebind!(script_runtime_commands, parse_script_runtime_commands);
    rebind!(script_variable_commands, parse_script_variable_commands);
    rebind!(scripted_trainer_battles, parse_scripted_trainer_battles);
    let obj = crate::parse_script_object_commands(&map, &changes)?;
    room.script_object_commands
        .retain(|r| !changes.contains_key(&r.source_script));
    room.script_movements.retain(|r| {
        !r.source_script
            .as_ref()
            .is_some_and(|s| changes.contains_key(s))
    });
    room.script_movements
        .extend(crate::parse_script_movements(&map, &room.scripts, &obj)?);
    room.script_object_commands.extend(obj);
    room.script_text_bodies
        .extend(crate::parse_script_text_bodies(&map, &changes)?);
    let a = &room.attributes;
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &map,
        a.map_scripts_label.as_deref().context("story scripts")?,
        a.map_events_label.as_deref().context("story events")?,
        &room,
    )?;
    data.maps.insert(map, room);
    Ok(())
}
impl GameDataSet {
    pub fn materialize_cinematic_south(
        &mut self,
        _files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        let constants = &mut self.story_event_script_constants;
        if constants.global.contains_key(IVY) {
            return Ok(());
        }
        let last = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .filter_map(|(_, v)| u16::try_from(*v).ok())
            .max()
            .context("event IDs")?;
        for (i, name) in [
            IVY, DEBRIEF, B1, WITNESS, ACTIVE, LEFT, TAIL, JO, SEARCH, REUNION, MINA,
        ]
        .into_iter()
        .enumerate()
        {
            let id = last
                .checked_add(u16::try_from(i + 1)?)
                .context("story event capacity")?;
            ensure!(
                constants
                    .global
                    .insert(name.into(), i64::from(id))
                    .is_none(),
                "duplicate {name}"
            );
        }
        for (map, edit) in [
            (
                "MnWinonaHome1F",
                home as fn(&mut GameDataSet, &mut MapModule) -> Result<()>,
            ),
            ("MnWinonaFieldStation", station),
            ("MnWinona", town_winona),
            ("MnR01C00R00", route_one),
            ("MnRochesterPokecenter1F", clinic),
            ("MnRochesterGym", gym),
            ("MnR02C00R00", witness),
            ("MnMankato", mankato),
            ("MnR03C00R01", tail),
            ("MnMinneapolis", metro),
            ("MnMinneapolisGym", avrin_gym),
            ("MnMinneapolisDispatcherHouse", jo_house),
            ("MnMinneapolisDispatchOffice", dispatch),
            ("MnIceRecords", ada),
            ("MnStPaul", st_paul),
            ("MnStPaulGym", brannic_gym),
            ("MnStPaulUnionDepot", mina_board),
        ] {
            let original = self
                .maps
                .get(map)
                .with_context(|| format!("story map {map}"))?
                .clone();
            let mut room = original.clone();
            conclude(&mut room);
            edit(self, &mut room).with_context(|| format!("southern scene {map}"))?;
            sync(self, original, room)?;
        }
        Ok(())
    }
}
fn home(_: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    text(
        room,
        "MnWHomeIntroText",
        &[
            "MOM: Tamarack needs help at the river! Go to her FIELD STATION. She says water POKEMON are stranded.",
        ],
    );
    // Keep original opening movement and healing. Edit its actual text body.
    Ok(())
}
fn clinic(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    text(
        room,
        "MnRCDeliveryText",
        &[
            "IVY: You came from Winona? Let me see Tamarack's chart.",
            "Wait. The same hour! Two rivers fell at dawn. That isn't possible this far apart.",
        ],
    );
    let program = rows(room, "MN_ROCHESTER_RECIPIENT")?;
    let cut = program
        .iter()
        .position(|r| r == &c("sjump", &["MnLifePhone"]))
        .context("Ivy interactive call")?;
    program[cut] = c("sjump", &["MnN2SouthIvyReport"]);
    text(
        room,
        "MnN2SouthIvyReportText",
        &[
            "A fisherman just brought in this LOOBIT. Its pool dried up while it slept. It had no water left to dive into. I can't leave the ward.",
            "Take these readings back to TAMARACK now! Follow Route 1 east to WINONA. I'll tell VAREL to wait.",
        ],
    );
    put(
        room,
        "MnN2SouthIvyReport",
        vec![
            c("writetext", &["MnN2SouthIvyReportText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[DELIVERED]),
            c("setevent", &[IVY]),
            end(),
        ],
    );
    put(
        room,
        "MnN2SouthClinicEntry",
        vec![
            c("checkevent", &[DELIVERED]),
            c("iftrue", &[DONE]),
            c("checkevent", &["EVENT_MN_STARTER_RECEIVED"]),
            c("iffalse", &[DONE]),
            c("checkevent", &["EVENT_MN_R01_PARCEL_RECEIVED"]),
            c("iffalse", &[DONE]),
            c("checkevent", &[JOINED]),
            c("iftrue", &[DONE]),
            c("turnobject", &["MN_ROCHESTER_RECIPIENT", "DOWN"]),
            c(
                "showemote",
                &["EMOTE_SHOCK", "MN_ROCHESTER_RECIPIENT", "15"],
            ),
            c("opentext", &[]),
            c("writetext", &["MnRCDeliveryText"]),
            c("promptbutton", &[]),
            c("sjump", &["MnN2SouthIvyReport"]),
        ],
    );
    text(
        room,
        "MnRCDeliveryAfterText",
        &[
            "Take my report to TAMARACK in WINONA if you haven't done so. VAREL will wait for her reply.",
        ],
    );
    text(
        room,
        "MnN2SouthIvyAfterDebriefText",
        &["Tamarack has our report. VAREL is waiting. Both readings match. Please be careful!"],
    );
    put(
        room,
        "MnRCDeliveryAfter",
        vec![
            c("checkevent", &[IVY]),
            c("iffalse", &["MnN2SouthIvyAfterDebrief"]),
            c("checkevent", &[DEBRIEF]),
            c("iftrue", &["MnN2SouthIvyAfterDebrief"]),
            c("jumptext", &["MnRCDeliveryAfterText"]),
        ],
    );
    put(
        room,
        "MnN2SouthIvyAfterDebrief",
        vec![c("jumptext", &["MnN2SouthIvyAfterDebriefText"])],
    );
    let entry = rows(room, "MnN2SouthClinicEntry")?;
    let i = entry
        .iter()
        .position(|r| r == &c("opentext", &[]))
        .context("Ivy speaks")?;
    entry.insert(i, c("setlasttalked", &["MN_ROCHESTER_RECIPIENT"]));
    let report = rows(room, "MnN2SouthIvyReport")?;
    let i = report
        .iter()
        .position(|r| r == &c("closetext", &[]))
        .context("Ivy closes report")?;
    report.insert(i + 1, c("setlasttalked", &["-1"]));
    // Show the reason the professor must see the chart: the actual rescued
    // Loobit, not another NPC claiming an invisible animal is suffering.
    // This is the existing ward actor; never conjure another one or reset
    // its restoration flag. The lower clinic floor and doorway are verified.
    const IVY_ACTOR: &str = "MN_ROCHESTER_RECIPIENT";
    const LOOBIT: &str = "MN_ARC_GILLPUP";
    let originals = [(IVY_ACTOR, 2, 3), (LOOBIT, 1, 6)];
    let ward_safe = originals.iter().all(|&(id, x, y)| {
        room.objects.iter().any(|o| o.script == id && (o.x, o.y) == (x, y))
    }) && [(2, 4), (2, 5), (1, 5)]
        .into_iter()
        .all(|(x, y)| staging_floor(data, room, x, y, &[]));
    if ward_safe {
        movement(room, "MnN2SouthIvyToWard", &["DOWN", "DOWN"]);
        movement(room, "MnN2SouthIvyToDesk", &["UP", "UP"]);
        movement(room, "MnN2SouthLoobitApproach", &["UP"]);
        movement(room, "MnN2SouthLoobitReturn", &["DOWN"]);
        put(room, "MnN2SouthWardCheck", vec![
            c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
            c("iftrue", &["MnN2SouthIvyReport"]),
            c("checkevent", &["EVENT_MN_LIGHTHOUSE_SIGNAL"]),
            c("iftrue", &["MnN2SouthIvyReport"]),
            c("readvar", &["VAR_XCOORD"]),
            c("ifequal", &["3", "MnN2SouthWardCheckY"]),
            c("ifequal", &["4", "MnN2SouthWardCheckY"]),
            c("sjump", &["MnN2SouthIvyReport"]),
        ]);
        put(room, "MnN2SouthWardCheckY", vec![
            c("readvar", &["VAR_YCOORD"]),
            c("ifless", &["5", "MnN2SouthIvyReport"]),
            c("sjump", &["MnN2SouthWardActed"]),
        ]);
        put(room, "MnN2SouthWardActed", vec![
            c("closetext", &[]),
            c("applymovement", &[IVY_ACTOR, "MnN2SouthIvyToWard"]),
            c("applymovement", &[LOOBIT, "MnN2SouthLoobitApproach"]),
            c("faceobject", &[IVY_ACTOR, LOOBIT]),
            c("faceobject", &[LOOBIT, IVY_ACTOR]),
            c("cry", &["LOOBIT"]),
            c("waitsfx", &[]),
            c("pause", &["12"]),
            c("setlasttalked", &[IVY_ACTOR]),
            c("opentext", &[]),
            c("scall", &["MnN2SouthIvyReport"]),
            c("applymovement", &[LOOBIT, "MnN2SouthLoobitReturn"]),
            c("applymovement", &[IVY_ACTOR, "MnN2SouthIvyToDesk"]),
            c("turnobject", &[IVY_ACTOR, "DOWN"]),
            c("turnobject", &[LOOBIT, "DOWN"]),
            end(),
        ]);
        let entry = rows(room, "MnN2SouthClinicEntry")?;
        let last = entry.last_mut().context("ward turnout")?;
        ensure!(*last == c("sjump", &["MnN2SouthIvyReport"]));
        *last = c("sjump", &["MnN2SouthWardCheck"]);
    }
    open_scene(data, room, "MnN2SouthClinicEntry");
    Ok(())
}
fn station(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    text(
        room,
        "MnNSETamarackQuestText",
        &["Take this chart to IVY at ROCHESTER's POKEMON CENTER. Tell her our river fell at dawn."],
    );
    seen(
        room,
        "MnN2SouthDebrief",
        DEBRIEF,
        &[
            "TAMARACK: The water fell in both towns at the same hour. Rain can't explain that. Someone is moving it!",
            "TORVEN in MANKATO maintains the prairie pumps. I'll call him. Take ROUTE 1 west back to ROCHESTER.",
            "If you still need a GYM VOUCHER, visit JOSIE inside NELSON FARM, north of the road. For that voucher, beat any two ROUTE 1 trainers, then battle JOSIE at the bluff west of the farm.",
            "Show VAREL this report at ROCHESTER GYM. Earn her badge, then leave ROCHESTER west on ROUTE 2 to TORVEN at MANKATO GYM.",
        ],
    );
    put(
        room,
        "MnN2SouthStationEntry",
        vec![
            c("checkevent", &[IVY]),
            c("iffalse", &[DONE]),
            c("checkevent", &[DEBRIEF]),
            c("iftrue", &[DONE]),
            c("checkflag", &[CARE]),
            c("iftrue", &[DONE]),
            c("sjump", &["MnN2SouthDebriefApproach"]),
        ],
    );
    rows(room, "MN_W_TAMARACK")?.splice(
        0..0,
        [
            c("scall", &["MnN2SouthStationEntry"]),
            c("setlasttalked", &["MN_W_TAMARACK"]),
        ],
    );
    speaker(room, "MnN2SouthDebrief", "MN_W_TAMARACK")?;
    // Both old source actors are permanent. The north-south lab aisle is
    // floor at x5,y2..8 and the aide's original departure staging lane is
    // x2..3,y9. Never walk them through a legacy player's arbitrary tile:
    // only the actual south entrance/landing plays the fully acted scene.
    let actors_match = [("MN_W_TAMARACK", 5, 2), ("MN_W_AIDE", 2, 9)]
        .into_iter()
        .all(|(id, x, y)| {
            room.objects.iter().any(|actor| {
                (actor.object_identifier.as_deref() == Some(id) || actor.script == id)
                    && actor.x == x
                    && actor.y == y
            })
        });
    if !actors_match
        || !(3..=8).all(|y| staging_floor(data, room, 5, y, &["MN_NSE_EGG_CASE"]))
        || !staging_floor(data, room, 3, 9, &[])
    {
        // A future rearranged station still receives the existing unavoidable
        // debrief rather than crashing runtime materialization.
        put(
            room,
            "MnN2SouthDebriefApproach",
            vec![c("sjump", &["MnN2SouthDebrief"])],
        );
        open_scene(data, room, "MnN2SouthStationEntry");
        return Ok(());
    }
    put(
        room,
        "MnN2SouthDebriefApproach",
        vec![
            c("readvar", &["VAR_XCOORD"]),
            c("ifequal", &["4", "MnN2SouthDebriefCheckLanding"]),
            c("ifequal", &["5", "MnN2SouthDebriefCheckLanding"]),
            c("sjump", &["MnN2SouthDebrief"]),
        ],
    );
    put(
        room,
        "MnN2SouthDebriefCheckLanding",
        vec![
            c("readvar", &["VAR_YCOORD"]),
            c("ifequal", &["10", "MnN2SouthDebriefActed"]),
            c("ifequal", &["11", "MnN2SouthDebriefActed"]),
            c("sjump", &["MnN2SouthDebrief"]),
        ],
    );
    movement(
        room,
        "MnN2SouthDoctorInspect",
        &["DOWN", "DOWN", "DOWN", "DOWN", "DOWN", "DOWN"],
    );
    movement(
        room,
        "MnN2SouthDoctorDesk",
        &["UP", "UP", "UP", "UP", "UP", "UP"],
    );
    movement(room, "MnN2SouthAideBringChart", &["RIGHT"]);
    movement(room, "MnN2SouthAideDesk", &["LEFT"]);
    text(
        room,
        "MnN2SouthAideReadingText",
        &[
            "AIDE: Professor! The river gauge fell again while you were waiting. Here is the new reading.",
            "Ivy's chart has exactly the same drop!",
        ],
    );
    let mut acted = vec![
        c("applymovement", &["MN_W_AIDE", "MnN2SouthAideBringChart"]),
        // The professor starts beyond the native loaded-object viewport of
        // the south carpet. Native applymovement is a successful no-op on
        // an unloaded object; appear explicitly allocates the real doctor
        // at her existing desk, so the six authored walking steps can run.
        c("appear", &["MN_W_TAMARACK"]),
        c(
            "applymovement",
            &["MN_W_TAMARACK", "MnN2SouthDoctorInspect"],
        ),
        c("faceobject", &["MN_W_TAMARACK", "MN_W_AIDE"]),
        c("faceobject", &["MN_W_AIDE", "MN_W_TAMARACK"]),
        c("showemote", &["EMOTE_SHOCK", "MN_W_TAMARACK", "15"]),
    ];
    acted.extend(page("MnN2SouthAideReadingText"));
    acted.extend([
        c("faceobject", &["MN_W_TAMARACK", "PLAYER"]),
        c("scall", &["MnN2SouthDebrief"]),
        c("applymovement", &["MN_W_AIDE", "MnN2SouthAideDesk"]),
        c("turnobject", &["MN_W_AIDE", "RIGHT"]),
        c("applymovement", &["MN_W_TAMARACK", "MnN2SouthDoctorDesk"]),
        c("turnobject", &["MN_W_TAMARACK", "DOWN"]),
        end(),
    ]);
    put(room, "MnN2SouthDebriefActed", acted);
    speaker(room, "MnN2SouthDebriefActed", "MN_W_AIDE")?;
    open_scene(data, room, "MnN2SouthStationEntry");
    Ok(())
}
fn gym(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    let leader = rows(room, "MnRochesterGymLeader")?;
    let gate = leader
        .iter()
        .position(|r| r == &c("checkevent", &[DELIVERED]))
        .context("first gym delivery gate")?;
    leader.splice(
        gate..gate,
        [
            c("scall", &["MnN2SouthVarelCheck"]),
            c("iffalse", &["MnN2SouthVarelWait"]),
        ],
    );
    put(
        room,
        "MnN2SouthVarelCheck",
        vec![
            c("checkevent", &[IVY]),
            c("iffalse", &["MnN2SouthVarelAllows"]),
            c("checkevent", &[DEBRIEF]),
            end(),
        ],
    );
    put(
        room,
        "MnN2SouthVarelAllows",
        vec![c("setval", &["1"]), end()],
    );
    text(
        room,
        "MnN2SouthVarelWaitText",
        &[
            "VAREL: Ivy sent for Tamarack. Follow ROUTE 1 east to WINONA. Take the report to the FIELD STATION, then return to this GYM in ROCHESTER. I'll wait.",
        ],
    );
    put(
        room,
        "MnN2SouthVarelWait",
        vec![c("jumptext", &["MnN2SouthVarelWaitText"])],
    );
    seen(
        room,
        "MnN2SouthVarelCue",
        B1,
        &[
            "VAREL: That badge means you've learned to protect your team. Tamarack called. Torven's irrigation channels are failing now, too.",
            "Take Route 2 west to MANKATO. Find TORVEN at his GYM. Tell him Tamarack sent you.",
        ],
    );
    put(
        room,
        "MnN2SouthVarelEntry",
        vec![
            c("checkevent", &[DEBRIEF]),
            c("iffalse", &[DONE]),
            c("checkflag", &[CARE]),
            c("iffalse", &[DONE]),
            c("checkevent", &[B1]),
            c("iftrue", &[DONE]),
            c("sjump", &["MnN2SouthVarelCue"]),
        ],
    );
    rows(room, "MnRochesterGymGuide")?.splice(
        0..0,
        [
            c("scall", &["MnN2SouthVarelCheck"]),
            c("iffalse", &["MnN2SouthVarelWait"]),
        ],
    );
    rows(room, "MnRochesterGymLeaderReward")?.insert(0, c("scall", &["MnN2SouthVarelEntry"]));
    speaker(room, "MnN2SouthVarelCue", "MnRochesterGymLeader")?;
    // On the actual win Varel steps beside the player before delivering
    // Tamarack's next assignment. On a recovered old-save receipt the guide
    // at the entrance, not a distant leader behind the court, speaks.
    const VAREL: &str = "MnRochesterGymLeader";
    const GUIDE: &str = "MnRochesterGymGuide";
    let native_actor = |id: &str, pos: (u16,u16)| room.objects.iter().any(|o|
        o.object_identifier.as_deref()==Some(id) && o.script==id && (o.x,o.y)==pos);
    if native_actor(VAREL,(10,2)) && native_actor(GUIDE,(16,15))
        && [(9,2),(9,3),(15,15),(14,15)].into_iter().all(|(x,y)|
            staging_floor(data,room,x,y,&[]) && !room.events.coord_events.iter().any(|e|e.x==x&&e.y==y))
    {
        movement(room,"MnN2SouthVarelStepIn",&["LEFT","DOWN"]);
        movement(room,"MnN2SouthVarelStepOut",&["UP","RIGHT"]);
        put(room,"MnN2SouthVarelLocal",vec![
            c("readvar", &["VAR_XCOORD"]),c("ifnotequal", &["10","MnN2SouthVarelCue"]),
            c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["3","MnN2SouthVarelCue"]),
            c("applymovement", &[VAREL,"MnN2SouthVarelStepIn"]),
            c("faceobject", &[VAREL,"PLAYER"]),c("showemote", &["EMOTE_HAPPY",VAREL,"12"]),
            c("scall", &["MnN2SouthVarelCue"]),
            c("applymovement", &[VAREL,"MnN2SouthVarelStepOut"]),
            c("turnobject", &[VAREL,"DOWN"]),end(),
        ]);
        let entry=rows(room,"MnN2SouthVarelEntry")?;
        *entry.last_mut().context("Varel handoff dispatch")?=c("sjump", &["MnN2SouthVarelLocal"]);
        let mut arrival=entry[..entry.len()-1].to_vec();
        // Only the authentic south doorway landings trigger the local guide.
        // All other reward interactions retain their original local Varel cue.
        arrival.extend([c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["16",DONE]),
            c("readvar", &["VAR_XCOORD"]),c("ifequal", &["12","MnN2SouthVarelGuideAct"]),
            c("ifequal", &["13","MnN2SouthVarelGuideAct"]),end()]);
        put(room,"MnN2SouthVarelArrival",arrival);
        movement(room,"MnN2SouthVarelGuideIn",&["LEFT","LEFT"]);
        movement(room,"MnN2SouthVarelGuideOut",&["RIGHT","RIGHT"]);
        seen(room,"MnN2SouthVarelGuideCue",B1,&[
            "GUIDE: Varel asked me to pass on Tamarack's message. Torven's irrigation channels are failing, too.",
            "Take Route 2 west to MANKATO. Find TORVEN at his GYM. Tell him Tamarack sent you.",
        ]);
        speaker(room,"MnN2SouthVarelGuideCue",GUIDE)?;
        put(room,"MnN2SouthVarelGuideAct",vec![
            c("appear", &[GUIDE]),c("applymovement", &[GUIDE,"MnN2SouthVarelGuideIn"]),
            c("faceobject", &[GUIDE,"PLAYER"]),c("scall", &["MnN2SouthVarelGuideCue"]),
            c("applymovement", &[GUIDE,"MnN2SouthVarelGuideOut"]),
            c("turnobject", &[GUIDE,"DOWN"]),end(),
        ]);
        open_scene(data,room,"MnN2SouthVarelArrival");
    } else {
        open_scene(data, room, "MnN2SouthVarelEntry");
    }
    Ok(())
}
fn avrin_gym(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    const AVRIN:&str="MnMinneapolisGymLeader";
    const REWARD:&str="MnMinneapolisGymLeaderReward";
    const FIRST:&str="MnN2SouthAvrinFirstAward";
    // Split only the first-win path. Existing retry/rematch handling still
    // enters the original reward, including its original optional reminders.
    let original=rows(room,REWARD)?.clone();
    let close=original.iter().position(|op|*op==c("closetext", &[])).context("Avrin award text")?;
    ensure!(original[..close].contains(&c("giveitem", &["TM_THUNDERPUNCH","1"]))
        && original[close+1..].contains(&c("iffalse", &["MnBadgeAvrinDispatch"]))
        && original[close+1..].contains(&c("iffalse", &["MnSurveyAvrinSketch"]))
        && original[close+1..].contains(&c("iffalse", &["MnBadgeAvrinMina"])));
    let mut directions=original[close+1..].to_vec();
    // Use returning text pages rather than the reward's terminating jumptext
    // branches, so the real leader can walk back to her authored court.
    for op in &mut directions {
        for (branch,local,_) in [
            ("MnBadgeAvrinDispatch","MnN2SouthAvrinDispatchRead","MnBadgeAvrinDispatchText"),
            ("MnSurveyAvrinSketch","MnN2SouthAvrinSketchRead","MnSurveyAvrinSketchText"),
            ("MnBadgeAvrinMina","MnN2SouthAvrinMinaRead","MnBadgeAvrinMinaText"),
        ] {
            if *op==c("iffalse", &[branch]) {*op=c("iffalse", &[local]);}
        }
    }
    for (local,label) in [("MnN2SouthAvrinDispatchRead","MnBadgeAvrinDispatchText"),
        ("MnN2SouthAvrinSketchRead","MnSurveyAvrinSketchText"),("MnN2SouthAvrinMinaRead","MnBadgeAvrinMinaText")] {
        ensure!(room.scripts.contains_key(label),"missing Avrin direction {label}");
        let mut body=page(label);body.push(end());put(room,local,body);
    }
    put(room,"MnN2SouthAvrinDirections",directions);
    text(room,"MnBadgeAvrinDispatchText",&[
        "AVRIN: ICE took ELLIS. He calls me when the lights go out. Today it was VOSS who answered.",
        "Find ELLIS at RAIL DISPATCH on the west bank of MINNEAPOLIS. Go there before you leave town.",
    ]);
    text(room,"MnSurveyAvrinSketchText",&[
        "AVRIN: ELLIS rang! First time he's called me with the lights on.",
        "He's home with JO. Inspect his desk inside RAIL DISPATCH on the west bank, just left of the entrance aisle. Sketch the broken ring before leaving town.",
    ]);
    text(room,"MnBadgeAvrinMinaText",&[
        "AVRIN: That broken ring on Ellis's sketch marks a pump at UNION DEPOT.",
        "Take the road EAST to ST PAUL. Find the courier at UNION DEPOT. Show him the sketch, then speak to MINA beside him.",
    ]);
    text(room,"MnN2SouthAvrinCurrentText",&[
        "AVRIN: Listen. Our feeders are on, but that other hum hasn't stopped. The strange load is on the railway supply.",
        "ELLIS was following the freight orders. We have to find out what ICE is powering.",
    ]);
    let mut mission=vec![c("setlasttalked", &[AVRIN])];mission.extend(page("MnN2SouthAvrinCurrentText"));
    mission.extend([c("scall", &["MnN2SouthAvrinDirections"]),c("setlasttalked", &["-1"]),end()]);
    put(room,"MnN2SouthAvrinMission",mission);
    let mut first=vec![c("scall", &["MnN2SouthAvrinMission"])];
    if room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(AVRIN)&&o.script==AVRIN&&(o.x,o.y)==(8,2))
        && [(7,2),(7,3)].into_iter().all(|(x,y)|staging_floor(data,room,x,y,&[])
            && !room.events.coord_events.iter().any(|e|e.x==x&&e.y==y))
    {
        movement(room,"MnN2SouthAvrinIn",&["LEFT","DOWN"]);movement(room,"MnN2SouthAvrinOut",&["UP","RIGHT"]);
        put(room,"MnN2SouthAvrinAct",vec![c("applymovement", &[AVRIN,"MnN2SouthAvrinIn"]),
            c("faceobject", &[AVRIN,"PLAYER"]),c("showemote", &["EMOTE_SHOCK",AVRIN,"12"]),
            c("scall", &["MnN2SouthAvrinMission"]),c("applymovement", &[AVRIN,"MnN2SouthAvrinOut"]),
            c("turnobject", &[AVRIN,"DOWN"]),end()]);
        put(room,"MnN2SouthAvrinLocal",vec![c("readvar", &["VAR_XCOORD"]),
            c("ifnotequal", &["8","MnN2SouthAvrinMission"]),c("readvar", &["VAR_YCOORD"]),
            c("ifnotequal", &["3","MnN2SouthAvrinMission"]),c("sjump", &["MnN2SouthAvrinAct"])]);
        first[0]=c("scall", &["MnN2SouthAvrinLocal"]);
    }
    let staged_call=first.remove(0);
    put(room,"MnN2SouthAvrinFirstMission",vec![
        c("checkevent", &["EVENT_MN_HEADWATERS_REPORT"]),c("iftrue", &[DONE]),
        c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),c("iftrue", &[DONE]),
        staged_call,end(),
    ]);
    first.push(c("scall", &["MnN2SouthAvrinFirstMission"]));
    first.extend_from_slice(&original[..=close]);first.push(end());put(room,FIRST,first);
    let leader=rows(room,AVRIN)?;
    let at=leader.iter().position(|op|*op==c("sjump", &[REWARD])).context("first Avrin victory award")?;
    ensure!(leader[..at].contains(&c("setevent", &["EVENT_MN_GYM_3_DEFEATED"]))
        && leader[..at].contains(&c("setflag", &["ENGINE_PLAINBADGE"])));
    leader[at]=c("sjump", &[FIRST]);
    text(room,"MnMinneapolisGymLeaderGiftText",&[
        "AVRIN: The CURRENT BADGE is yours! Take my TM for THUNDERPUNCH, too.",
        "For HM STRENGTH, show the badge at the mill foreman's house south of us.",
    ]);
    Ok(())
}
fn brannic_gym(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    const BRANNIC:&str="MnStPaulGymLeader";
    const REWARD:&str="MnStPaulGymLeaderReward";
    const FIRST:&str="MnN2SouthBrannicFirstAward";
    let original=rows(room,REWARD)?.clone();
    let close=original.iter().position(|op|*op==c("closetext", &[])).context("Brannic award text")?;
    ensure!(original[..close].contains(&c("giveitem", &["TM_STEEL_WING","1"]))
        && original[close+1..].contains(&c("iffalse", &["MnSurveyBrannicLost"]))
        && original[close+1..].contains(&c("iffalse", &["MnBadgeBrannicMina"]))
        && original[close+1..].contains(&c("iffalse", &["MnSurveyBrannicSera"])));
    // No fresh flag: this follows either real court variant's shared victory
    // exactly once. An old full-TM reward may still offer the original retry.
    let mut grant=original[..=close].to_vec();grant.push(end());put(room,"MnN2SouthBrannicGrant",grant);
    for (label,lines) in [
        ("MnN2SouthBrannicWitnessText",&["BRANNIC: The CAPITOL BADGE is yours. A stamped order isn't proof that the water was moved lawfully. We need a witness."][..]),
        ("MnN2SouthBrannicRescueText",&["BRANNIC: ELLIS saw those orders. Find him at RAIL DISPATCH on MINNEAPOLIS' west bank. Get him safely out first."][..]),
        ("MnN2SouthBrannicSketchText",&["BRANNIC: ELLIS is safe. Return to RAIL DISPATCH on the west bank of MINNEAPOLIS. Inspect his desk just left of the entrance aisle and sketch the broken ring."][..]),
        ("MnN2SouthBrannicDepotText",&["BRANNIC: Show Ellis's sketch to the courier at UNION DEPOT, northwest of here. Then see MINA and hear her request.","REED has been seen at the Depot, too. Settle this here before heading north."][..]),
        ("MnN2SouthBrannicReedText",&["BRANNIC: Find REED at UNION DEPOT. Talk to MINA about the northbound investigation before you leave town."][..]),
        ("MnN2SouthBrannicNorthText",&["BRANNIC: MINA needs SERA's account. Look for her west of the station in ST CLOUD.","Take ROUTE 4 west through MINNEAPOLIS, then ROUTE 5 north. SAVEN's WIND BADGE will let you fly back here."][..]),
    ] {
        text(room,label,lines);
        if label!="MnN2SouthBrannicWitnessText" {
            let script=label.trim_end_matches("Text");let mut body=page(label);body.push(end());put(room,script,body);
        }
    }
    put(room,"MnN2SouthBrannicDirection",vec![
        c("checkevent", &[RESCUED]),c("iffalse", &["MnN2SouthBrannicRescue"]),
        c("checkevent", &[NOTE]),c("iffalse", &["MnN2SouthBrannicSketch"]),
        c("checkevent", &["EVENT_MN_DEEP_BORE_MANIFEST_READ"]),c("iffalse", &["MnN2SouthBrannicDepot"]),
        c("checkevent", &["EVENT_MN_REED_STPAUL_DEFEATED"]),c("iffalse", &["MnN2SouthBrannicReed"]),
        c("sjump", &["MnN2SouthBrannicNorth"]),
    ]);
    let mut mission=vec![c("setlasttalked", &[BRANNIC])];mission.extend(page("MnN2SouthBrannicWitnessText"));
    mission.extend([c("scall", &["MnN2SouthBrannicDirection"]),c("setlasttalked", &["-1"]),end()]);
    put(room,"MnN2SouthBrannicMission",mission);
    let mut call=c("scall", &["MnN2SouthBrannicMission"]);
    if room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(BRANNIC)&&o.script==BRANNIC&&(o.x,o.y)==(15,2))
        && [(14,2),(14,3)].into_iter().all(|(x,y)|staging_floor(data,room,x,y,&[])
            && !room.events.coord_events.iter().any(|e|e.x==x&&e.y==y))
    {
        movement(room,"MnN2SouthBrannicIn",&["LEFT","DOWN"]);movement(room,"MnN2SouthBrannicOut",&["UP","RIGHT"]);
        put(room,"MnN2SouthBrannicAct",vec![c("applymovement", &[BRANNIC,"MnN2SouthBrannicIn"]),
            c("faceobject", &[BRANNIC,"PLAYER"]),c("scall", &["MnN2SouthBrannicMission"]),
            c("applymovement", &[BRANNIC,"MnN2SouthBrannicOut"]),c("turnobject", &[BRANNIC,"DOWN"]),end()]);
        put(room,"MnN2SouthBrannicLocal",vec![c("readvar", &["VAR_XCOORD"]),c("ifnotequal", &["15","MnN2SouthBrannicMission"]),
            c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["3","MnN2SouthBrannicMission"]),c("sjump", &["MnN2SouthBrannicAct"])]);
        call=c("scall", &["MnN2SouthBrannicLocal"]);
    }
    put(room,"MnN2SouthBrannicFirstMission",vec![c("checkevent", &["EVENT_MN_HEADWATERS_REPORT"]),c("iftrue", &[DONE]),
        c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),c("iftrue", &[DONE]),call,end()]);
    put(room,FIRST,vec![c("scall", &["MnN2SouthBrannicFirstMission"]),c("sjump", &["MnN2SouthBrannicGrant"])]);
    let won=rows(room,"MnCapitolWon")?;
    ensure!(won.contains(&c("setflag", &["ENGINE_FOGBADGE"]))&&won.contains(&c("setevent", &["EVENT_MN_GYM_4_DEFEATED"]))
        && won.last()==Some(&c("sjump", &[REWARD])));
    *won.last_mut().context("Brannic victory award")?=c("sjump", &[FIRST]);
    // The ring remains physical evidence on the Dispatch desk, not a home gift.
    text(room,"MnSurveyBrannicLostText",&["BRANNIC: MINA needs Ellis's broken-ring sketch. If ICE still has him, look at RAIL DISPATCH, west-bank MINNEAPOLIS.","If he's safe, inspect his desk inside RAIL DISPATCH, just left of the entrance aisle."]);
    Ok(())
}
fn witness(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    const WORKER: &str = "MnN2SouthPrairieWorker";
    actor(room, WORKER, "SPRITE_POKEFAN_M", (56, 15), "RIGHT", None);
    put(
        room,
        WORKER,
        vec![c("jumptextfaceplayer", &["MnN2SouthWitnessText"])],
    );
    movement(room, "MnN2SouthWorkerApproach", &["RIGHT", "RIGHT"]);
    movement(room, "MnN2SouthWorkerLeave", &["LEFT", "LEFT", "LEFT"]);
    seen(
        room,
        "MnN2SouthWitness",
        WITNESS,
        &[
            "WORKER: Our pumps are gone! They had an ICE emblem and a work order. I thought the men were fixing them!",
            "The fields are drying out. ICE blocked the north road. TORVEN sent me to warn trainers.",
            "Follow ROUTE 2 west to MANKATO. TORVEN will meet you at the approach. Please help him stop the next shipment!",
        ],
    );
    put(
        room,
        "MnN2SouthWitnessEntry",
        vec![
            c("checkflag", &[CARE]),
            c("iffalse", &[DONE]),
            c("checkevent", &[B1]),
            c("iffalse", &[DONE]),
            c("checkevent", &[WITNESS]),
            c("iftrue", &[DONE]),
            c("sjump", &["MnN2SouthWitness"]),
        ],
    );
    let cue = rows(room, "MnN2SouthWitness")?;
    cue.splice(
        0..0,
        [
            c("appear", &[WORKER]),
            c("applymovement", &[WORKER, "MnN2SouthWorkerApproach"]),
        ],
    );
    let i = cue.len() - 1;
    cue.splice(
        i..i,
        [
            c("applymovement", &[WORKER, "MnN2SouthWorkerLeave"]),
            c("disappear", &[WORKER]),
        ],
    );
    put(
        room,
        "MnN2SouthWorkerHide",
        vec![c("disappear", &[WORKER]), end()],
    );
    let entry = rows(room, "MnN2SouthWitnessEntry")?;
    for row in entry.iter_mut() {
        if *row == c("iftrue", &[DONE]) {
            *row = c("iftrue", &["MnN2SouthWorkerHide"])
        } else if *row == c("iffalse", &[DONE]) {
            *row = c("iffalse", &["MnN2SouthWorkerHide"])
        }
    }
    speaker(room, "MnN2SouthWitness", "MnN2SouthPrairieWorker")?;
    open_scene(data, room, "MnN2SouthWitnessEntry");
    Ok(())
}
fn mankato(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    const CAP: &str = "MnN2SouthConvoyCaptain";
    const CREW: &str = "MnN2SouthConvoyCrew";
    const TORVEN: &str = "MnN2SouthTorvenStreet";
    actor(
        room,
        TORVEN,
        "SPRITE_MN_LEADER_TORVEN",
        (44, 18),
        "RIGHT",
        None,
    );
    put(
        room,
        TORVEN,
        vec![c("jumptextfaceplayer", &["MnN2SouthMankatoWarningText"])],
    );
    movement(room, "MnN2SouthTorvenApproach", &["RIGHT", "RIGHT"]);
    movement(room, "MnN2SouthTorvenLeave", &["LEFT", "LEFT", "LEFT"]);

    actor(room, CAP, "SPRITE_MN_ICE_OPERATIVE", (24, 0), "DOWN", None);
    actor(room, CREW, "SPRITE_MN_ICE_AGENT", (25, 0), "DOWN", None);
    text(
        room,
        "MnN2SouthRoadBlockText",
        &[
            "ICE: The north road to MINNEAPOLIS is closed. VOSS wants these pumps on the freight train before dark!",
            "ICE: TORVEN keeps asking for a permit. Go complain at his GYM. We're not moving these barriers until the trucks leave.",
        ],
    );
    put(
        room,
        CAP,
        vec![c("jumptextfaceplayer", &["MnN2SouthRoadBlockText"])],
    );
    put(
        room,
        CREW,
        vec![c("jumptextfaceplayer", &["MnN2SouthRoadBlockText"])],
    );
    seen(
        room,
        "MnN2SouthMankatoWarning",
        ACTIVE,
        &[
            "TORVEN: TAMARACK asked me to check the fields. Team ICE showed me a repair permit.",
            "But they are hauling our pumps away! Our fields will dry up. They blocked the north road.",
            "Meet me at my GYM on the west side. I'll ask for a copy of that permit. If it's false, we'll stop the convoy.",
        ],
    );
    put(
        room,
        "MnN2SouthMankatoEntry",
        vec![
            c("checkevent", &[LEFT]),
            c("iftrue", &["MnN2SouthRoadClear"]),
            c("checkflag", &[PRAIRIE]),
            c("iftrue", &["MnN2SouthMankatoWon"]),
            c("checkevent", &[ACTIVE]),
            c("iftrue", &[DONE]),
            c("checkflag", &[CARE]),
            c("iffalse", &[DONE]),
            c("sjump", &["MnN2SouthMankatoWarning"]),
        ],
    );
    put(
        room,
        "MnN2SouthMankatoWon",
        vec![
            c("checkevent", &[ACTIVE]),
            c("iffalse", &["MnN2SouthRoadClear"]),
            c("sjump", &["MnN2SouthConvoyDeparture"]),
        ],
    );
    // The original gym return square (10,12) is on the main plaza.
    // Show departing grunts in the player's viewport before clearing the road.
    text(
        room,
        "MnN2SouthConvoyDepartureText",
        &[
            "ICE CAPTAIN: Move out! MINNEAPOLIS, before dark! VOSS says the freight clerk mustn't make that call!",
            "TORVEN: They ran when I asked for the permit! A freight clerk? Follow Route 3 north to MINNEAPOLIS. Find Rail Dispatch!",
        ],
    );
    movement(room, "MnN2SouthRush", &["RIGHT", "RIGHT", "RIGHT"]);
    // Genuine native LCD review showed the old positions y13 hidden by the
    // dialogue box and x15 clipped. The real gym facade occupies y11 and
    // north; put the three speakers on the same public sidewalk as the
    // player at y12, not on the building. Check every authored actor step
    // before using this tighter camera-aware choreography.
    let visible_lane = [
        (7, 12),
        (8, 12),
        (9, 12),
        (11, 12),
        (12, 12),
        (13, 12),
        (10, 13),
        (11, 13),
    ]
    .into_iter()
    .all(|(x, y)| staging_floor(data, room, x, y, &[]));
    let torven_lane = (11..=14).all(|x| staging_floor(data, room, x, 13, &[]));
    let mut departure = vec![
        c("readvar", &["VAR_XCOORD"]),
        c("ifnotequal", &["10", "MnN2SouthConvoySpeech"]),
        c("readvar", &["VAR_YCOORD"]),
        c("ifnotequal", &["12", "MnN2SouthConvoySpeech"]),
    ];
    if visible_lane {
        movement(room, "MnN2SouthCameraRush", &["RIGHT", "RIGHT"]);
        movement(room, "MnN2SouthCameraCrew", &["RIGHT", "UP"]);
        departure.extend([
            c("moveobject", &[CAP, "11", "12"]),
            c("moveobject", &[CREW, "10", "13"]),
            c("applymovement", &[CAP, "MnN2SouthCameraRush"]),
            c("applymovement", &[CREW, "MnN2SouthCameraCrew"]),
            c("turnobject", &[CREW, "RIGHT"]),
            c("moveobject", &[TORVEN, "7", "12"]),
            c("applymovement", &[TORVEN, "MnN2SouthCameraRush"]),
            c("turnobject", &[TORVEN, "RIGHT"]),
            c("showemote", &["EMOTE_SHOCK", TORVEN, "15"]),
        ]);
    } else {
        // Different authored map dimensions retain their original proven
        // convoy staging and the same required story/roadblock release.
        departure.extend([
            c("moveobject", &[CAP, "12", "12"]),
            c("moveobject", &[CREW, "11", "13"]),
            c("applymovement", &[CAP, "MnN2SouthRush"]),
            c("applymovement", &[CREW, "MnN2SouthRush"]),
        ]);
        if torven_lane {
            departure.extend([
                c("moveobject", &[TORVEN, "11", "13"]),
                c("turnobject", &[TORVEN, "UP"]),
                c("showemote", &["EMOTE_SHOCK", TORVEN, "15"]),
            ]);
        }
    }
    departure.push(c("sjump", &["MnN2SouthConvoySpeech"]));
    put(room, "MnN2SouthConvoyDeparture", departure);
    movement(room, "MnN2SouthRushNorth", &["UP", "UP"]);
    movement(room, "MnN2SouthRushWest", &["LEFT", "LEFT", "LEFT"]);
    for (label, a, b, path) in [
        (
            "MnN2SouthConvoyNorth",
            ("24", "2"),
            ("25", "3"),
            "MnN2SouthRushNorth",
        ),
        (
            "MnN2SouthConvoyEast",
            ("44", "18"),
            ("43", "19"),
            "MnN2SouthRushWest",
        ),
        (
            "MnN2SouthConvoyClinic",
            ("21", "13"),
            ("22", "13"),
            "MnN2SouthRush",
        ),
    ] {
        put(
            room,
            label,
            vec![
                c("moveobject", &[CAP, a.0, a.1]),
                c("moveobject", &[CREW, b.0, b.1]),
                c("applymovement", &[CAP, path]),
                c("applymovement", &[CREW, path]),
                c("sjump", &["MnN2SouthConvoySpeech"]),
            ],
        );
    }
    put(
        room,
        "MnN2SouthConvoyAlternate",
        vec![
            c("readvar", &["VAR_XCOORD"]),
            c("ifequal", &["47", "MnN2SouthConvoyEast"]),
            c("ifequal", &["21", "MnN2SouthConvoyClinic"]),
            c("readvar", &["VAR_YCOORD"]),
            c("ifequal", &["1", "MnN2SouthConvoyNorth"]),
            c("sjump", &["MnN2SouthConvoySpeech"]),
        ],
    );
    let cue = rows(room, "MnN2SouthConvoyDeparture")?;
    for row in cue.iter_mut() {
        if *row == c("ifnotequal", &["10", "MnN2SouthConvoySpeech"]) {
            *row = c("ifnotequal", &["10", "MnN2SouthConvoyAlternate"])
        }
    }
    let mut depart = page("MnN2SouthConvoyDepartureText");
    depart.extend([
        c("setevent", &[LEFT]),
        c("disappear", &[CAP]),
        c("disappear", &[CREW]),
        c("disappear", &[TORVEN]),
        end(),
    ]);
    put(room, "MnN2SouthConvoySpeech", depart);
    put(
        room,
        "MnN2SouthRoadClear",
        vec![c("disappear", &[CAP]), c("disappear", &[CREW]), end()],
    );
    // Already through this road in an old save? No new battle or scene.
    let old = rows(room, "MnPrairieRoadGift")?.clone();
    put(room, "MnN2SouthPrairieGiftOriginal", old);
    put(
        room,
        "MnPrairieRoadGift",
        vec![
            c("readvar", &["VAR_FACING"]),
            c("ifnotequal", &["UP", "MnN2SouthPrairieGiftOriginal"]),
            c("checkflag", &[PRAIRIE]),
            c("iftrue", &["MnN2SouthGiftAfterDeparture"]),
            c("sjump", &["MnN2SouthPushBack"]),
        ],
    );
    movement(room, "MnN2SouthBackStep", &["DOWN"]);
    let mut denied = page("MnN2SouthRoadBlockText");
    denied.extend([c("applymovement", &["PLAYER", "MnN2SouthBackStep"]), end()]);
    put(room, "MnN2SouthPushBack", denied);
    put(
        room,
        "MnN2SouthGiftAfterDeparture",
        vec![
            c("scall", &["MnN2SouthMankatoEntry"]),
            c("sjump", &["MnN2SouthPrairieGiftOriginal"]),
        ],
    );
    let cue = rows(room, "MnN2SouthMankatoWarning")?;
    cue.splice(
        0..0,
        [
            c("appear", &[TORVEN]),
            c("applymovement", &[TORVEN, "MnN2SouthTorvenApproach"]),
        ],
    );
    let i = cue.len() - 1;
    cue.splice(
        i..i,
        [
            c("applymovement", &[TORVEN, "MnN2SouthTorvenLeave"]),
            c("disappear", &[TORVEN]),
        ],
    );
    rows(room, "MnN2SouthMankatoEntry")?.insert(0, c("disappear", &[TORVEN]));
    speaker(room, "MnN2SouthMankatoWarning", "MnN2SouthTorvenStreet")?;
    for x in [24, 25] {
        coordinate(room, x, 1, "MnPrairieRoadGift");
    }
    open_scene(data, room, "MnN2SouthMankatoEntry");
    Ok(())
}
fn tail(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    const GRUNT: &str = "MN_N2_CONVOY_TAIL";
    const FIELD: &str = "MnN2SouthTailGrunt";
    let mut trainer = data
        .trainers
        .get("MN_ICE_HQ_OPERATIONS_GUARD")
        .context("ICE grunt")?
        .clone();
    let dvs = trainer.party.first().context("grunt DVs")?.dvs;
    let class = trainer.trainer_class.clone();
    trainer.trainer_id = GRUNT.into();
    trainer.name = "ICE GRUNT".into();
    trainer.party.clear();
    trainer.win_quote.clear();
    trainer.lose_quote.clear();
    for (species, level) in [("CINDORE", 15), ("LEECHIMP", 16)] {
        trainer
            .party
            .push(crystal_core::models::TrainerPartyPokemon {
                species: species.into(),
                level,
                item: None,
                dvs,
                moves: data.create_pokemon(species, level, dvs)?.moves,
            });
    }
    data.trainers.insert(trainer)?;
    ensure!(
        data.story_event_script_constants
            .global
            .insert(GRUNT.into(), 86)
            .is_none(),
        "tail trainer occupied"
    );
    actor(room, FIELD, "SPRITE_MN_ICE_AGENT", (18, 12), "DOWN", None);
    text(
        room,
        "MnN2SouthTailChallengeText",
        &[
            "ICE GRUNT: You again? The pumps are at RAIL DISPATCH by now. VOSS told me to keep witnesses off this road!",
        ],
    );
    text(
        room,
        "MnN2SouthTailLossText",
        &["ICE GRUNT: You cannot catch up now!"],
    );
    text(
        room,
        "MnN2SouthTailWinText",
        &["Blast! I'll miss the convoy!"],
    );
    text(
        room,
        "MnN2SouthTailAfterText",
        &[
            "Fine! The clerk saw our false orders. He tried to call the police. VOSS took him into Rail Dispatch in MINNEAPOLIS!",
        ],
    );
    let mut fight = page("MnN2SouthTailChallengeText");
    fight.insert(0, c("appear", &[FIELD]));
    fight.extend([
        c(
            "winlosstext",
            &["MnN2SouthTailWinText", "MnN2SouthTailLossText"],
        ),
        c("loadtrainer", &[&class, GRUNT]),
        c("startbattle", &[]),
        c("reloadmapafterbattle", &[]),
        c("setevent", &[TAIL]),
    ]);
    fight.extend(page("MnN2SouthTailAfterText"));
    movement(room, "MnN2SouthTailRun", &["UP", "UP"]);
    fight.extend([
        c("applymovement", &[FIELD, "MnN2SouthTailRun"]),
        c("disappear", &[FIELD]),
        end(),
    ]);
    put(room, "MnN2SouthTailFight", fight);
    put(
        room,
        FIELD,
        vec![
            c("checkevent", &[LEFT]),
            c("iffalse", &[DONE]),
            c("checkevent", &[TAIL]),
            c("iftrue", &[DONE]),
            c("sjump", &["MnN2SouthTailFight"]),
        ],
    );
    put(
        room,
        "MnN2SouthTailEntry",
        vec![
            c("checkevent", &[LEFT]),
            c("iffalse", &["MnN2SouthTailHide"]),
            c("checkevent", &[TAIL]),
            c("iftrue", &["MnN2SouthTailHide"]),
            c("readvar", &["VAR_FACING"]),
            c("ifnotequal", &["UP", DONE]),
            c("readvar", &["VAR_YCOORD"]),
            c("ifnotequal", &["15", DONE]),
            c("sjump", &["MnN2SouthTailFight"]),
        ],
    );
    put(
        room,
        "MnN2SouthTailHide",
        vec![c("disappear", &[FIELD]), end()],
    );
    // When coming from Mankato the two local south lanes are x18/19.
    put(
        room,
        "MnN2SouthTailApproach",
        vec![
            c("checkevent", &[LEFT]),
            c("iffalse", &[DONE]),
            c("checkevent", &[TAIL]),
            c("iftrue", &[DONE]),
            c("readvar", &["VAR_FACING"]),
            c("ifnotequal", &["UP", DONE]),
            c("sjump", &["MnN2SouthTailFight"]),
        ],
    );
    for x in [18, 19] {
        coordinate(room, x, 14, "MnN2SouthTailApproach");
    }
    speaker(room, "MnN2SouthTailFight", FIELD)?;
    let steps = rows(room, "MnN2SouthTailFight")?;
    let i = steps
        .iter()
        .position(|r| r == &c("opentext", &[]))
        .context("tail starts challenge")?;
    let j = steps
        .iter()
        .skip(i + 1)
        .position(|r| r == &c("closetext", &[]))
        .context("tail closes challenge")?
        + i
        + 1;
    steps.insert(j + 1, c("setlasttalked", &["-1"]));
    let i = steps
        .iter()
        .rposition(|r| r == &c("opentext", &[]))
        .context("tail aftermath")?;
    steps.insert(i, c("setlasttalked", &[FIELD]));
    open_scene(data, room, "MnN2SouthTailEntry");
    Ok(())
}
fn metro(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    const GUIDE: &str = "MnN2SouthJoStreet";
    const ELLIS: &str = "MnN2SouthEllisStreet";
    actor(room, ELLIS, "SPRITE_FISHER", (24, 35), "LEFT", None);
    put(
        room,
        ELLIS,
        vec![c("jumptextfaceplayer", &["MnN2SouthReuniteText"])],
    );
    movement(room, "MnN2SouthEllisWalk", &["DOWN"]);

    actor(room, GUIDE, "SPRITE_TEACHER", (22, 42), "RIGHT", None);
    text(
        room,
        "MnN2SouthJoStreetText",
        &[
            "JO: Please! ELLIS never came home from his freight shift. Are you the trainer asking about the missing pumps? He phoned to say the shipping orders were false. Then the line went dead!",
            "He never misses supper. Please help me find him! His shift papers are at home. Meet me at my house south of Rail Dispatch, on the west bank.",
        ],
    );
    text(
        room,
        "MnN2SouthJoReminderText",
        &["This is my house. Come inside! ELLIS left his shift papers here. I'll show you where he works."],
    );
    movement(room, "MnN2SouthJoApproach", &["UP"]);
    let mut met = vec![
        c("moveobject", &[GUIDE, "41", "62"]),
        c("applymovement", &[GUIDE, "MnN2SouthJoApproach"]),
        c("sjump", &["MnN2SouthJoWords"]),
    ];
    put(room, "MnN2SouthJoSouth", std::mem::take(&mut met));
    for (entry, x, y) in [
        ("MnN2SouthJoNorth", "41", "2"),
        ("MnN2SouthJoEast", "77", "37"),
        ("MnN2SouthJoCenter", "62", "27"),
    ] {
        put(
            room,
            entry,
            vec![
                c("moveobject", &[GUIDE, x, y]),
                c("turnobject", &[GUIDE, "DOWN"]),
                c("sjump", &["MnN2SouthJoWords"]),
            ],
        );
    }
    // The original south scene took a step AWAY from the arriving player;
    // all other arrival copies appeared already facing the wrong way. Use
    // real clear approach lanes on the native city's two-wide streets.
    // Each actor walks toward the player before speaking, whichever real
    // seam or Center exit led here. The old staging remains a fallback if
    // a room's source geometry changes; no new triggers, flags or footprints.
    for (entry, walk, start, lane, steps) in [
        ("MnN2SouthJoSouth", "MnN2SouthJoRunSouth", (41u16,59u16),
            &[(41u16,59u16),(41,60),(41,61)][..], &["DOWN","DOWN"][..]),
        ("MnN2SouthJoNorth", "MnN2SouthJoRunNorth", (41u16,4u16),
            &[(41u16,4u16),(41,3),(41,2)][..], &["UP","UP"][..]),
        ("MnN2SouthJoEast", "MnN2SouthJoRunEast", (75u16,37u16),
            &[(75u16,37u16),(76,37),(77,37)][..], &["RIGHT","RIGHT"][..]),
        ("MnN2SouthJoCenter", "MnN2SouthJoRunCenter", (65u16,27u16),
            &[(65u16,27u16),(64,27),(63,27),(62,27)][..], &["LEFT","LEFT","LEFT"][..]),
    ] {
        if lane.iter().all(|&(x,y)| staging_floor(data,room,x,y,&[GUIDE])) {
            movement(room,walk,steps);
            put(room,entry,vec![
                c("moveobject", &[GUIDE,&start.0.to_string(),&start.1.to_string()]),
                c("appear", &[GUIDE]),
                c("applymovement", &[GUIDE,walk]),
                c("faceobject", &[GUIDE,"PLAYER"]),
                c("sjump", &["MnN2SouthJoWords"]),
            ]);
        }
    }
    let mut meet = page("MnN2SouthJoStreetText");
    meet.extend([
        c("setevent", &[JO]),
        c("moveobject", &[GUIDE, "22", "42"]),
        end(),
    ]);
    put(room, "MnN2SouthJoWords", meet);
    // Exact Center return is (63,26), not every map position with x=63.
    // An older save leaving any real city building can hear the same witness
    // from nearby native sidewalk rather than Jo speaking across town.
    let returns = room.events.warps.iter()
        .filter(|w| w.target_map_constant == "MN_MINNEAPOLIS")
        .map(|w| (w.x,w.y)).collect::<std::collections::BTreeSet<_>>();
    let mut by_x: BTreeMap<u16,Vec<(u16,String)>> = BTreeMap::new();
    for (x,y) in returns {
        if (x,y)==(63,26) { continue; }
        let mut choice = None;
        for (dx,dy,step) in [(0i32,1i32,"UP"),(1,0,"LEFT"),(-1,0,"RIGHT"),(0,-1,"DOWN")] {
            let at = |d:i32| -> Option<(u16,u16)> {
                Some((u16::try_from(i32::from(x)+dx*d).ok()?,u16::try_from(i32::from(y)+dy*d).ok()?))
            };
            for distance in [3,2] {
                if let (Some(start),Some(next)) = (at(distance),at(distance-1))
                    && staging_floor(data,room,start.0,start.1,&[GUIDE])
                    && staging_floor(data,room,next.0,next.1,&[GUIDE])
                { choice=Some((start,step));break; }
            }
            if choice.is_some() { break; }
        }
        let Some((start,step))=choice else {continue;};
        let label=format!("MnN2SouthJoDoor{x}Y{y}");
        let walk=format!("{label}Walk");
        movement(room,&walk,&[step]);
        put(room,&label,vec![
            c("moveobject", &[GUIDE,&start.0.to_string(),&start.1.to_string()]),
            c("appear", &[GUIDE]),
            c("applymovement", &[GUIDE,&walk]),
            c("faceobject", &[GUIDE,"PLAYER"]),
            c("sjump", &["MnN2SouthJoWords"]),
        ]);
        by_x.entry(x).or_default().push((y,label));
    }
    by_x.entry(63).or_default().push((26,"MnN2SouthJoCenter".into()));
    let mut dispatch=vec![c("readvar", &["VAR_YCOORD"]),
        c("ifequal", &["63","MnN2SouthJoSouth"]),
        c("ifequal", &["0","MnN2SouthJoNorth"]),
        c("readvar", &["VAR_XCOORD"]),
        c("ifequal", &["79","MnN2SouthJoEast"]),
    ];
    for (x,cases) in by_x {
        let label=format!("MnN2SouthJoDoorsX{x}");
        dispatch.push(c("ifequal", &[&x.to_string(),&label]));
        let mut checks=vec![c("readvar", &["VAR_YCOORD"])];
        for (y,scene) in cases {checks.push(c("ifequal", &[&y.to_string(),&scene]));}
        checks.push(c("sjump", &["MnN2SouthJoWords"]));
        put(room,&label,checks);
    }
    dispatch.push(c("sjump", &["MnN2SouthJoWords"]));
    put(room,"MnN2SouthJoMeet",dispatch);
    put(
        room,
        GUIDE,
        vec![
            c("checkevent", &[JO]),
            c("iffalse", &["MnN2SouthJoMeet"]),
            c("jumptextfaceplayer", &["MnN2SouthJoReminderText"]),
        ],
    );
    seen(
        room,
        "MnN2SouthReunite",
        REUNION,
        &[
            "JO: ELLIS! You're safe!",
            "ELLIS: JO! I'm all right. This trainer freed me. I have the real car numbers. Mina at Union Depot in ST. PAUL can trace them.",
            "JO: I thought I'd never hear your voice again. Thank you, trainer.",
            "ELLIS: I'll bring the papers to AVRIN. Go to his GYM, then take the east road to ST. PAUL. MINA will be waiting.",
        ],
    );
    put(
        room,
        "MnN2SouthMetroEntry",
        vec![
            c("checkevent", &[RESCUED]),
            c("iftrue", &["MnN2SouthMetroRescued"]),
            c("checkevent", &[JOINED]),
            c("iftrue", &["MnN2SouthJoHide"]),
            c("checkevent", &[LEFT]),
            c("iftrue", &["MnN2SouthMetroJoLead"]),
            // A save that earned Prairie before the convoy existed need not
            // leave Minneapolis or pretend it fought the trailing grunt.
            c("checkevent", &[ACTIVE]),
            c("iftrue", &["MnN2SouthJoHide"]),
            c("checkflag", &[PRAIRIE]),
            c("iffalse", &["MnN2SouthJoHide"]),
            c("sjump", &["MnN2SouthMetroJoLead"]),
        ],
    );
    put(
        room,
        "MnN2SouthMetroJoLead",
        vec![
            c("checkevent", &[JO]),
            c("iftrue", &["MnN2SouthJoCheckHouse"]),
            c("sjump", &["MnN2SouthJoMeet"]),
        ],
    );
    put(
        room,
        "MnN2SouthMetroRescued",
        vec![
            c("checkevent", &[JO]),
            c("iffalse", &["MnN2SouthJoHide"]),
            c("checkevent", &[REUNION]),
            c("iftrue", &[DONE]),
            c("sjump", &["MnN2SouthReunite"]),
        ],
    );
    put(
        room,
        "MnN2SouthJoHide",
        vec![c("disappear", &[GUIDE]), end()],
    );
    rows(room, "MnN2SouthMetroEntry")?.insert(0, c("disappear", &[ELLIS]));
    let cue = rows(room, "MnN2SouthReunite")?;
    cue.splice(
        0..0,
        [
            c("appear", &[ELLIS]),
            c("appear", &[GUIDE]),
            c("moveobject", &[GUIDE, "23", "36"]),
            c("applymovement", &[ELLIS, "MnN2SouthEllisWalk"]),
            c("turnobject", &[ELLIS, "LEFT"]),
        ],
    );
    let i = cue.len() - 1;
    cue.splice(i..i, [c("disappear", &[GUIDE]), c("disappear", &[ELLIS])]);
    // On the real west-bank Dispatch exit Jo runs the last step to Ellis,
    // instead of the two actors silently appearing in adjacent squares.
    // The source lane is certified; a legacy/noncanonical arrival retains
    // the original reunion and its same receipt, never requires a detour.
    let reunion_lane = [(23,37),(23,36),(24,35),(24,36)]
        .into_iter().all(|(x,y)| staging_floor(data,room,x,y,&[GUIDE,ELLIS]));
    if reunion_lane {
        let old = rows(room,"MnN2SouthReunite")?.clone();
        put(room,"MnN2SouthReuniteFallback",old);
        put(room,"MnN2SouthReunite",vec![
            c("readvar", &["VAR_XCOORD"]),
            c("ifequal", &["25","MnN2SouthReuniteY"]),
            c("sjump", &["MnN2SouthReuniteFallback"]),
        ]);
        put(room,"MnN2SouthReuniteY",vec![
            c("readvar", &["VAR_YCOORD"]),
            c("ifequal", &["34","MnN2SouthReuniteActed"]),
            c("sjump", &["MnN2SouthReuniteFallback"]),
        ]);
        movement(room,"MnN2SouthJoReunionRun",&["UP"]);
        text(room,"MnN2SouthReunionThanksText",&[
            "JO: We didn't even know you. You came when I asked for help, and brought him home.",
            "Thank you. Don't be a stranger. We'll have the kettle on.",
        ]);
        let mut acted=vec![
            c("appear", &[ELLIS]),
            c("moveobject", &[GUIDE,"23","37"]),
            c("appear", &[GUIDE]),
            c("applymovement", &[ELLIS,"MnN2SouthEllisWalk"]),
            c("applymovement", &[GUIDE,"MnN2SouthJoReunionRun"]),
            c("faceobject", &[ELLIS,GUIDE]),
            c("faceobject", &[GUIDE,ELLIS]),
            c("showemote", &["EMOTE_HAPPY",GUIDE,"12"]),
        ];
        // Main reunion's existing emotional and next-city text is unchanged.
        acted.extend(page("MnN2SouthReuniteText"));
        acted.extend([
            c("faceobject", &[GUIDE,"PLAYER"]),
            c("faceobject", &[ELLIS,"PLAYER"]),
            c("setlasttalked", &[GUIDE]),
        ]);
        acted.extend(page("MnN2SouthReunionThanksText"));
        acted.extend([
            c("setlasttalked", &["-1"]),
            c("setevent", &[REUNION]),
            c("disappear", &[GUIDE]),
            c("disappear", &[ELLIS]),
            end(),
        ]);
        put(room,"MnN2SouthReuniteActed",acted);
    }
    put(
        room,
        "MnN2SouthJoCheckHouse",
        vec![
            c("checkevent", &[SEARCH]),
            c("iftrue", &["MnN2SouthJoHide"]),
            end(),
        ],
    );
    let entry = rows(room, "MnN2SouthMetroEntry")?;
    for row in entry.iter_mut() {
        if *row == c("iftrue", &[DONE]) {
            *row = c("iftrue", &["MnN2SouthJoCheckHouse"])
        }
    }
    let rescued = rows(room, "MnN2SouthMetroRescued")?;
    for row in rescued.iter_mut() {
        if *row == c("iftrue", &[DONE]) {
            *row = c("iftrue", &["MnN2SouthJoHide"])
        }
    }
    speaker(room, "MnN2SouthJoWords", GUIDE)?;
    open_scene(data, room, "MnN2SouthMetroEntry");
    Ok(())
}
fn jo_house(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    seen(
        room,
        "MnN2SouthJoPromise",
        SEARCH,
        &[
            "JO: Here, his shift papers. Both show the same car number and ELLIS's signature, but different destinations. Someone changed the shipping orders after he signed them.",
            "A neighbor saw Team ICE seal the freight hall. ELLIS never came out. He'll know which car took the pumps!",
            "Go straight north to RAIL DISPATCH. It's west of the GYM. Please bring ELLIS back safely!",
        ],
    );
    put(
        room,
        "MnN2SouthJoHouseEntry",
        vec![
            c("checkevent", &[RESCUED]),
            c("iftrue", &[DONE]),
            c("checkevent", &[JO]),
            c("iffalse", &[DONE]),
            c("checkevent", &[SEARCH]),
            c("iftrue", &[DONE]),
            c("sjump", &["MnN2SouthJoFetchCheck"]),
        ],
    );
    rows(room, "MN_MP_DISPATCHER_PARTNER")?.splice(
        0..0,
        [
            c("scall", &["MnN2SouthJoHouseEntry"]),
            c("setlasttalked", &["MN_MP_DISPATCHER_PARTNER"]),
        ],
    );
    text(
        room,
        "MN_MP_DISPATCHER_PARTNERText",
        &["Rail Dispatch is straight north of this house. Please find Ellis!"],
    );
    speaker(room, "MnN2SouthJoPromise", "MN_MP_DISPATCHER_PARTNER")?;
    const JO_HOME: &str = "MN_MP_DISPATCHER_PARTNER";
    if !room.objects.iter().any(|actor| {
        (actor.object_identifier.as_deref() == Some(JO_HOME) || actor.script == JO_HOME)
            && actor.x == 6
            && actor.y == 3
    }) || ![(7, 3), (7, 4), (6, 4), (6, 5)]
        .into_iter()
        .all(|(x, y)| staging_floor(data, room, x, y, &[]))
    {
        put(
            room,
            "MnN2SouthJoFetchCheck",
            vec![c("sjump", &["MnN2SouthJoPromise"])],
        );
        open_scene(data, room, "MnN2SouthJoHouseEntry");
        return Ok(());
    }
    put(
        room,
        "MnN2SouthJoFetchCheck",
        vec![
            c("readvar", &["VAR_XCOORD"]),
            c("ifequal", &["5", "MnN2SouthJoFetchLanding"]),
            c("ifequal", &["6", "MnN2SouthJoFetchLanding"]),
            c("sjump", &["MnN2SouthJoPromise"]),
        ],
    );
    put(
        room,
        "MnN2SouthJoFetchLanding",
        vec![
            c("readvar", &["VAR_YCOORD"]),
            c("ifequal", &["6", "MnN2SouthJoFetchActed"]),
            c("ifequal", &["7", "MnN2SouthJoFetchActed"]),
            c("sjump", &["MnN2SouthJoPromise"]),
        ],
    );
    movement(room, "MnN2SouthJoBookshelf", &["RIGHT"]);
    movement(room, "MnN2SouthJoPapers", &["DOWN", "LEFT", "DOWN"]);
    movement(room, "MnN2SouthJoPutPapersBack", &["UP", "UP"]);
    text(
        room,
        "MnN2SouthJoFetchText",
        &[
            "JO: I kept his copies of the shipping orders right here.",
            "Look at this. Two slips, the same car number and ELLIS's signature. But the destination is different on each!",
        ],
    );
    let mut acted = vec![
        c("applymovement", &[JO_HOME, "MnN2SouthJoBookshelf"]),
        c("turnobject", &[JO_HOME, "RIGHT"]),
        c("showemote", &["EMOTE_SHOCK", JO_HOME, "15"]),
        c("applymovement", &[JO_HOME, "MnN2SouthJoPapers"]),
        c("faceobject", &[JO_HOME, "PLAYER"]),
    ];
    acted.extend(page("MnN2SouthJoFetchText"));
    acted.extend([
        c("scall", &["MnN2SouthJoPromise"]),
        c("applymovement", &[JO_HOME, "MnN2SouthJoPutPapersBack"]),
        c("turnobject", &[JO_HOME, "DOWN"]),
        end(),
    ]);
    put(room, "MnN2SouthJoFetchActed", acted);
    speaker(room, "MnN2SouthJoFetchActed", JO_HOME)?;
    open_scene(data, room, "MnN2SouthJoHouseEntry");
    Ok(())
}
fn dispatch(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    // Guard both entry trigger programs, but never interrupt an existing
    // rescue in progress (joined ICE or a rescued dispatcher).
    for (label, suffix) in [("MnNICEJoin", "Left"), ("MnNICEJoinRight", "Right")] {
        let original = rows(room, label)?.clone();
        let continuation = format!("MnN2SouthJoin{suffix}");
        put(room, &continuation, original);
        put(
            room,
            label,
            vec![
                c("checkevent", &[JOINED]),
                c("iftrue", &[&continuation]),
                c("checkevent", &[RESCUED]),
                c("iftrue", &[&continuation]),
                c("checkevent", &[LEFT]),
                c("iffalse", &[&continuation]),
                c("checkevent", &[SEARCH]),
                c("iftrue", &[&continuation]),
                c("sjump", &["MnN2SouthDispatchDenied"]),
            ],
        );
    }
    text(
        room,
        "MnN2SouthDispatchDeniedText",
        &[
            "GUARD: Staff only! ELLIS? I don't know him. Ask for the clerk's shift papers at his house just south of here. JO lives there.",
        ],
    );
    let mut redirect = page("MnN2SouthDispatchDeniedText");
    redirect.extend([
        c("warpfacing", &["MN_MINNEAPOLIS", "25", "34", "DOWN"]),
        end(),
    ]);
    put(room, "MnN2SouthDispatchDenied", redirect);
    text(
        room,
        "MnFlowEllisAtDeskText",
        &[
            "ELLIS: That split-ring stamp! They stamped my real forms with it. I copied the car numbers. The pumps went to ST. PAUL. MINA at UNION DEPOT needs to see this!",
            "Come with me. Jo must be worried sick!",
        ],
    );
    // On either ordinary entry, new players can't bypass the mandatory Jo
    // conversation by slipping past the original recruitment trigger.
    put(
        room,
        "MnN2SouthDispatchEntry",
        vec![
            c("checkevent", &[JOINED]),
            c("iftrue", &[DONE]),
            c("checkevent", &[RESCUED]),
            c("iftrue", &[DONE]),
            c("checkevent", &[LEFT]),
            c("iffalse", &[DONE]),
            c("checkevent", &[SEARCH]),
            c("iftrue", &[DONE]),
            c("sjump", &["MnN2SouthDispatchDenied"]),
        ],
    );
    text(
        room,
        "MnN2SouthTailMissText",
        &[
            "The freight guard is waiting on ROUTE 3 just north of MANKATO. Stop him before entering Dispatch!",
        ],
    );
    let mut tail_denied = page("MnN2SouthTailMissText");
    tail_denied.extend([
        c("warpfacing", &["MN_MINNEAPOLIS", "25", "34", "DOWN"]),
        end(),
    ]);
    put(room, "MnN2SouthTailDenied", tail_denied);
    let e = rows(room, "MnN2SouthDispatchEntry")?;
    let pos = e
        .iter()
        .position(|r| r == &c("checkevent", &[SEARCH]))
        .context("Dispatch Jo gate")?;
    e.splice(
        pos..pos,
        [
            c("checkevent", &[TAIL]),
            c("iffalse", &["MnN2SouthTailDenied"]),
        ],
    );
    open_scene(data, room, "MnN2SouthDispatchEntry");
    Ok(())
}
fn ada(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    text(
        room,
        "MnIceHQCardOfferText",
        &[
            "ADA: Ellis tried to call for help. They locked him up, then seized our keys. I hid mine. Take this CARD KEY before they come back!",
        ],
    );
    text(
        room,
        "MnIceHQCardGivenText",
        &[
            "Take PAD H, southeast of my desk, to OPERATIONS. Use the CARD KEY at the RETURN shutter to get back to its main hall.",
            "Open the OPERATIONS shutter next. If the CARGO feed is already off, head straight to the southeast RELAY stairs. Otherwise shut off the cargo feed first.",
            "Cut the holding power. ELLIS is locked upstairs in RAIL DISPATCH!",
        ],
    );
    // Key acquisition and inventory success remain actual actions.
    let key_offer = rows(room, "MN_ICE_HQ_ADA")?.clone();
    let index = key_offer
        .iter()
        .position(|r| r == &c("giveitem", &["CARD_KEY", "1"]))
        .context("Ada's actual card key")?;
    let mut offer = page("MnIceHQCardOfferText");
    offer.pop();
    offer.extend_from_slice(&key_offer[index..]);
    put(room, "MnN2SouthAdaGive", offer);
    put(
        room,
        "MnN2SouthAdaEntry",
        vec![
            c("checkevent", &[SEARCH]),
            c("iffalse", &[DONE]),
            c("checkevent", &["EVENT_MN_ICE_HQ_CARD_RECEIVED"]),
            c("iftrue", &[DONE]),
            // Pad E has the same x as Pad B, but its lower Records
            // pocket is completely walled off from the staff wing. Only
            // actual nearby staff-wing landings may initiate this scene.
            c("readvar", &["VAR_XCOORD"]),
            c("ifequal", &["20", "MnN2SouthAdaByB"]),
            c("ifequal", &["26", "MnN2SouthAdaByH"]),
            end(),
        ],
    );
    const ADA:&str="MN_ICE_HQ_ADA";
    for (tag,landing,tiles,walk,back) in [
        ("B",(20,5),&[(24,5),(23,5),(22,5)][..],&["LEFT","LEFT","LEFT"][..],&["RIGHT","RIGHT","RIGHT"][..]),
        ("H",(26,9),&[(25,6),(25,7),(26,7)][..],&["DOWN","DOWN","RIGHT"][..],&["LEFT","UP","UP"][..]),
    ] {
        let check=format!("MnN2SouthAdaBy{tag}");
        let scene=format!("MnN2SouthAda{tag}Scene");
        let path=format!("{scene}Walk");
        let return_path=format!("{scene}Return");
        let correct_port=room.events.warps.iter().any(|w|(w.x,w.y)==landing);
        let correct_actor=room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(ADA) && (o.x,o.y)==(25,5));
        let clear=tiles.iter().all(|&(x,y)| staging_floor(data,room,x,y,&[ADA])
            && !room.events.coord_events.iter().any(|e|(e.x,e.y)==(x,y)));
        if !correct_port || !correct_actor || !clear {
            // A changed or legacy layout still supports the original manual
            // card-key talk. It cannot accidentally give the key remotely.
            put(room,&check,vec![end()]);
            continue;
        }
        put(room,&check,vec![c("readvar", &["VAR_YCOORD"]),
            c("ifequal", &[&landing.1.to_string(),&scene]),end()]);
        movement(room,&path,walk);
        movement(room,&return_path,back);
        put(room,&scene,vec![c("applymovement", &[ADA,&path]),
            c("faceobject", &[ADA,"PLAYER"]),
            c("showemote", &["EMOTE_SHOCK",ADA,"15"]),
            c("scall", &["MnN2SouthAdaGive"]),
            c("applymovement", &[ADA,&return_path]),
            c("turnobject", &[ADA,"DOWN"]),end()]);
    }
    speaker(room, "MnN2SouthAdaGive", "MN_ICE_HQ_ADA")?;
    open_scene(data, room, "MnN2SouthAdaEntry");
    Ok(())
}
fn mina_board(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    // The accepted first date offer is different from the later lake-log
    // comparison. Only this actual pre-St Cloud handoff needs the train cue.
    const MINA:&str="MN_NSTP_MINA";
    let on_post=room.objects.iter().any(|o|o.object_identifier.as_deref()==Some(MINA) && (o.x,o.y)==(18,16));
    let board=room.events.bg_events.iter().any(|e|(e.x,e.y)==(21,15) && e.script=="MN_GLACIER_LINE_TIMETABLE");
    // Keep one clear sight tile before the board; (20,15) is the
    // retained player-only depot arrival trigger, not a staging floor.
    let path=[(18,15),(19,15)];
    if !on_post || !board || !path.iter().all(|&(x,y)|staging_floor(data,room,x,y,&[MINA])
        && !room.events.coord_events.iter().any(|e|(e.x,e.y)==(x,y))) {
        return Ok(());
    }
    let original=rows(room,"MnFlowMinaOfferDate")?;
    let at=original.iter().position(|r|*r==c("writetext", &["MnNSTPMinaQuestText"]))
        .context("acknowledged Mina travel offer")?;
    ensure!(at>=2 && original[at-2..at]==[c("yesorno", &[]),c("iffalse", &["MnNSTPMinaDeclined"])]
        && original[at..].contains(&c("setevent", &["EVENT_MN_DEEP_BORE_MANIFEST_READ"])));
    original.insert(at,c("scall", &["MnN2SouthMinaBoardIfLocal"]));
    // Respect the actual player's lane, and never stage an actor across the
    // player or move them from an emergency callback's temporary post.
    put(room,"MnN2SouthMinaBoardIfLocal",vec![
        c("checkevent", &["EVENT_MN_RADIO_ICE_ALERT"]),c("iftrue", &[DONE]),
        c("readvar", &["VAR_XCOORD"]),c("ifnotequal", &["19",DONE]),
        c("readvar", &["VAR_YCOORD"]),c("ifnotequal", &["16",DONE]),
        c("sjump", &["MnN2SouthMinaBoardAct"]),
    ]);
    text(room,"MnN2SouthMinaBoardText",&[
        "MINA: The northbound train calls at ST CLOUD. That's where REED said he'd go.",
        "FINN was on the lift when it jammed. SERA saw it. We have to hear her before ICE hushes her too!",
    ]);
    movement(room,"MnN2SouthMinaBoardWalk",&["UP","RIGHT"]);
    movement(room,"MnN2SouthMinaBoardReturn",&["LEFT","DOWN"]);
    let mut acted=vec![c("closetext", &[]),c("applymovement", &[MINA,"MnN2SouthMinaBoardWalk"]),
        c("turnobject", &[MINA,"RIGHT"]),c("showemote", &["EMOTE_SHOCK",MINA,"15"]),
        c("setlasttalked", &[MINA])];
    acted.extend(page("MnN2SouthMinaBoardText"));
    acted.extend([c("applymovement", &[MINA,"MnN2SouthMinaBoardReturn"]),
        c("faceobject", &[MINA,"PLAYER"]),c("opentext", &[]),end()]);
    put(room,"MnN2SouthMinaBoardAct",acted);
    Ok(())
}
fn st_paul(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    const RUNNER: &str = "MnN2SouthDepotRunner";
    actor(room, RUNNER, "SPRITE_OFFICER", (4, 47), "LEFT", None);
    put(
        room,
        RUNNER,
        vec![c("jumptextfaceplayer", &["MnN2SouthMinaTipText"])],
    );
    movement(room, "MnN2SouthRunnerApproach", &["LEFT", "LEFT"]);
    movement(room, "MnN2SouthRunnerLeave", &["RIGHT", "RIGHT", "RIGHT"]);
    seen(
        room,
        "MnN2SouthMinaTip",
        MINA,
        &[
            "RUNNER: MINA sent me! ICE has another pump at UNION DEPOT. She says one like it flooded her crew.",
            "Bring Ellis's sketch. Find MINA in northwest ST. PAUL. She won't let that pump leave!",
        ],
    );
    put(
        room,
        "MnN2SouthStPaulEntry",
        vec![
            c("checkevent", &[RESCUED]),
            c("iffalse", &[DONE]),
            c("checkevent", &[NOTE]),
            c("iffalse", &[DONE]),
            c("checkevent", &[JO]),
            c("iffalse", &[DONE]),
            c("checkevent", &[MINA]),
            c("iftrue", &[DONE]),
            c("checkevent", &["EVENT_MN_COURIER_DEFEATED"]),
            c("iftrue", &[DONE]),
            c("sjump", &["MnN2SouthMinaTip"]),
        ],
    );
    let cue = rows(room, "MnN2SouthMinaTip")?;
    cue.splice(
        0..0,
        [
            c("appear", &[RUNNER]),
            c("applymovement", &[RUNNER, "MnN2SouthRunnerApproach"]),
        ],
    );
    let i = cue.len() - 1;
    cue.splice(
        i..i,
        [
            c("applymovement", &[RUNNER, "MnN2SouthRunnerLeave"]),
            c("disappear", &[RUNNER]),
        ],
    );
    put(
        room,
        "MnN2SouthRunnerHide",
        vec![c("disappear", &[RUNNER]), end()],
    );
    let entry = rows(room, "MnN2SouthStPaulEntry")?;
    for row in entry.iter_mut() {
        if *row == c("iftrue", &[DONE]) {
            *row = c("iftrue", &["MnN2SouthRunnerHide"])
        } else if *row == c("iffalse", &[DONE]) {
            *row = c("iffalse", &["MnN2SouthRunnerHide"])
        }
    }
    speaker(room, "MnN2SouthMinaTip", "MnN2SouthDepotRunner")?;
    // Route 4's two real seam lanes land at (0,48/49). The original
    // runner at (4,47) is visible there, but a clinic exit (13,42), Fair
    // Gate Five return (28/29,2), or Union Depot exit (8,8) is far outside
    // the native camera. Stage the same runner in a verified nearby lane
    // on those real authored arrivals, never on the player or a warp.
    let mut cases = vec![c("readvar", &["VAR_XCOORD"])];
    for (tag, xs, y, start, path, approach, leave) in [
        ("Clinic", &[13u16][..], 42u16, (11u16, 44u16),
            &[(11u16,44u16),(11,43),(11,42)][..], &["UP","UP"][..], &["DOWN","DOWN"][..]),
        ("Fair", &[28u16,29][..], 2u16, (28u16,5u16),
            &[(28u16,5u16),(28,4),(28,3)][..], &["UP","UP"][..], &["DOWN","DOWN"][..]),
        ("Depot", &[8u16][..], 8u16, (6u16,8u16),
            &[(6u16,8u16),(7,8)][..], &["RIGHT"][..], &["LEFT"][..]),
    ] {
        if !path.iter().all(|&(x,y)| staging_floor(data, room, x,y, &[])) {
            continue;
        }
        let test = format!("MnN2SouthRunner{tag}CheckY");
        let scene = format!("MnN2SouthRunner{tag}Scene");
        for x in xs { cases.push(c("ifequal", &[&x.to_string(), &test])); }
        put(room, &test, vec![
            c("readvar", &["VAR_YCOORD"]),
            c("ifequal", &[&y.to_string(), &scene]),
            c("sjump", &["MnN2SouthMinaTip"]),
        ]);
        let walk = format!("MnN2SouthRunner{tag}Approach");
        let back = format!("MnN2SouthRunner{tag}Leave");
        movement(room, &walk, approach);
        movement(room, &back, leave);
        let mut acted = vec![
            c("moveobject", &[RUNNER, &start.0.to_string(), &start.1.to_string()]),
            c("applymovement", &[RUNNER, &walk]),
            c("faceobject", &[RUNNER, "PLAYER"]),
            c("setlasttalked", &[RUNNER]),
        ];
        acted.extend(page("MnN2SouthMinaTipText"));
        // Same receipt at the same acknowledgement, no new gate or flag.
        acted.extend([
            c("setlasttalked", &["-1"]),
            c("setevent", &[MINA]),
            c("applymovement", &[RUNNER, &back]),
            c("disappear", &[RUNNER]),
            end(),
        ]);
        put(room, &scene, acted);
    }
    cases.push(c("sjump", &["MnN2SouthMinaTip"]));
    put(room,"MnN2SouthRunnerByArrival",cases);
    let last = rows(room,"MnN2SouthStPaulEntry")?.last_mut().context("runner entry dispatch")?;
    ensure!(*last == c("sjump", &["MnN2SouthMinaTip"]));
    *last = c("sjump", &["MnN2SouthRunnerByArrival"]);
    open_scene(data, room, "MnN2SouthStPaulEntry");
    Ok(())
}
fn town_winona(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    const AIDE: &str = "MnN2SouthWinonaAide";
    actor(room, AIDE, "SPRITE_TEACHER", (4, 18), "LEFT", None);
    text(
        room,
        "MnN2SouthWinonaAideText",
        &[
            "You brought Ivy's report? Hurry! The river dropped again. TAMARACK is waiting in the FIELD STATION, east of the MART on the south street.",
        ],
    );
    put(
        room,
        AIDE,
        vec![c("jumptextfaceplayer", &["MnN2SouthWinonaAideText"])],
    );
    put(
        room,
        "MnN2SouthWinonaEntry",
        vec![
            c("checkevent", &[IVY]),
            c("iffalse", &["MnN2SouthAideHide"]),
            c("checkevent", &[DEBRIEF]),
            c("iftrue", &["MnN2SouthAideHide"]),
            c("checkflag", &[CARE]),
            c("iftrue", &["MnN2SouthAideHide"]),
            c("sjump", &["MnN2SouthAideByArrival"]),
        ],
    );
    // The canonical west seam is deliberately close to the aide. A return
    // from another public door must not hear her from the west edge unseen.
    let mut landings = room.events.warps.iter()
        .filter(|w| w.target_map_constant == "MN_WINONA")
        .map(|w| (w.x,w.y)).collect::<std::collections::BTreeSet<_>>();
    for y in 0..room.attributes.height*2 {
        if staging_floor(data, room, 0, y, &[AIDE]) { landings.insert((0,y)); }
    }
    let mut cases: BTreeMap<u16,Vec<(u16,String)>> = BTreeMap::new();
    for (x,y) in landings {
        let mut walk = None;
        for (dx,dy,step) in [(1i32,0i32,"LEFT"),(0,1,"UP"),(-1,0,"RIGHT"),(0,-1,"DOWN")] {
            let at = |d:i32| -> Option<(u16,u16)> {
                Some((u16::try_from(i32::from(x)+dx*d).ok()?,u16::try_from(i32::from(y)+dy*d).ok()?))
            };
            for distance in [4,3,2] {
                if let (Some(start),Some(next))=(at(distance),at(distance-1))
                    && staging_floor(data,room,start.0,start.1,&[AIDE])
                    && staging_floor(data,room,next.0,next.1,&[AIDE])
                    && !room.events.coord_events.iter().any(|e| {
                        ((e.x,e.y)==start || (e.x,e.y)==next)
                            // Preserve the original west-road actor approach
                            // across the exact retained player-only relay.
                            && !(x==0 && (e.x,e.y)==(3,y)
                                && matches!((y,e.script_name.as_str()),
                                    (18,"MnWTrailWardenNorth")|(19,"MnWTrailWardenSouth")))
                    })
                { walk=Some((start,step));break; }
            }
            if walk.is_some(){break;}
        }
        let label=format!("MnN2SouthAideX{x}Y{y}");
        let mut stage=vec![c("disappear", &[AIDE])];
        if let Some(((sx,sy),step))=walk {
            let movement_label=format!("{label}Walk");
            movement(room,&movement_label,&[step]);
            stage.extend([c("moveobject", &[AIDE,&sx.to_string(),&sy.to_string()]), c("appear", &[AIDE]),
                c("applymovement", &[AIDE,&movement_label])]);
        } else {
            // A tight doorstep can support a stationary nearby cue, but a
            // debug/legacy coordinate must never make an invisible aide speak.
            let nearest=[(1i32,0i32),(0,1),(-1,0),(0,-1)].into_iter().find_map(|(dx,dy)| {
                let sx=u16::try_from(i32::from(x)+dx).ok()?;
                let sy=u16::try_from(i32::from(y)+dy).ok()?;
                (staging_floor(data,room,sx,sy,&[AIDE]) && !room.events.coord_events.iter().any(|e| (e.x,e.y)==(sx,sy))).then_some((sx,sy))
            });
            let Some((sx,sy))=nearest else{continue;};
            stage.extend([c("moveobject", &[AIDE,&sx.to_string(),&sy.to_string()]),c("appear", &[AIDE])]);
        }
        stage.push(c("sjump", &["MnN2SouthAideGuide"]));
        put(room,&label,stage);
        cases.entry(x).or_default().push((y,label));
    }
    let mut dispatch=vec![c("readvar", &["VAR_XCOORD"])];
    for (x,ys) in cases {
        let col=format!("MnN2SouthAideX{x}");
        dispatch.push(c("ifequal", &[&x.to_string(),&col]));
        let mut checks=vec![c("readvar", &["VAR_YCOORD"])];
        for (y,label) in ys { checks.push(c("ifequal", &[&y.to_string(),&label])); }
        checks.push(c("sjump", &["MnN2SouthAideHide"]));
        put(room,&col,checks);
    }
    dispatch.push(c("sjump", &["MnN2SouthAideHide"]));
    put(room,"MnN2SouthAideByArrival",dispatch);
    let mut guide=vec![c("faceobject", &[AIDE,"PLAYER"])];
    guide.extend(page("MnN2SouthWinonaAideText"));
    guide.extend([c("disappear", &[AIDE]), end()]);
    put(room, "MnN2SouthAideGuide", guide);
    put(
        room,
        "MnN2SouthAideHide",
        vec![c("disappear", &[AIDE]), end()],
    );
    speaker(room, "MnN2SouthAideGuide", "MnN2SouthWinonaAide")?;
    open_scene(data, room, "MnN2SouthWinonaEntry");
    Ok(())
}
fn route_one(data: &mut GameDataSet, room: &mut MapModule) -> Result<()> {
    text(
        room,
        "MnJosieTrailHelloText",
        &[
            "JOSIE: Hey! Look at this nest. The water's too low. Nelson's helping move it to the farm.",
        ],
    );
    text(
        room,
        "MnJosieTrailPlanText",
        &[
            "You're taking a chart to IVY? She's at the ROCHESTER POKEMON CENTER.",
            "Meet me inside NELSON FARM, north of the road! Beat any two ROUTE 1 trainers. Then battle me on the bluff west of the farm for your GYM VOUCHER.",
        ],
    );
    text(
        room,
        "MnJosieFarmAfterText",
        &[
            "You did it! That's your gym voucher. VAREL is in the ROCHESTER GYM. If IVY has a field report for you, take care of it first.",
        ],
    );
    put(
        room,
        "MnN2SouthJosieEntry",
        vec![
            c("checkevent", &["EVENT_MN_JOSIE_MET"]),
            c("iftrue", &[DONE]),
            c("checkevent", &["EVENT_MN_STARTER_RECEIVED"]),
            c("iffalse", &[DONE]),
            c("turnobject", &["MN_FRIEND_TRAIL", "RIGHT"]),
            c("opentext", &[]),
            c("writetext", &["MnJosieTrailHelloText"]),
            c("promptbutton", &[]),
            c("writetext", &["MnJosieTrailPlanText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("setevent", &["EVENT_MN_JOSIE_MET"]),
            end(),
        ],
    );
    speaker(room, "MnN2SouthJosieEntry", "MN_FRIEND_TRAIL")?;
    open_scene(data, room, "MnN2SouthJosieEntry");
    Ok(())
}
