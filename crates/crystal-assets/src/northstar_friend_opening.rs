//! Route 1 field test and Rochester's first badge registration.
use anyhow::{Context, Result, ensure};
use crystal_core::map::{CoordEvent, MapScene, MapScriptSectionCommand};
use serde_json::Value;

use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_friend::{PRACTICE, STOPS};
use crate::northstar_friend_teams::CHOICES;
use crate::northstar_lair_authoring::say;
use crate::northstar_rival_arc::{self as arc, put};
use crate::{CompiledGamePack, MapModule, northstar_cave_geometry};

pub(super) fn trail(room: &mut MapModule) {
    let intro = &STOPS[0];
    for y in [24, 25] {
        room.events.coord_events.push(CoordEvent {
            x: 60,
            y,
            scene_id: "-1".into(),
            script_name: "MnJosiePhoto".into(),
        });
    }
    put(
        room,
        "MnJosiePhoto",
        vec![
            c("checkevent", &[intro.done]),
            c("iftrue", &["MnJosiePhotoEnd"]),
            c("faceobject", &["PLAYER", intro.actor]),
            c("sjump", &[intro.actor]),
        ],
    );
    put(room, "MnJosiePhotoEnd", vec![c("end", &[])]);
    let mut start = vec![c("faceobject", &[intro.actor, "PLAYER"])];
    for (flag, partner) in CHOICES {
        let label = format!("MnJosieTrail{partner}");
        start.extend([c("checkevent", &[flag]), c("iftrue", &[&label])]);
        let mut meet = say("MnJosieTrailHelloText");
        meet.extend(say(&format!("{label}Text")));
        meet.push(c("sjump", &["MnJosieTrailPlan"]));
        put(room, &label, meet);
    }
    start.push(c("jumptext", &["MnJosieTrailWaitText"]));
    put(room, intro.actor, start);
    let mut plan = say("MnJosieTrailPlanText");
    plan.extend([
        c("setevent", &[intro.done]),
        c("disappear", &[intro.actor]),
        c("end", &[]),
    ]);
    put(room, "MnJosieTrailPlan", plan);
}

pub(super) fn farm(room: &mut MapModule) {
    let stop = &STOPS[1];
    let mut visit = vec![c("faceplayer", &[])];
    visit.extend(say("MnJosieNelsonVisitText"));
    visit.extend([
        c("setevent", &[stop.done]),
        c("disappear", &[stop.actor]),
        c("end", &[]),
    ]);
    put(room, stop.actor, visit);
}

// If Brook lost, either Josie or Pat suffices. Otherwise both must have lost.
pub(super) fn practice(room: &mut MapModule, rows: &mut Vec<Value>, ready: &str) {
    let [brook, josie, pat] = PRACTICE;
    rows.extend([
        c("checkevent", &[brook]),
        c("iffalse", &["MnJosieBoth"]),
        c("checkevent", &[josie]),
        c("iftrue", &[ready]),
        c("checkevent", &[pat]),
        c("iffalse", &["MnJosiePractice"]),
    ]);
    put(
        room,
        "MnJosieBoth",
        vec![
            c("checkevent", &[josie]),
            c("iffalse", &["MnJosiePractice"]),
            c("checkevent", &[pat]),
            c("iftrue", &[ready]),
            c("sjump", &["MnJosiePractice"]),
        ],
    );
    arc::jump(room, "MnJosiePractice", "MnJosieFarmPracticeText");
}

pub(super) fn validate_route(pack: &CompiledGamePack, room: &MapModule) -> Result<()> {
    for (id, event) in ["MN_R01_T01", "MN_R01_T02", "MN_R01_T03"]
        .into_iter()
        .zip(PRACTICE)
    {
        ensure!(
            room.trainer_scripts[id].event_flag == event,
            "wrong field test trainer {id}"
        );
    }
    let mut excluded: Vec<_> = room.events.warps.iter().map(|w| [w.x, w.y]).collect();
    let walk = |blocked: &[_]| {
        northstar_cave_geometry::resting_tiles_avoiding(pack, room, [63, 24], false, blocked)
    };
    let reachable = walk(&excluded)?;
    for tile in [[0, 24], [49, 17], [29, 14], [45, 28], [25, 28], [33, 14]] {
        ensure!(reachable.contains(&tile), "Route 1 lost access to {tile:?}");
    }
    excluded.extend([[60, 24], [60, 25]]);
    ensure!(
        !walk(&excluded)?.contains(&[0, 24]),
        "Route 1 bypasses the introduction"
    );
    Ok(())
}

const BADGE: &str = "EVENT_MN_GYM_1_DEFEATED";

pub(super) fn plaque(room: &mut MapModule) -> Result<()> {
    let sign = room
        .scripts
        .get_mut("MnRCGymSign")
        .context("Care Badge plaque")?;
    ensure!(
        sign[0] == c("jumptext", &["MnRCGymSignText"]),
        "changed Rochester sign"
    );
    *sign = Value::Array(vec![
        c("checkevent", &[BADGE]),
        c("iftrue", &["MnJosieOriginalSign"]),
        c("checkevent", &[STOPS[2].done]),
        c("iftrue", &["MnJosieOriginalSign"]),
        c("jumptext", &["MnJosieSignText"]),
    ]);
    arc::jump(room, "MnJosieOriginalSign", "MnRCGymSignText");
    Ok(())
}

pub(super) fn gym(pack: &mut CompiledGamePack, room: &mut MapModule) -> Result<()> {
    // Keep the public road, doorstep and return warp clear. Intercept the
    // normal Gym arrival before Tavel can start his independent sight battle.
    let scene = "SCENE_MN_JOSIE_REGISTRATION";
    let script = "MnJosieRegister";
    ensure!(room.scenes.scenes.is_empty(), "occupied Rochester entry");
    room.scenes.scenes.push(MapScene {
        scene_id: scene.into(),
        script_name: Some(script.into()),
    });
    ensure!(
        pack.data
            .story_event_script_constants
            .maps
            .entry(room.id.clone())
            .or_default()
            .insert(scene.into(), 0)
            .is_none(),
        "occupied registration scene"
    );
    let mut section = Vec::new();
    for (command, args) in [
        ("def_scene_scripts", vec![]),
        ("scene_script", vec![script.into(), scene.into()]),
        ("def_callbacks", vec![]),
    ] {
        section.push(MapScriptSectionCommand {
            command: command.into(),
            args,
            command_index: section.len(),
        });
    }
    ensure!(
        room.map_script_section_commands
            .iter()
            .all(|row| row.command == "callback"),
        "unexpected Rochester section"
    );
    section.append(&mut room.map_script_section_commands);
    for (i, row) in section.iter_mut().enumerate() {
        row.command_index = i;
    }
    room.map_script_section_commands = section;
    put(
        room,
        script,
        vec![
            c("checkevent", &[BADGE]),
            c("iftrue", &["MnJosieAdmit"]),
            c("checkevent", &[STOPS[2].done]),
            c("iftrue", &["MnJosieAdmit"]),
            c("sjump", &["MnJosieRedirect"]),
        ],
    );
    put(room, "MnJosieAdmit", vec![c("end", &[])]);
    put(
        room,
        "MnJosieRedirect",
        vec![
            c("checkevent", &[STOPS[0].done]),
            c("iffalse", &["MnJosieGymTrail"]),
            c("checkevent", &[STOPS[1].done]),
            c("iffalse", &["MnJosieGymNelson"]),
            c("sjump", &["MnJosieGymBluff"]),
        ],
    );
    for label in ["MnJosieGymTrail", "MnJosieGymNelson", "MnJosieGymBluff"] {
        let mut rows = say(&format!("{label}Text"));
        rows.extend([
            c("warpfacing", &["MN_ROCHESTER", "26", "18", "DOWN"]),
            c("end", &[]),
        ]);
        put(room, label, rows);
    }
    // Also cover old checkpoints already inside, keeping reward retries,
    // the original delivery check, course switches and rematches intact.
    let leader = room
        .scripts
        .get_mut("MnRochesterGymLeader")
        .and_then(Value::as_array_mut)
        .context("Varel")?;
    ensure!(
        leader.starts_with(&[
            c("faceplayer", &[]),
            c("checkevent", &[BADGE]),
            c("iftrue", &["MnRochesterGymLeaderReward"]),
            c("checkevent", &["EVENT_MN_DELIVERED_ROCHESTER_PARCEL"]),
            c("iffalse", &["MnRochesterGymRequirements"]),
            c("checkevent", &["EVENT_MN_GYM_1_COURT_OPEN"]),
            c("iffalse", &["MnRochesterGymCourtRequirements"])
        ]),
        "unexpected first Gym gates"
    );
    leader.splice(7..7, say("MnJosieGymPassedText"));
    leader.splice(
        5..5,
        [
            c("checkevent", &[STOPS[2].done]),
            c("iffalse", &["MnJosieRedirect"]),
        ],
    );
    Ok(())
}
