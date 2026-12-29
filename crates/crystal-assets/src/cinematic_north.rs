use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use crystal_core::map::{MapScene, MapScriptSectionCommand};
use serde_json::Value;

use crate::runtime_script_authoring::{command as c, text};
use crate::minnesota_talk::street_homes::resident;
use crate::runtime_script_authoring::refresh_event_section;
use crate::{GameDataSet, MapModule};

const CRISIS: &str = "EVENT_MN_N2_BRAINERD_CRISIS";
const EXPEDITION: &str = "EVENT_MN_N2_NORTH_EXPEDITION";
const LEECH: &str = "EVENT_MN_N2_LEECH_HANDOFF";
const REQUEST: &str = "EVENT_MN_N2_ITASCA_REQUEST";
const WITNESS: &str = "EVENT_MN_N2_ITASCA_WITNESSED";
const CALL: &str = "EVENT_MN_N2_DULUTH_WITNESS_CALL";
const RAIL: &str = "EVENT_MN_N2_RAIL_WARNING";
const NELL: &str = "EVENT_MN_N2_NELL_WARNING";
const CREW: &str = "EVENT_MN_N2_MINE_CREW";
const RAPIDS: &str = "EVENT_MN_N2_RAPIDS_ARRIVAL";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
const READING: &str = "EVENT_MN_HEADWATERS_READING";
const PROOF: &str = "EVENT_MN_SURVEY_PROVEN";
const STOPPED: &str = "EVENT_MN_DRILL_STOPPED";
const METER: &str = "EVENT_MN_MINE_INSTRUMENT_RECOVERED";
const DEPOT: &str = "EVENT_MN_DEPOT_CLEARED";
const RELEASED: &str = "EVENT_MN_REED_WORKER_RELEASED";
const LAKE: &str = "ENGINE_MINERALBADGE";
const PINE: &str = "ENGINE_GLACIERBADGE";
const DONE: &str = "MnN2NorthEnd";

fn put(m: &mut MapModule, key: &str, rows: Vec<Value>) {
    m.scripts.insert(key.into(), Value::Array(rows));
}
fn guard(flag: &str, yes: bool, target: &str) -> [Value; 2] {
    [
        c(
            if flag.starts_with("ENGINE_") {
                "checkflag"
            } else {
                "checkevent"
            },
            &[flag],
        ),
        c(if yes { "iftrue" } else { "iffalse" }, &[target]),
    ]
}
fn say(m: &mut MapModule, label: &str, lines: &[&str]) -> Vec<Value> {
    text(m, label, lines);
    vec![
        c("opentext", &[]),
        c("writetext", &[label]),
        c("waitbutton", &[]),
        c("closetext", &[]),
    ]
}
fn legacy(m: &mut MapModule, label: &str, replacement: Vec<Value>) -> Result<()> {
    let original = m
        .scripts
        .get(label)
        .with_context(|| label.to_owned())?
        .clone();
    m.scripts.insert(format!("MnN2NorthOld{label}"), original);
    put(m, label, replacement);
    Ok(())
}
fn end() -> Value {
    c("end", &[])
}

// Determine actual clear stage tiles from the final materialized geometry.
// No placements are hardcoded against the pre-expansion city grid.
fn clear_tiles(d: &GameDataSet, m: &MapModule) -> Vec<(u16, u16)> {
    let w = m.attributes.width * 2;
    let h = m.attributes.height * 2;
    let Some(set) = d.tilesets.get(&m.attributes.tileset_name) else {
        return vec![];
    };
    let mut free = Vec::new();
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let Some(block) = m
                .blocks
                .get(usize::from(y / 2) * usize::from(m.attributes.width) + usize::from(x / 2))
            else {
                continue;
            };
            if !set
                .collision
                .get(&format!("{block:02x}"))
                .and_then(|q| q.get(usize::from(y % 2 * 2 + x % 2)))
                .is_some_and(|v| v == "FLOOR")
            {
                continue;
            }
            if m.objects
                .iter()
                .any(|o| o.x.abs_diff(x) <= o.move_range_x && o.y.abs_diff(y) <= o.move_range_y)
                || m.events.warps.iter().any(|o| o.x == x && o.y == y)
                || m.events.coord_events.iter().any(|o| o.x == x && o.y == y)
                || m.events.bg_events.iter().any(|o| o.x == x && o.y == y)
            {
                continue;
            }
            free.push((x, y));
        }
    }
    free
}

fn scene_section(d: &mut GameDataSet, m: &mut MapModule, label: &str) -> Result<()> {
    let scenes = m
        .map_script_section_commands
        .iter_mut()
        .filter(|v| v.command == "scene_script")
        .collect::<Vec<_>>();
    if scenes.is_empty() {
        let id = "SCENE_MN_N2_NORTH_ENTRY";
        d.story_event_script_constants
            .maps
            .entry(m.id.clone())
            .or_default()
            .insert(id.into(), 0);
        let at = m
            .map_script_section_commands
            .iter()
            .position(|v| v.command == "def_scene_scripts")
            .context("scene table")?
            + 1;
        m.map_script_section_commands.insert(
            at,
            MapScriptSectionCommand {
                command: "scene_script".into(),
                args: vec![label.into(), id.into()],
                command_index: at,
            },
        );
        m.scenes.scenes.push(MapScene {
            scene_id: id.into(),
            script_name: Some(label.into()),
        });
    } else {
        let mut wraps = Vec::new();
        for (i, v) in scenes.into_iter().enumerate() {
            let old = v.args[0].clone();
            let wrapper = format!("MnN2NorthEntry{i}");
            v.args[0] = wrapper.clone();
            if let Some(s) = m.scenes.scenes.iter_mut().find(|s| s.scene_id == v.args[1]) {
                s.script_name = Some(wrapper.clone());
            }
            wraps.push((wrapper, old));
        }
        for (wrapper, old) in wraps {
            put(m, &wrapper, vec![c("scall", &[label]), c("sjump", &[&old])]);
        }
    }
    for (i, v) in m.map_script_section_commands.iter_mut().enumerate() {
        v.command_index = i
    }
    Ok(())
}
fn hide_callback(m: &mut MapModule, actors: &[String]) -> Result<()> {
    let mut rows = actors
        .iter()
        .map(|a| c("disappear", &[a]))
        .collect::<Vec<_>>();
    rows.push(c("endcallback", &[]));
    put(m, "MnN2NorthHideCast", rows);
    let at = m
        .map_script_section_commands
        .iter()
        .position(|v| v.command == "def_callbacks")
        .context("callback table")?
        + 1;
    m.map_script_section_commands.insert(
        at,
        MapScriptSectionCommand {
            command: "callback".into(),
            args: vec!["MAPCALLBACK_OBJECTS".into(), "MnN2NorthHideCast".into()],
            command_index: at,
        },
    );
    for (i, v) in m.map_script_section_commands.iter_mut().enumerate() {
        v.command_index = i
    }
    Ok(())
}

// Arrival actors enter the player's local camera from certified walkable floor.
// 3x3 coordinate buckets make this work on foot, via Fly, and alternate entries.
fn stage(
    m: &mut MapModule,
    free: &[(u16, u16)],
    prefix: &str,
    actor: &str,
    body: &str,
    support: Option<&str>,
) -> Result<()> {
    let (w, h) = (m.attributes.width * 2, m.attributes.height * 2);
    let mut xs = vec![c("readvar", &["VAR_XCOORD"])];
    let mut count = 0;
    let floor: BTreeSet<_> = free.iter().copied().collect();
    for x in (0..w).step_by(3) {
        let col = format!("{prefix}X{x}");
        xs.push(c("ifless", &[&(x + 3).to_string(), &col]));

        for y in (0..h).step_by(3) {
            let center = (x + 1, y + 1);
            let inside = |(a, b): (u16, u16)| a >= x && a < x + 3 && b >= y && b < y + 3;
            let mut best = None;
            for a in center.0.saturating_sub(4)..=center.0.saturating_add(4) {
                for b in center.1.saturating_sub(3)..=center.1.saturating_add(3) {
                    if !floor.contains(&(a, b)) {
                        continue;
                    }
                    if inside((a, b)) || a.abs_diff(center.0) > 4 || b.abs_diff(center.1) > 3 {
                        continue;
                    }
                    for (dir, (dx, dy)) in [
                        ("LEFT", (-1, 0)),
                        ("RIGHT", (1, 0)),
                        ("UP", (0, -1)),
                        ("DOWN", (0, 1)),
                    ] {
                        let p = ((i32::from(a) + dx) as u16, (i32::from(b) + dy) as u16);
                        if inside(p)
                            || !floor.contains(&p)
                            || p.0.abs_diff(center.0) > 3
                            || p.1.abs_diff(center.1) > 2
                        {
                            continue;
                        }
                        let score = p.0.abs_diff(center.0) + p.1.abs_diff(center.1);
                        if best.as_ref().is_none_or(|(s, _, _, _)| score < *s) {
                            best = Some((score, a, b, dir))
                        }
                    }
                }
            }
            // A narrow path may allow only one actor tile; the keeper can
            // call from there rather than leave a legitimate entry silent.
            let Some((_, a, b, dir)) = best.or_else(|| {
                free.iter()
                    .copied()
                    .filter(|&(a, b)| {
                        !inside((a, b)) && a.abs_diff(center.0) <= 3 && b.abs_diff(center.1) <= 2
                    })
                    .min_by_key(|&(a, b)| a.abs_diff(center.0) + b.abs_diff(center.1))
                    .map(|(a, b)| (a.abs_diff(center.0) + b.abs_diff(center.1), a, b, "STILL"))
            }) else {
                continue;
            };
            let cell = format!("{col}Y{y}");
            let movement = format!("{cell}Walk");

            put(
                m,
                &movement,
                if dir == "STILL" {
                    vec![c("step_end", &[])]
                } else {
                    vec![c("step", &[dir]), c("step_end", &[])]
                },
            );
            let mut rows = vec![
                c("disappear", &[actor]),
                c("moveobject", &[actor, &a.to_string(), &b.to_string()]),
                c("appear", &[actor]),
                if dir == "STILL" {
                    c("pause", &["8"])
                } else {
                    c("applymovement", &[actor, &movement])
                },
                c("faceobject", &[actor, "PLAYER"]),
                c("showemote", &["EMOTE_SHOCK", actor, "15"]),
                c("setlasttalked", &[actor]),
            ];
            let mut staged_body = body.to_owned();
            if let Some(other) = support {
                let endpoint = match dir {
                    "LEFT" => (a - 1, b),
                    "RIGHT" => (a + 1, b),
                    "UP" => (a, b - 1),
                    "DOWN" => (a, b + 1),
                    _ => (a, b),
                };
                if let Some(&(xx, yy)) = free
                    .iter()
                    .filter(|&&(xx, yy)| {
                        !inside((xx, yy))
                            && (xx, yy) != (a, b)
                            && (xx, yy) != endpoint
                            && xx.abs_diff(center.0) <= 3
                            && yy.abs_diff(center.1) <= 2
                    })
                    .min_by_key(|&&(xx, yy)| xx.abs_diff(endpoint.0) + yy.abs_diff(endpoint.1))
                {
                    rows.extend([
                        c("disappear", &[other]),
                        c("moveobject", &[other, &xx.to_string(), &yy.to_string()]),
                        c("appear", &[other]),
                        c("faceobject", &[other, "PLAYER"]),
                    ]);
                    // The reply is only performed when both actors actually
                    // fit the local stage. Narrow lanes retain Mina's original
                    // testimony and signature, not an offscreen speaker.
                    if m.id == "MnBemidji" && other == "MnN2NorthActorOrlis" {
                        staged_body = format!("{body}Orlis");
                    }
                    // Sivren gets a real reply only in cells where both
                    // actors are safely staged, and only in the reviewed
                    // pier edition with the original Surf donor at (49,20).
                    if m.id == "MnBrainerd" && other == "MnN2NorthActorSivren"
                        && m.objects.iter().any(|o| o.script == "MN_BRAINERD_RANGER"
                            && (o.x, o.y) == (49, 20))
                    {
                        staged_body = format!("{body}Sivren");
                    }
                }
            }
            if m.id == "MnLakeItasca" && actor == "MN_ITASCA_OBSERVER" {
                // The real keeper is temporarily staging the same reading
                // at the gate. Let her walk away on the exact reverse of
                // her clear approach before restoring her distant post.
                rows.push(c("scall", &[&staged_body]));
                if dir != "STILL" {
                    let away = format!("{cell}Return");
                    let reverse = match dir {
                        "LEFT" => "RIGHT", "RIGHT" => "LEFT",
                        "UP" => "DOWN", "DOWN" => "UP", _ => unreachable!(),
                    };
                    put(m,&away,vec![c("step", &[reverse]),c("step_end", &[])]);
                    rows.push(c("applymovement", &[actor,&away]));
                }
                rows.extend([c("disappear", &[actor]),c("moveobject", &[actor,"15","33"]),
                    c("appear", &[actor]),c("turnobject", &[actor,"RIGHT"]),end()]);
            } else {
                rows.push(c("sjump", &[&staged_body]));
            }
            put(m, &cell, rows);
            count += 1;
        }
        // Gaps in the bucket table may never fall through into another row.
        // Every missing bucket must explicitly return without earning a flag.
        let mut exact = vec![c("readvar", &["VAR_YCOORD"])];
        for y in (0..h).step_by(3) {
            let cell = format!("{col}Y{y}");
            exact.push(c(
                "ifless",
                &[
                    &(y + 3).to_string(),
                    if m.scripts.contains_key(&cell) {
                        &cell
                    } else {
                        DONE
                    },
                ],
            ));
        }
        exact.push(c("sjump", &[DONE]));
        put(m, &col, exact);
    }
    ensure!(count > 0, "no clear stage in {}", m.id);
    xs.push(c("sjump", &[DONE]));
    put(m, prefix, xs);
    Ok(())
}

fn cast(
    m: &mut MapModule,
    free: &[(u16, u16)],
    id: &str,
    sprite: &str,
    actors: &mut Vec<String>,
) -> Result<()> {
    let (x, y) = *free
        .iter()
        .find(|&&(x, y)| !m.objects.iter().any(|o| o.x == x && o.y == y))
        .context("safe concealed actor anchor")?;
    ensure!(m.objects.len() < 255, "cast exceeds map capacity {}", m.id);
    let (obj, _) = resident(id, sprite, (x, y), "DOWN");
    m.objects.push(obj);
    put(m, id, vec![end()]);
    actors.push(id.into());
    Ok(())
}

// Each scene receives an independently saved receipt. The gameplay reward
// flags are changed on the witnessed handoff, not from visiting a map.
fn beat(
    m: &mut MapModule,
    free: &[(u16, u16)],
    name: &str,
    actor: &str,
    guards: &[(&str, bool)],
    lines: &[&str],
    set: &[&str],
    next: Option<&str>,
) -> Result<()> {
    let body = format!("{name}Body");
    let stage_id = format!("{name}Stage");
    let mut start = Vec::new();
    for &(flag, yes) in guards {
        // Guards describe required state; skip the scene when that state is absent.
        start.extend(guard(flag, !yes, DONE));
    }
    start.push(c("sjump", &[&stage_id]));
    put(m, name, start);
    let support = match (m.id.as_str(), name) {
        ("MnStCloud", _) => Some("MnN2NorthActorReed"),
        ("MnBrainerd", "MnN2NorthCrisis") => Some("MnN2NorthActorJosie"),
        ("MnBrainerd", "MnN2NorthExpedition") => Some("MnN2NorthActorSivren"),
        ("MnLeechLake", _) => Some("MnN2NorthActorLoobit"),
        ("MnBemidji", "MnN2NorthSigned") => Some("MnN2NorthActorOrlis"),
        _ => None,
    };
    stage(m, free, &stage_id, actor, &body, support)?;
    let mut rows = say(m, &format!("{name}Text"), lines);
    if let Some(other) = support {
        rows.push(c("disappear", &[other]));
    }
    if next != Some("MnSurveyWitnesses") && next != Some("MnN2NorthCloudRestore")
        && !(m.id == "MnLakeItasca" && actor == "MN_ITASCA_OBSERVER")
    {
        rows.push(c("disappear", &[actor]));
    }
    for f in set {
        rows.push(c("setevent", &[f]));
    }
    if next == Some("MnN2NorthCloudRestore") {
        rows.extend([
            c("scall", &["MnSurveySeraSigns"]),
            c("disappear", &[actor]),
            c("sjump", &["MnN2NorthCloudRestore"]),
        ]);
        put(m, &body, rows);
        return Ok(());
    }
    if next == Some("MnSurveyWitnesses") {
        // The preserved witness program ends through a native jumptext branch,
        // not a normal returning subroutine. Never leave a caller holding a
        // map-local actor mutation after the player regains movement.
        let witness = m.scripts["MnSurveyWitnesses"]
            .as_array()
            .context("installed witness checks")?
            .clone();
        let flow = format!("{name}WitnessFlow");
        let mut checks = Vec::new();
        for (index, command) in witness.into_iter().enumerate() {
            if command["command"] == "iffalse" {
                let target = command["args"][0]
                    .as_str()
                    .context("missing witness branch")?;
                let cleanup = format!("{flow}Missing{index}");
                put(
                    m,
                    &cleanup,
                    vec![c("disappear", &[actor]), c("sjump", &[target])],
                );
                checks.push(c("iffalse", &[&cleanup]));
            } else {
                if command["command"] == "sjump" {
                    checks.push(c("disappear", &[actor]));
                }
                checks.push(command);
            }
        }
        put(m, &flow, checks);
        // Keep the old caller's resume index as a harmless END for a local
        // candidate save from the prior implementation. No flag IDs changed.
        rows.extend([c("sjump", &[&flow]), end()]);
        if m.id == "MnBemidji" && support == Some("MnN2NorthActorOrlis") {
            // Mina's comparison has not yet awarded a signature. Orlis
            // explains why the player needs him, not another unexplained
            // badge gate. All missing-witness branches and report timing
            // remain exactly in the existing WitnessFlow.
            let orlis = "MnN2NorthActorOrlis";
            let mut acted = rows.clone();
            let mut reply = vec![
                c("faceobject", &[actor, orlis]),
                c("faceobject", &[orlis, actor]),
                c("setlasttalked", &[orlis]),
            ];
            reply.extend(say(m, "MnN2NorthOrlisPermitText", &[
                "ORLIS: The foreman won't let a trainer into the ROUTE 9 mine without my PINE BADGE.",
                "Get MINA's report signed. I'll meet you at my GYM. Then we'll have proof AND a way in!",
            ]));
            reply.push(c("turnobject", &[orlis, "UP"]));
            reply.push(c("setlasttalked", &[actor]));
            acted.splice(4..4, reply);
            put(m, &format!("{body}Orlis"), acted);
        }
        put(m, &body, rows);
        return Ok(());
    }
    rows.push(if let Some(n) = next {
        c("sjump", &[n])
    } else {
        end()
    });
    if m.id == "MnBrainerd" && support == Some("MnN2NorthActorSivren")
        && m.objects.iter().any(|o| o.script == "MN_BRAINERD_RANGER"
            && (o.x, o.y) == (49, 20))
    {
        // The normal body dismisses the nearby cameo, so an instruction
        // to "talk to me here" leaves a player facing an empty tile.
        // Let Sivren answer and turn toward the ranger while both are
        // actually on camera. The original native donor stays on the pier.
        let sivren = "MnN2NorthActorSivren";
        let at = rows.iter().position(|v| *v == c("disappear", &[sivren]))
            .context("Brainerd leader stage dismissal")?;
        let mut acted = rows.clone();
        let mut reply = vec![
            c("faceobject", &[actor, sivren]),
            c("faceobject", &[sivren, actor]),
            c("showemote", &[ "EMOTE_HAPPY", sivren, "12"]),
            c("faceobject", &[sivren, "PLAYER"]),
            c("setlasttalked", &[sivren]),
        ];
        reply.extend(say(m, "MnN2NorthSivrenShoreText", &[
            "SIVREN: I'll check the northern landing. Meet our ranger at the east pier, just north of the OUTFITTER. He has HM SURF for you.",
            "Then follow ROUTE 7 north to LEECH LAKE. I'll warn ELLE to meet you on the shore as you enter.",
        ]));
        reply.push(c("setlasttalked", &[actor]));
        acted.splice(at..at, reply);
        put(m, &format!("{body}Sivren"), acted);
    }
    put(m, &body, rows);
    Ok(())
}
impl GameDataSet {
    pub fn materialize_cinematic_north(
        &mut self,
        _files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        if self
            .story_event_script_constants
            .global
            .contains_key(CRISIS)
        {
            return Ok(());
        }
        let k = &mut self.story_event_script_constants;
        let last = k
            .global
            .iter()
            .chain(k.maps.values().flatten())
            .filter(|(n, _)| n.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .context("story event allocation")?;
        for (i, f) in [
            CRISIS, EXPEDITION, LEECH, REQUEST, WITNESS, CALL, RAIL, NELL, CREW, RAPIDS,
        ]
        .into_iter()
        .enumerate()
        {
            ensure!(
                k.global.insert(f.into(), last + i as i64 + 1).is_none(),
                "duplicate {f}"
            );
        }
        for id in [
            "MnStCloud",
            "MnBrainerd",
            "MnLeechLake",
            "MnBemidji",
            "MnLakeItasca",
            "MnBemidjiGym",
            "MnR09C00R01",
            "MnR09C00R00",
            "MnR09C01R00",
            "MnR09Cave1F",
            "MnIronDrillApproach",
            "MnIronDrillCore",
            "MnGrandRapids",
            "MnGrandRapidsSurveyDepot",
        ] {
            let mut m = self
                .maps
                .get(id)
                .with_context(|| format!("missing north scene map {id}"))?
                .clone();
            let free = clear_tiles(self, &m);
            let mut actors = Vec::new();
            put(&mut m, DONE, vec![end()]);
            let arrival = "MnN2NorthArrival";
            let mut install_arrival = true;
            match id {
                "MnStCloud" => {
                    let a = "MnN2NorthSera";
                    cast(&mut m, &free, a, "SPRITE_POKEFAN_F", &mut actors)?;
                    cast(
                        &mut m,
                        &free,
                        "MnN2NorthActorReed",
                        "SPRITE_MN_RIVAL_REED",
                        &mut actors,
                    )?;
                    beat(
                        &mut m,
                        &free,
                        arrival,
                        a,
                        &[
                            ("EVENT_MN_REED_STPAUL_DEFEATED", true),
                            (RELEASED, false),
                            (STOPPED, false),
                            ("EVENT_MN_SURVEY_RESTORED", false),
                        ],
                        &[
                            "SERA: Reed, stop! You saw what happened at the relay.",
                            "I heard ICE on the station radio. They're sending a drill north, along the rail line. They aren't repairing those pumps.",
                            "I warned BRAINERD. The ranger needs someone with the WIND BADGE.",
                            "If you haven't got it, visit SAVEN at the southwest ST CLOUD GYM. He gives HM FLY to his winners. We may need you to fly back fast.",
                            "Then take ROUTE 6 north to BRAINERD. Find the ranger at the lake!",
                        ],
                        &[RELEASED, "EVENT_MN_SERA_RADIO_SENT"],
                        Some("MnN2NorthCloudRestore"),
                    )?;
                    // The original captive and Reed must not remain on the road after release.
                    put(
                        &mut m,
                        "MnN2NorthCloudRestore",
                        vec![
                            c("disappear", &["MN_ARC_SC_REED"]),
                            c("disappear", &["MN_ARC_SC_SERA"]),
                            c("moveobject", &["MN_ARC_SC_SERA", "38", "6"]),
                            c("appear", &["MN_ARC_SC_SERA"]),
                            end(),
                        ],
                    );
                    let mut rows = m
                        .scripts
                        .get("MnArcSCScene")
                        .and_then(Value::as_array)
                        .context("St Cloud rescue")?
                        .clone();
                    // Retain the authored Reed confrontation as a retry if the entry has no clear stage.
                    if let Some(i) = rows.iter().position(|r| r["command"] == "yesorno") {
                        rows.splice(i..i + 2, [c("promptbutton", &[])]);
                    }
                    put(&mut m, "MnArcSCScene", rows);
                }
                "MnBrainerd" => {
                    let a = "MnN2NorthRanger";
                    text(
                        &mut m,
                        "MnBrainerdRangerBeforeText",
                        &[
                            "RANGER: I logged the lake drop. Beat Sivren first, then come back to me for SURF.",
                        ],
                    );
                    cast(&mut m, &free, a, "SPRITE_OFFICER", &mut actors)?;
                    cast(
                        &mut m,
                        &free,
                        "MnN2NorthActorJosie",
                        "SPRITE_MN_TRAIL_PHOTOGRAPHER",
                        &mut actors,
                    )?;
                    cast(
                        &mut m,
                        &free,
                        "MnN2NorthActorSivren",
                        "SPRITE_MN_LEADER_SIVREN",
                        &mut actors,
                    )?;
                    beat(
                        &mut m,
                        &free,
                        "MnN2NorthCrisis",
                        a,
                        &[
                            ("ENGINE_STORMBADGE", true),
                            (CRISIS, false),
                            (LAKE, false),
                            (REPORT, false),
                        ],
                        &[
                            "RANGER: Help! Last night our boat floated here. This morning the dock is above its mast!",
                            "Fish are trapped in the shallows. The pump crew told us this was planned maintenance. They left no warning.",
                            "I've logged the date. Beat Sivren, then find me at the east pier, just north of the OUTFITTER.",
                        ],
                        &[CRISIS, "EVENT_MN_BRAINERD_REPORT"],
                        None,
                    )?;
                    beat(
                        &mut m,
                        &free,
                        "MnN2NorthExpedition",
                        a,
                        &[
                            (LAKE, true),
                            (EXPEDITION, false),
                            (PINE, false),
                            (REPORT, false),
                        ],
                        &[
                            "RANGER: You beat Sivren! The same thing happened at Leech Lake.",
                            "Sivren is heading north. ELLE will meet you at the shore as you enter LEECH LAKE. She saw the survey boat.",
                            "Find me at the east pier, just north of the OUTFITTER, for HM SURF. Then take ROUTE 7 north to LEECH LAKE.",
                        ],
                        &[EXPEDITION, "EVENT_MN_BRAINERD_REPORT"],
                        None,
                    )?;
                    put(
                        &mut m,
                        arrival,
                        vec![
                            c("checkflag", &[LAKE]),
                            c("iftrue", &["MnN2NorthExpedition"]),
                            c("sjump", &["MnN2NorthCrisis"]),
                        ],
                    );
                }
                "MnLeechLake" => {
                    let a = "MnN2NorthElle";
                    cast(&mut m, &free, a, "SPRITE_LASS", &mut actors)?;
                    cast(
                        &mut m,
                        &free,
                        "MnN2NorthActorLoobit",
                        "SPRITE_LOOBIT",
                        &mut actors,
                    )?;
                    beat(
                        &mut m,
                        &free,
                        arrival,
                        a,
                        &[(LAKE, true), (LEECH, false), (REPORT, false), (PINE, false)],
                        &[
                            "ELLE: That LOOBIT used to nest beside the water. It hurt its wing trying to reach a shrinking pool!",
                            "I saw an ICE truck pass at dawn, then heard a pump start. I wrote down the time for Mina.",
                            "Josie went after it. Take the road out of the north end of LEECH LAKE to ROUTE 8. Officer MINA will meet you as you enter BEMIDJI. Tell her I heard the pump at dawn!",
                        ],
                        &[LEECH],
                        None,
                    )?;
                }
                "MnBemidji" => {
                    let a = "MnN2NorthMina";
                    cast(&mut m, &free, a, "SPRITE_OFFICER", &mut actors)?;
                    cast(
                        &mut m,
                        &free,
                        "MnN2NorthActorOrlis",
                        "SPRITE_MN_LEADER_ORLIS",
                        &mut actors,
                    )?;
                    beat(
                        &mut m,
                        &free,
                        "MnN2NorthRequest",
                        a,
                        &[
                            (LAKE, true),
                            (REQUEST, false),
                            (REPORT, false),
                            (STOPPED, false),
                            (METER, false),
                            (DEPOT, false),
                            ("EVENT_MN_SURVEY_RESTORED", false),
                        ],
                        &[
                            "MINA: Brainerd's lake reading and Elle's pump report don't match ICE's timeline.",
                            "One witness could settle it. The keeper at ITASCA logs the river at dawn.",
                            "Take the WEST road out of BEMIDJI. Follow ROUTE 14 west to the ITASCA GATEHOUSE. I'll send word to the keeper.",
                            "Go through the gatehouse. She'll meet you at the park gate. Bring her river log back to me.",
                        ],
                        &[REQUEST],
                        None,
                    )?;
                    beat(
                        &mut m,
                        &free,
                        "MnN2NorthSigned",
                        a,
                        &[
                            (WITNESS, true),
                            (REPORT, false),
                            (STOPPED, false),
                            (METER, false),
                            (DEPOT, false),
                            ("EVENT_MN_SURVEY_RESTORED", false),
                        ],
                        &[
                            "MINA: The keeper saw the water fall at dawn. ICE claims its survey began at noon. Elle heard a pump at dawn too. ICE hid the real start time!",
                            "Once the witnesses agree, I can sign. Then see ORLIS at BEMIDJI GYM for a permit to enter the mine.",
                        ],
                        &[PROOF],
                        Some("MnSurveyWitnesses"),
                    )?;
                    put(
                        &mut m,
                        arrival,
                        vec![
                            c("checkevent", &[REPORT]),
                            c("iftrue", &[DONE]),
                            c("checkevent", &[WITNESS]),
                            c("iftrue", &["MnN2NorthSigned"]),
                            c("sjump", &["MnN2NorthRequest"]),
                        ],
                    );
                    let mut officer = vec![c("faceplayer", &[])];
                    officer.extend(guard(REPORT, true, "MnBemidjiReportAfter"));
                    officer.extend(guard(PROOF, true, "MnSurveyWitnesses"));
                    officer.extend(guard(WITNESS, true, "MnN2NorthOfficerProof"));
                    officer.extend(guard(LAKE, false, "MnBemidjiNeedReading"));
                    officer.push(c("setevent", &[REQUEST]));
                    officer.push(c("jumptext", &["MnN2NorthRequestText"]));
                    legacy(&mut m, "MN_BEMIDJI_OFFICER", officer)?;
                    let mut proof = say(
                        &mut m,
                        "MnN2NorthOfficerProofText",
                        &[
                            "The keeper confirms it. ICE lied about the dates!",
                            "I'll check the other witnesses and sign the report.",
                        ],
                    );
                    proof.extend([c("setevent", &[PROOF]), c("sjump", &["MnSurveyWitnesses"])]);
                    put(&mut m, "MnN2NorthOfficerProof", proof);
                }
                "MnLakeItasca" => {
                    // Retain the prior concealed object slot for loading
                    // older idle checkpoints, but use the actual observer
                    // for this cameo: one keeper, not two interchangeable
                    // teachers on opposite ends of the same park.
                    let old = "MnN2NorthKeeper";
                    cast(&mut m, &free, old, "SPRITE_TEACHER", &mut actors)?;
                    let native=m.objects.iter().any(|o|o.object_identifier.as_deref()==Some("MN_ITASCA_OBSERVER")
                        && o.sprite=="SPRITE_TEACHER" && (o.x,o.y)==(15,33)
                        && o.spritemovedata=="SPRITEMOVEDATA_STANDING_RIGHT" && o.event_flag=="-1");
                    let a=if native {"MN_ITASCA_OBSERVER"} else {old};
                    beat(
                        &mut m,
                        &free,
                        arrival,
                        a,
                        &[
                            (REQUEST, true),
                            (WITNESS, false),
                            (REPORT, false),
                            (STOPPED, false),
                            (METER, false),
                            (DEPOT, false),
                            ("EVENT_MN_SURVEY_RESTORED", false),
                        ],
                        &[
                            "KEEPER: MINA sent you? I've brought my river log to the gate.",
                            "Here, I marked both times. The river fell before dawn. ICE's survey began at noon!",
                            "Take this dated reading back through this gate to MINA in BEMIDJI on ROUTE 14. She must sign it!",
                        ],
                        &[READING, WITNESS],
                        None,
                    )?;
                    let mut rows = Vec::new();
                    rows.extend(guard(REQUEST, false, "MnN2NorthOldMN_ITASCA_OBSERVER"));
                    rows.extend(guard(REPORT, true, "MnN2NorthOldMN_ITASCA_OBSERVER"));
                    rows.extend(guard(WITNESS, true, "MnN2NorthOldMN_ITASCA_OBSERVER"));
                    rows.extend(say(
                        &mut m,
                        "MnN2NorthKeeperDirect",
                        &[
                            "I watched the river fall before dawn. ICE's survey began at noon.",
                            "Bring my reading back to Mina in Bemidji.",
                        ],
                    ));
                    rows.extend([c("setevent", &[READING]), c("setevent", &[WITNESS]), end()]);
                    legacy(&mut m, "MN_ITASCA_OBSERVER", rows)?;
                }
                "MnBemidjiGym" => {
                    install_arrival = false;
                    // Keep the trainer battle on its original label so the
                    // native trainer card and Guide team lookup stay intact.
                    // The callable guard returns its actual flag result.
                    let mut rows = m
                        .scripts
                        .get("MnBemidjiGymLeader")
                        .and_then(Value::as_array)
                        .context("Pine leader script")?
                        .clone();
                    let i = rows
                        .iter()
                        .position(|v| *v == c("checkflag", &[LAKE]))
                        .context("Pine prior badge")?;
                    ensure!(
                        rows.get(i + 1).is_some_and(|v| v["command"] == "iffalse"),
                        "Pine prior badge branch"
                    );
                    rows.splice(
                        i + 2..i + 2,
                        [
                            c("scall", &["MnN2NorthLeaderProof"]),
                            c("iffalse", &["MnN2NorthNeedSignatureNotice"]),
                        ],
                    );
                    // This is the exact first native victory transfer. The
                    // earlier Mina/Orlis promise is paid off here before the
                    // optional TM check, which may fail on an older full bag.
                    let at=rows.iter().position(|v|*v==c("sjump", &["MnBemidjiGymLeaderReward"]))
                        .context("Pine first victory handoff")?;
                    ensure!(rows[..at].contains(&c("setflag", &[PINE]))
                        && rows[..at].contains(&c("setevent", &["EVENT_MN_GYM_7_DEFEATED"])));
                    rows.insert(at,c("scall", &["MnN2NorthOrlisMineMission"]));
                    put(&mut m, "MnBemidjiGymLeader", rows);
                    const ORLIS:&str="MnBemidjiGymLeader";
                    let mut cue=vec![c("setlasttalked", &[ORLIS])];
                    cue.extend(say(&mut m,"MnN2NorthOrlisMinePermitText",&[
                        "ORLIS: You earned the PINE BADGE! Mina's signed report gives you the proof. Now you have permission to enter the mine.",
                        "Sera needs us to find Finn. Take the EAST exit out of BEMIDJI onto ROUTE 9.",
                        "Cross the TIMBER CREEK bridge. The SURVEY MINE sign marks the cliff just beyond it.",
                        "Listen to the railway keeper on the road. Find Nell inside the mine!",
                    ]));
                    cue.extend([c("setlasttalked", &["-1"]),end()]);
                    put(&mut m,"MnN2NorthOrlisMineCue",cue);
                    let mut handoff=vec![c("checkevent", &[STOPPED]),c("iftrue", &[DONE]),
                        c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),c("iftrue", &[DONE]),
                        c("sjump", &["MnN2NorthOrlisMineCue"])];
                    // The existing upper court has twelve-to-fourteen clear
                    // floor. Stage only the authentic below-leader contact.
                    if m.objects.iter().any(|o|o.object_identifier.as_deref()==Some(ORLIS)&&o.script==ORLIS&&(o.x,o.y)==(12,3))
                        && [(13,3),(13,4)].into_iter().all(|p|free.contains(&p))
                    {
                        put(&mut m,"MnN2NorthOrlisMineIn",vec![c("step", &["RIGHT"]),c("step", &["DOWN"]),c("step_end", &[])]);
                        put(&mut m,"MnN2NorthOrlisMineOut",vec![c("step", &["UP"]),c("step", &["LEFT"]),c("step_end", &[])]);
                        put(&mut m,"MnN2NorthOrlisMineAct",vec![c("applymovement", &[ORLIS,"MnN2NorthOrlisMineIn"]),
                            c("faceobject", &[ORLIS,"PLAYER"]),c("showemote", &["EMOTE_HAPPY",ORLIS,"12"]),
                            c("scall", &["MnN2NorthOrlisMineCue"]),c("applymovement", &[ORLIS,"MnN2NorthOrlisMineOut"]),
                            c("turnobject", &[ORLIS,"DOWN"]),end()]);
                        *handoff.last_mut().context("local Pine branch")?=c("sjump", &["MnN2NorthOrlisMineLocal"]);
                        put(&mut m,"MnN2NorthOrlisMineLocal",vec![c("readvar", &["VAR_XCOORD"]),
                            c("ifnotequal", &["12","MnN2NorthOrlisMineCue"]),c("readvar", &["VAR_YCOORD"]),
                            c("ifnotequal", &["4","MnN2NorthOrlisMineCue"]),c("sjump", &["MnN2NorthOrlisMineAct"])]);
                    }
                    put(&mut m,"MnN2NorthOrlisMineMission",handoff);
                    text(&mut m,"MnBemidjiGymLeaderGiftText",&[
                        "ORLIS: Take this TM for GIGA DRAIN, too. It will help a partner keep going in the mine.",
                        "Show your PINE BADGE to the pier fisher for HM WHIRLPOOL.",
                    ]);
                    put(
                        &mut m,
                        "MnN2NorthLeaderProof",
                        vec![
                            c("checkflag", &[PINE]),
                            c("iftrue", &[DONE]),
                            c("checkevent", &[REPORT]),
                            end(),
                        ],
                    );
                    put(
                        &mut m,
                        "MnN2NorthNeedSignatureNotice",
                        vec![c("jumptext", &["MnN2NorthNeedSignature"])],
                    );
                    text(
                        &mut m,
                        "MnN2NorthNeedSignature",
                        &[
                            "ORLIS: Mina needs the keeper's statement first.",
                            "Take ROUTE 14 west through the ITASCA GATEHOUSE. The keeper will meet you at the park gate. Bring her log back to Mina.",
                        ],
                    );
                }
                "MnR09C00R01" | "MnR09C00R00" | "MnR09C01R00" => {
                    let a = "MnN2NorthRailKeeper";
                    cast(&mut m, &free, a, "SPRITE_OFFICER", &mut actors)?;
                    beat(
                        &mut m,
                        &free,
                        arrival,
                        a,
                        &[
                            (PINE, true),
                            (REPORT, true),
                            (RAIL, false),
                            (STOPPED, false),
                            (METER, false),
                            (DEPOT, false),
                        ],
                        &[
                            "KEEPER: ICE's drill is shaking our tracks. No trains can pass!",
                            "The mine is west of the tracks, just east of the TIMBER CREEK bridge.",
                            "Look for SURVEY MINE at the north cliff by the trail. Nell is inside!",
                        ],
                        &[RAIL],
                        None,
                    )?;
                }
                "MnR09Cave1F" => {
                    let a = "MnN2NorthNell";
                    cast(&mut m, &free, a, "SPRITE_POKEFAN_F", &mut actors)?;
                    beat(
                        &mut m,
                        &free,
                        arrival,
                        a,
                        &[
                            (PINE, true),
                            (REPORT, true),
                            (NELL, false),
                            (STOPPED, false),
                            (METER, false),
                            (DEPOT, false),
                        ],
                        &[
                            "NELL: My crew is trapped below! The drill gauge spiked, but the foreman won't stop the tests.",
                            "Beat the foreman and take the stairs to the drill. We have to shut it down before another test.",
                            "Please bring Finn back alive!",
                        ],
                        &[NELL],
                        None,
                    )?;
                }
                "MnIronDrillApproach" => {
                    let a = "MnN2NorthWorker";
                    cast(&mut m, &free, a, "SPRITE_SCIENTIST", &mut actors)?;
                    beat(
                        &mut m,
                        &free,
                        arrival,
                        a,
                        &[
                            ("EVENT_MN_DEPOT_FOREMAN_DEFEATED", true),
                            (CREW, false),
                            (STOPPED, false),
                        ],
                        &[
                            "WORKER: Stop the feed before touching the motor.",
                            "Close the haulage and ventilation valves. Either order.",
                            "Then open the sump gate and isolate the feed at the pump gallery.",
                            "Reed is at the core. Finn is trapped behind him!",
                        ],
                        &[CREW],
                        None,
                    )?;
                }
                "MnIronDrillCore" => {
                    install_arrival = false;
                    // The native battle win already says Reed steps away.
                    // Make that consequential beat actually happen in the
                    // local chamber; no forced movement of the player and no
                    // persisted source rewrite affecting postgame Reed.
                    const REED:&str="MN_NDRILL_REED";
                    if m.objects.iter().any(|o|o.object_identifier.as_deref()==Some(REED)&&o.script==REED&&(o.x,o.y)==(10,10))
                        && [(9,10),(11,10)].into_iter().all(|p|free.contains(&p))
                    {
                        let mut battle=m.scripts.get(REED).and_then(Value::as_array).context("native mine rival")?.clone();
                        let at=battle.iter().position(|v|*v==c("sjump", &["MnNDrillReedAfter"]))
                            .context("genuine mine rival victory")?;
                        ensure!(battle[..at].contains(&c("setevent", &["EVENT_MN_REED_MINE_DEFEATED"])));
                        battle.insert(at,c("scall", &["MnN2NorthReedYield"]));put(&mut m,REED,battle);
                        put(&mut m,"MnN2NorthReedSideRight",vec![c("step", &["RIGHT"]),c("step_end", &[])]);
                        put(&mut m,"MnN2NorthReedSideLeft",vec![c("step", &["LEFT"]),c("step_end", &[])]);
                        put(&mut m,"MnN2NorthReedYield",vec![
                            c("readvar", &["VAR_XCOORD"]),c("ifequal", &["11","MnN2NorthReedYieldLeft"]),
                            c("applymovement", &[REED,"MnN2NorthReedSideRight"]),c("faceobject", &[REED,"PLAYER"]),end(),
                        ]);
                        put(&mut m,"MnN2NorthReedYieldLeft",vec![c("applymovement", &[REED,"MnN2NorthReedSideLeft"]),
                            c("faceobject", &[REED,"PLAYER"]),end()]);
                    }
                    for label in ["MnNDrillStop", "MN_NDRILL_FINN"] {
                        let mut rows = m
                            .scripts
                            .get(label)
                            .and_then(Value::as_array)
                            .context(label)?
                            .clone();
                        if let Some(i) = rows.iter().position(|r| r["command"] == "yesorno") {
                            rows.splice(i..i + 2, [c("promptbutton", &[])]);
                        }
                        if label == "MnNDrillStop" {
                            rows.retain(|r| *r != c("scall", &["MnFindFinn"]));
                        }
                        put(&mut m, label, rows);
                    }
                    text(
                        &mut m,
                        "MnNDrillCrewReadyText",
                        &[
                            "FINN: This meter logged both pump starts. I kept it dry.",
                            "I need both hands to help my crew. Here, take it.",
                        ],
                    );
                    text(
                        &mut m,
                        "MnNDrillMeterQuestText",
                        &[
                            "FINN: Thanks! Take my meter. It logged both pump starts. HALE sent Reed after it.",
                            "Get it to the depot before ICE can bury the proof.",
                            "Back on ROUTE 9, take the trail EAST past the RECLAIMED QUARRY. Cross the railway and follow the trail to the east exit for GRAND RAPIDS.",
                            "Look for the clock-front SURVEY DEPOT on its main street. They can read my meter!",
                        ],
                    );
                    text(
                        &mut m,
                        "MnNDrillPowerText",
                        &["The feed is isolated. Shut down the drill!"],
                    );
                }
                "MnGrandRapids" => {
                    let a = "MnN2NorthTech";
                    grand_rapids_gate(&mut m, &free)?;
                    let free = clear_tiles(self, &m);
                    cast(&mut m, &free, a, "SPRITE_SCIENTIST", &mut actors)?;
                    beat(
                        &mut m,
                        &free,
                        arrival,
                        a,
                        &[(METER, true), (RAPIDS, false), (DEPOT, false)],
                        &[
                            "TECH: Nell told me you rescued Finn! Is that his meter? We can read it at the SURVEY DEPOT.",
                            "The depot is the clock-front building on the NORTH side of the main street, EAST of the Pokemon Center. I'll meet you inside!",
                        ],
                        &[RAPIDS],
                        None,
                    )?;
                    // Both true Route 9 arrivals are the west main street.
                    // Finish the already local approach with a visual step
                    // toward the real clock-front building, not another
                    // mysterious objective or a forced walk through town.
                    let depot=m.events.warps.iter().any(|w|(w.x,w.y)==(21,23)&&w.target_map_constant=="MN_GRAND_RAPIDS_SURVEY_DEPOT");
                    let center=m.events.warps.iter().any(|w|(w.x,w.y)==(9,21)&&w.target_map_constant=="MN_GRAND_RAPIDS_POKECENTER_1F");
                    let stage="MnN2NorthArrivalStageX0Y24";
                    let original_body="MnN2NorthArrivalBody";
                    let native_step=m.scripts.get(stage).and_then(Value::as_array).is_some_and(|r|
                        r.contains(&c("moveobject", &[a,"3","24"]))
                        && r.contains(&c("applymovement", &[a,"MnN2NorthArrivalStageX0Y24Walk"]))
                        && r.last()==Some(&c("sjump", &[original_body])))
                        && m.scripts.get("MnN2NorthArrivalStageX0Y24Walk").and_then(Value::as_array).is_some_and(|r|
                            *r==vec![c("step", &["DOWN"]),c("step_end", &[])]);
                    if depot && center && native_step && free.contains(&(4,25)) {
                        put(&mut m,"MnN2NorthRapidsPointEast",vec![c("step", &["RIGHT"]),c("step_end", &[])]);
                        put(&mut m,"MnN2NorthRapidsStreetGuide",vec![c("applymovement", &[a,"MnN2NorthRapidsPointEast"]),
                            c("turnobject", &[a,"RIGHT"]),c("sjump", &[original_body])]);
                        let rows=m.scripts.get_mut(stage).and_then(Value::as_array_mut).context("actual west depot guide")?;
                        *rows.last_mut().context("local depot body")?=c("sjump", &["MnN2NorthRapidsStreetGuide"]);
                    }
                }
                "MnGrandRapidsSurveyDepot" => {
                    let a = "MnN2NorthReader";
                    text(
                        &mut m,
                        "MnGrandRapidsDepotDoneText",
                        &[
                            "TECH: The meter confirms the drill pulses. I kept it safe.",
                            "Take ROUTE 10 east to DULUTH. Follow the main street east, north of the harbor canal. The HARBOR WORKSHOP is just south of the main POKEMON CENTER.",
                        ],
                    );
                    cast(&mut m, &free, a, "SPRITE_SCIENTIST", &mut actors)?;
                    let lines = [
                        "TECH: Two pump starts. The first came before ICE's survey began!",
                        "Look at the chart. The WINONA and ROCHESTER gauges fell at the very minute that first pump started. This was no dry spell.",
                        "These pump serials match a freight invoice. The NORTH BELL in DULUTH has the original manifest.",
                        "Take ROUTE 10 east to DULUTH. Follow the main street east below the GYM hill. Stay north of the harbor canal. The HARBOR WORKSHOP is just south of the main POKEMON CENTER. Tell the engineer these pump numbers!",
                    ];
                    beat(
                        &mut m,
                        &free,
                        arrival,
                        a,
                        &[
                            ("EVENT_MN_DEPOT_FOREMAN_DEFEATED", true),
                            (METER, true),
                            (DEPOT, false),
                        ],
                        &lines,
                        &[DEPOT, CALL],
                        None,
                    )?;
                    meter_reading(&mut m, &free, arrival)?;
                    let mut rows = vec![c("faceplayer", &[])];
                    rows.extend(guard(DEPOT, true, "MnGrandRapidsDepotDone"));
                    rows.extend(guard(
                        "EVENT_MN_DEPOT_FOREMAN_DEFEATED",
                        false,
                        "MnGrandRapidsDepotMissing",
                    ));
                    rows.extend(guard(METER, false, "MnGrandRapidsDepotMissing"));
                    rows.extend(say(&mut m, "MnN2NorthMeterRead", &lines));
                    rows.extend([c("setevent", &[DEPOT]), c("setevent", &[CALL]), end()]);
                    legacy(&mut m, "MN_DEPOT_RECIPIENT", rows)?;
                }
                _ => unreachable!(),
            }
            if install_arrival {
                hide_callback(&mut m, &actors)?;
                scene_section(self, &mut m, arrival)?;
            }
            uniquify(&mut m);
            refresh_event_section(&mut m);
            let attrs = &m.attributes;
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                id,
                attrs
                    .map_scripts_label
                    .as_deref()
                    .context("script section")?,
                attrs.map_events_label.as_deref().context("event section")?,
                &m,
            )?;
            // The assembler otherwise returns the cached old map before parsing split payloads.
            self.maps
                .remove(id)
                .context("replace cached north scene map")?;
            let mut next = self
                .assemble_map_module_from_compiled_payloads(id)
                .with_context(|| format!("north cinematic rebuild {id}"))?;
            next.blocks = m.blocks;
            next.attributes = m.attributes;
            self.maps.insert(id.into(), next);
        }
        Ok(())
    }
}

/// The ordinary depot room has a real chart in the northeast and a
/// working technician at (11,9). The standard entrance is the (12,19)
/// doorway; only there can we safely escort the player into the room.
/// On any other legal landing, or if the native layout changes, keep the
/// existing staged reader and the same complete mandatory handoff.
fn meter_reading(m: &mut MapModule, free: &[(u16, u16)], arrival: &str) -> Result<()> {
    const TECH: &str = "MN_DEPOT_RECIPIENT";
    const ACT: &str = "MnN2NorthMeterPhysical";
    if (m.attributes.width, m.attributes.height) != (12, 10)
        || m.attributes.tileset_name != "mn_echo_depot"
        || !m.objects.iter().any(|o| {
            o.script == TECH && (o.x, o.y) == (11, 9)
                && o.move_range_x == 0 && o.move_range_y == 0
        })
    {
        return Ok(());
    }
    // Both lanes and the reading/return route exclude all other objects,
    // background reads, warp tiles and trigger cells by clear_tiles().
    // The hidden legacy return warp at (12,17) is deliberately avoided
    // via the adjoining x13 aisle. Never walk through even a floor warp.
    let required = (10..=17).map(|y| (11, y))
        .chain((10..=13).map(|y| (12, y)))
        .chain((13..=18).map(|y| (13, y)))
        .chain([(12, 18)])
        .chain((12..=15).map(|x| (x, 9)))
        .chain([(15, 8), (15, 7)]);
    if !required.into_iter().all(|p| free.contains(&p)) || free.contains(&(16, 7)) {
        return Ok(());
    }
    let stage = format!("{arrival}Stage");
    let entry = m.scripts.get_mut(arrival).and_then(Value::as_array_mut)
        .context("Grand Rapids meter dispatcher")?;
    ensure!(entry.pop() == Some(c("sjump", &[&stage])), "meter entry staging");
    entry.extend([
        c("readvar", &["VAR_XCOORD"]),
        c("ifnotequal", &["12", &stage]),
        c("readvar", &["VAR_YCOORD"]),
        c("ifnotequal", &["19", &stage]),
        c("sjump", &[ACT]),
    ]);

    // The two lanes allow a short, visible escort without putting an actor
    // in the player's way. Keep the technician within the native loaded y
    // viewport (+/-5 tiles) while the player advances. Moving all five
    // lead steps first left him at y12 while the player remained at y19.
    // On the first player step both his runtime y12 and original y9 were
    // outside the viewport, unloading him to his original anchor. The
    // console walk then started at y9 and finished incorrectly at y4.
    // Stage the escort in two legs; both actors stay loaded and reach the
    // exact chart aisle without crossing the hidden warp at (12,17).
    for (label, steps) in [
        ("MnN2NorthMeterApproach", vec!["DOWN"; 8]),
        ("MnN2NorthMeterLead", vec!["UP"; 3]),
        (
            "MnN2NorthMeterWalkA",
            vec!["UP", "RIGHT", "UP", "UP", "UP"],
        ),
        ("MnN2NorthMeterLeadNext", vec!["UP"; 2]),
        ("MnN2NorthMeterWalkNext", vec!["UP", "UP", "LEFT"]),
        (
            "MnN2NorthMeterConsole",
            vec!["UP", "UP", "UP", "RIGHT", "RIGHT", "RIGHT", "RIGHT", "UP", "UP"],
        ),
        ("MnN2NorthMeterWalkB", vec!["UP"; 3]),
        ("MnN2NorthMeterReturn", vec!["DOWN", "DOWN", "LEFT", "LEFT", "LEFT", "LEFT"]),
    ] {
        let mut rows = steps
            .into_iter()
            .map(|step| c("step", &[step]))
            .collect::<Vec<_>>();
        rows.push(c("step_end", &[]));
        put(m, label, rows);
    }
    let mut rows = vec![
        // His authored desk lies offscreen on the canonical landing.
        c("appear", &[TECH]),
        c("applymovement", &[TECH, "MnN2NorthMeterApproach"]),
        c("faceobject", &[TECH, "PLAYER"]),
        c("setlasttalked", &[TECH]),
    ];
    rows.extend(say(m, "MnN2NorthMeterEscortText", &[
        "TECH: Nell sent word. You have Finn's meter! Thank goodness.",
        "Come up to the chart. Let's compare his readings with the river dates.",
    ]));
    rows.extend([
        c("applymovement", &[TECH, "MnN2NorthMeterLead"]),
        c("applymovement", &["PLAYER", "MnN2NorthMeterWalkA"]),
        c("applymovement", &[TECH, "MnN2NorthMeterLeadNext"]),
        c("applymovement", &["PLAYER", "MnN2NorthMeterWalkNext"]),
        c("applymovement", &[TECH, "MnN2NorthMeterConsole"]),
        c("applymovement", &["PLAYER", "MnN2NorthMeterWalkB"]),
        c("turnobject", &[TECH, "RIGHT"]),
        c("pause", &["12"]),
        c("showemote", &["EMOTE_SHOCK", TECH, "15"]),
        c("faceobject", &[TECH, "PLAYER"]),
        c("opentext", &[]),
        c("writetext", &[&format!("{arrival}Text")]),
        c("waitbutton", &[]),
        c("closetext", &[]),
        c("applymovement", &[TECH, "MnN2NorthMeterReturn"]),
        c("turnobject", &[TECH, "DOWN"]),
        c("setevent", &[DEPOT]),
        c("setevent", &[CALL]),
        end(),
    ]);
    put(m, ACT, rows);
    Ok(())
}

/// Split script payloads are a global label table, so each room must retain
/// its own stage/program names even after reassembling the entire dataset.
fn uniquify(m: &mut MapModule) {
    let rename = |s: &str| {
        s.starts_with("MnN2North")
            .then(|| format!("MnN2North{}{}", m.id, &s[9..]))
    };
    let names: Vec<_> = m
        .scripts
        .keys()
        .filter_map(|k| rename(k).map(|n| (k.clone(), n)))
        .collect();
    let table: BTreeMap<_, _> = names.iter().cloned().collect();
    let replace = |s: &mut String| {
        if let Some(n) = table.get(s) {
            *s = n.clone();
        }
    };
    for (old, new) in names {
        if let Some(rows) = m.scripts.remove(&old) {
            m.scripts.insert(new, rows);
        }
    }
    for rows in m.scripts.values_mut().filter_map(Value::as_array_mut) {
        for row in rows {
            if let Some(args) = row.get_mut("args").and_then(Value::as_array_mut) {
                for arg in args {
                    if let Some(n) = arg.as_str().and_then(|s| table.get(s)) {
                        *arg = Value::String(n.clone());
                    }
                }
            }
        }
    }
    for section in &mut m.map_script_section_commands {
        for arg in &mut section.args {
            replace(arg);
        }
    }
    for scene in &mut m.scenes.scenes {
        if let Some(s) = &mut scene.script_name {
            replace(s);
        }
    }
    for event in &mut m.events.coord_events {
        replace(&mut event.script_name);
    }
    for obj in &mut m.objects {
        replace(&mut obj.script);
        if let Some(s) = &mut obj.object_identifier {
            replace(s);
        }
    }
}

/// Restore a real eastbound story checkpoint at the final expanded town's
/// two road lanes. Returning from Duluth never strands a player, and older
/// saves with later proof are already clear. The keeper is on nearby walkable
/// ground, not on either crossing lane.
fn grand_rapids_gate(m: &mut MapModule, free: &[(u16, u16)]) -> Result<()> {
    let x = m.attributes.width * 2 - 2;
    let name = "MnN2NorthEastGate";
    let mut gate = vec![
        c("readvar", &["VAR_FACING"]),
        c("ifnotequal", &["RIGHT", DONE]),
    ];
    for flag in [
        DEPOT,
        "EVENT_MN_LIGHTHOUSE_SIGNAL",
        "EVENT_MN_SURVEY_RESTORED",
    ] {
        gate.extend(guard(flag, true, DONE));
    }
    gate.extend(guard("ENGINE_RISINGBADGE", true, DONE));
    // Explorers may arrive from the open Route 9 road without having
    // collected Finn's meter. Send them to their actual next objective,
    // not to the depot desk that cannot read a missing instrument.
    gate.push(c("scall", &["MnN2NorthEastExplain"]));
    let mut explain = Vec::new();
    explain.extend(guard(METER, true, "MnN2NorthEastExplainDepot"));
    explain.extend(guard(REPORT, true, "MnN2NorthEastExplainPermit"));
    explain.extend(guard(LAKE, false, "MnN2NorthEastExplainLake"));
    explain.push(c("sjump", &["MnN2NorthEastExplainWitness"]));
    put(m, "MnN2NorthEastExplain", explain);
    let mut permit = Vec::new();
    permit.extend(guard(PINE, false, "MnN2NorthEastExplainPine"));
    permit.extend(guard(STOPPED, true, "MnN2NorthEastExplainFinn"));
    permit.push(c("sjump", &["MnN2NorthEastExplainMine"]));
    put(m, "MnN2NorthEastExplainPermit", permit);
    for (script, label, lines) in [
        ("MnN2NorthEastExplainDepot", "MnGrandRapidsEastCheckEvidenceText", &[
            "OFFICER: Wait! The depot must read Finn's meter before you go east to Duluth.",
            "Go WEST along this main street. The SURVEY DEPOT is the clock-front building on the NORTH side, east of the Pokemon Center.",
        ][..]),
        ("MnN2NorthEastExplainLake", "MnGrandRapidsEastNeedLakeText", &[
            "OFFICER: You still need Sivren's LAKE BADGE.",
            "Go WEST along ROUTE 9 to BEMIDJI. Then head south through LEECH LAKE to BRAINERD and challenge SIVREN.",
        ][..]),
        ("MnN2NorthEastExplainWitness", "MnGrandRapidsEastNeedWitnessText", &[
            "OFFICER: The mine crew needs Mina's signed report.",
            "Go WEST along ROUTE 9 to BEMIDJI. Speak to MINA. Bring the ITASCA keeper's log back to her, then challenge ORLIS.",
        ][..]),
        ("MnN2NorthEastExplainPine", "MnGrandRapidsEastNeedPineText", &[
            "OFFICER: The report is signed, but the foreman requires the PINE BADGE.",
            "Take ROUTE 9 west back to BEMIDJI. Challenge ORLIS in his GYM, then return to the SURVEY MINE.",
        ][..]),
        ("MnN2NorthEastExplainMine", "MnGrandRapidsEastNeedMineText", &[
            "OFFICER: We need Finn's meter. Leave by the WEST road onto ROUTE 9.",
            "Cross the railway. Before the TIMBER CREEK bridge, look for SURVEY MINE at the north cliff.",
            "Nell is inside. Stop the drill, rescue Finn and bring his meter to the depot.",
        ][..]),
        ("MnN2NorthEastExplainFinn", "MnGrandRapidsEastNeedFinnText", &[
            "OFFICER: The drill is quiet, but Finn's meter is still missing.",
            "Leave by the WEST road onto ROUTE 9. Cross the railway. Look for SURVEY MINE at the north cliff before TIMBER CREEK bridge.",
            "Go down to Finn at the drill. Ask him for his meter, then bring it to the depot.",
        ][..]),
    ] {
        let mut speech = say(m, label, lines);
        speech.push(end());
        put(m, script, speech);
    }
    gate.extend([
        c("applymovement", &["PLAYER", "MnN2NorthEastRetreat"]),
        end(),
    ]);
    put(m, name, gate);
    put(
        m,
        "MnN2NorthEastRetreat",
        vec![c("step", &["LEFT"]), c("step_end", &[])],
    );
    let lanes: Vec<_> = [24, 25]
        .into_iter()
        .filter(|&y| free.contains(&(x, y)) && free.contains(&(x - 1, y)))
        .collect();
    ensure!(
        !lanes.is_empty(),
        "no safe eastbound Survey Depot checkpoint"
    );
    for y in lanes {
        m.events.coord_events.push(crystal_core::map::CoordEvent {
            x,
            y,
            scene_id: "-1".into(),
            script_name: name.into(),
        });
    }
    let &(xx, yy) = free
        .iter()
        .filter(|&&(xx, yy)| {
            xx.abs_diff(x) <= 4
                && yy.abs_diff(24) <= 3
                && yy != 24
                && yy != 25
                && !m.objects.iter().any(|o| o.x == xx && o.y == yy)
        })
        .min_by_key(|&&(xx, yy)| xx.abs_diff(x) + yy.abs_diff(24))
        .context("Survey Depot roadside keeper")?;
    let (guard_actor, _) = resident("MnN2NorthEastOfficer", "SPRITE_OFFICER", (xx, yy), "DOWN");
    m.objects.push(guard_actor);
    let mut tips = vec![c("faceplayer", &[])];
    for flag in [DEPOT, "EVENT_MN_LIGHTHOUSE_SIGNAL", "EVENT_MN_SURVEY_RESTORED"] {
        tips.extend(guard(flag, true, "MnN2NorthEastClear"));
    }
    tips.extend(guard("ENGINE_RISINGBADGE", true, "MnN2NorthEastClear"));
    tips.push(c("sjump", &["MnN2NorthEastExplain"]));
    put(m, "MnN2NorthEastOfficer", tips);
    put(
        m,
        "MnN2NorthEastClear",
        vec![c("jumptext", &["MnN2NorthEastClearText"])],
    );
    text(
        m,
        "MnN2NorthEastClearText",
        &["The meter is read. Route 10 is clear. Safe travels!"],
    );
    Ok(())
}
