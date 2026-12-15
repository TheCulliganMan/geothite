//! Casey travels ahead of the trainer. Each meeting stands alone and leaves
//! a specific memory for the challenge at Ely, even on a return trip.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{choice, dialogue, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{
    CompiledGamePack, MapModule, authored_town_geometry as geometry,
    northstar_lair_authoring as native,
};

const HILL: &str = "EVENT_MN_CASEY_HILL";
const LAP: &str = "EVENT_MN_CASEY_RAN_BACK";
const PIER: &str = "EVENT_MN_CASEY_PIER";
const HORN: &str = "EVENT_MN_CASEY_HORN";
const LIGHT: &str = "EVENT_MN_GRAND_MARAIS_SIGNAL";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const TITLE: &str = "EVENT_MN_LEAGUE_CHAMPION";
const CHEER: &str = "EVENT_MN_ELY_CHEER";
const CHAMPION: &str = "SPRITE_MN_CASEY";

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    for event in [
        HILL,
        LAP,
        PIER,
        HORN,
        CHEER,
        "EVENT_MN_ELY_CREW",
        "EVENT_MN_ELY_HOME",
    ] {
        native::flag(pack, event)?;
    }
    for (id, start) in [
        ("MnMankato", [10, 12]),
        ("MnBrainerd", [51, 24]),
        ("MnGrandMarais", [21, 10]),
        ("MnLeagueChampion", [5, 8]),
        ("MnEly", [25, 14]),
        ("MnLeagueHallOfFame", [4, 6]),
    ] {
        let mut room = pack.data.maps.get(id).context(id)?.clone();
        dialogue(&mut room, pages)?;
        let existing = room.objects.len();
        match id {
            "MnMankato" => hill(pack, &mut room)?,
            "MnBrainerd" => lake(pack, &mut room)?,
            "MnGrandMarais" => light(pack, &mut room)?,
            "MnEly" => celebration(pack, &mut room)?,
            "MnLeagueChampion" => challenge(&mut room)?,
            _ => {}
        }
        let reach = geometry::reachable(pack, &room, start, false)?;
        for object in &room.objects[existing..] {
            let [x, y] = [object.x, object.y];
            let at = [x, y];
            ensure!(
                geometry::kind(pack, &room, at)? == "FLOOR"
                    && !room.events.warps.iter().any(|w| [w.x, w.y] == at)
                    && !room.events.coord_events.iter().any(|e| [e.x, e.y] == at)
                    && !room.events.bg_events.iter().any(|e| [e.x, e.y] == at)
                    && [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]
                        .iter()
                        .filter(|t| reach.contains(*t))
                        .count()
                        >= 2,
                "{id}: unsafe or isolated {} at {at:?}",
                object.script
            );
        }
        pack.data.maps.insert(id.into(), room);
    }
    Ok(())
}

// A later meeting retires earlier ones. The Champion never returns to a
// training stop once the League is open, even if that stop was skipped.
fn visit(
    room: &mut MapModule,
    stem: &str,
    actors: &[&str],
    arrived: Option<&str>,
    passed: &[&str],
) -> Result<()> {
    let callback = format!("MnCasey{stem}Visitors");
    let hide = format!("{callback}Gone");
    let mut show = Vec::new();
    let mut remove = Vec::new();
    if let Some(event) = arrived {
        show.extend([c("checkevent", &[event]), c("iffalse", &[&hide])]);
    }
    for flag in passed.iter().copied().chain([RESTORED, TITLE]) {
        show.extend([c("checkevent", &[flag]), c("iftrue", &[&hide])]);
    }
    for actor in actors {
        show.push(c("appear", &[actor]));
        remove.push(c("disappear", &[actor]));
    }
    show.push(c("endcallback", &[]));
    remove.push(c("endcallback", &[]));
    put(room, &callback, show)?;
    put(room, &hide, remove)?;
    for phase in ["MAPCALLBACK_OBJECTS", "MAPCALLBACK_SPRITES"] {
        native::callback(room, phase, &callback);
    }
    Ok(())
}

fn hill(pack: &CompiledGamePack, room: &mut MapModule) -> Result<()> {
    const CASEY: &str = "MN_CASEY_HILL";
    const DUCK: &str = "MN_CASEY_GREYTAG";
    native::actor(pack, room, CASEY, CHAMPION, [13, 14])?;
    native::actor(pack, room, DUCK, "SPRITE_GREYTAG", [11, 17])?;
    visit(
        room,
        "Hill",
        &[CASEY, DUCK],
        None,
        &[HILL, PIER, HORN, "EVENT_MN_GYM_4_DEFEATED"],
    )?;
    // All four possible talking positions are outside Greytag's lane.
    for y in 13..17 {
        ensure!(
            geometry::kind(pack, room, [11, y])? == "FLOOR"
                && !room.objects.iter().any(|o| [o.x, o.y] == [11, y]),
            "blocked practice lane"
        );
    }
    for (label, direction) in [("MnCaseyUp", "UP"), ("MnCaseyDown", "DOWN")] {
        let mut steps = vec![c("step", &[direction]); 4];
        steps.push(c("step_end", &[]));
        put(room, label, steps)?;
    }
    put(
        room,
        DUCK,
        vec![c("cry", &["GREYTAG"]), c("jumptext", &["MnCaseyGreyText"])],
    )?;
    put(
        room,
        "MnCaseyRest",
        vec![c("jumptext", &["MnCaseyRestText"])],
    )?;
    put(
        room,
        CASEY,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[HILL]),
            c("iftrue", &["MnCaseyRest"]),
            c("opentext", &[]),
            c("writetext", &["MnCaseyHillText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnCaseySit"]),
            c("closetext", &[]),
            c("turnobject", &[CASEY, "LEFT"]),
            c("applymovement", &[DUCK, "MnCaseyUp"]),
            c("turnobject", &[DUCK, "DOWN"]),
            c("opentext", &[]),
            c("sjump", &["MnCaseyFinish"]),
        ],
    )?;
    choice(
        room,
        "MnCaseyFinish",
        "MnCaseyFinishText",
        &[
            ("CALL THE TIME", "MnCaseyTime"),
            ("CALL HIM BACK", "MnCaseyBack"),
        ],
        "MnCaseyTime",
    )?;
    put(
        room,
        "MnCaseySit",
        vec![
            c("writetext", &["MnCaseySitText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    for (label, back) in [("MnCaseyBack", true), ("MnCaseyTime", false)] {
        let mut rows = vec![
            c("writetext", &[&format!("{label}Text")]),
            c("promptbutton", &[]),
        ];
        if back {
            rows.push(c("setevent", &[LAP]));
        }
        rows.extend([
            c("closetext", &[]),
            c("cry", &["GREYTAG"]),
            c("applymovement", &[DUCK, "MnCaseyDown"]),
            c("faceplayer", &[]),
            c("setevent", &[HILL]),
        ]);
        rows.extend(native::say("MnCaseyRaceEndText"));
        rows.push(c("end", &[]));
        put(room, label, rows)?;
    }
    Ok(())
}

fn lake(pack: &CompiledGamePack, room: &mut MapModule) -> Result<()> {
    const CASEY: &str = "MN_CASEY_PIER";
    native::actor(pack, room, CASEY, CHAMPION, [44, 21])?;
    visit(
        room,
        "Pier",
        &[CASEY],
        Some("EVENT_MN_GYM_4_DEFEATED"),
        &[PIER, HORN, "EVENT_MN_GYM_7_DEFEATED"],
    )?;
    put(
        room,
        "MnCaseyTied",
        vec![c("jumptext", &["MnCaseyTiedText"])],
    )?;
    put(
        room,
        CASEY,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[PIER]),
            c("iftrue", &["MnCaseyTied"]),
            c("opentext", &[]),
            c("checkevent", &[HILL]),
            c("iffalse", &["MnCaseyPierStart"]),
            c("writetext", &["MnCaseyRememberText"]),
            c("promptbutton", &[]),
            c("sjump", &["MnCaseyPierStart"]),
        ],
    )?;
    put(
        room,
        "MnCaseyPierStart",
        vec![
            c("writetext", &["MnCaseyPierText"]),
            c("promptbutton", &[]),
            c("sjump", &["MnCaseyLine"]),
        ],
    )?;
    choice(
        room,
        "MnCaseyLine",
        "MnCaseyLineText",
        &[
            ("PULL IT TIGHT", "MnCaseyTaut"),
            ("LEAVE SLACK", "MnCaseySlack"),
        ],
        "MnCaseyLeave",
    )?;
    put(
        room,
        "MnCaseyTaut",
        vec![
            c("writetext", &["MnCaseyTautText"]),
            c("promptbutton", &[]),
            c("sjump", &["MnCaseyLine"]),
        ],
    )?;
    put(
        room,
        "MnCaseyLeave",
        vec![c("closetext", &[]), c("end", &[])],
    )?;
    put(
        room,
        "MnCaseySlack",
        vec![
            c("writetext", &["MnCaseySlackText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[PIER]),
            c("turnobject", &[CASEY, "UP"]),
            c("showemote", &["EMOTE_HAPPY", CASEY, "12"]),
            c("jumptext", &["MnCaseyTiedText"]),
        ],
    )
}

fn light(pack: &CompiledGamePack, room: &mut MapModule) -> Result<()> {
    const CASEY: &str = "MN_CASEY_HARBOR";
    const CHILD: &str = "MnGrandMaraisHarborChild";
    native::actor(pack, room, CASEY, CHAMPION, [21, 14])?;
    visit(
        room,
        "Harbor",
        &[CASEY],
        Some("EVENT_MN_GYM_7_DEFEATED"),
        &[HORN],
    )?;
    script(room, CHILD)?.splice(
        0..0,
        [c("checkevent", &[HORN]), c("iftrue", &["MnCaseyChild"])],
    );
    put(
        room,
        "MnCaseyChild",
        vec![c("jumptextfaceplayer", &["MnCaseyChildText"])],
    )?;
    put(
        room,
        "MnCaseyHome",
        vec![c("jumptext", &["MnCaseyHomeText"])],
    )?;
    let child = room
        .objects
        .iter()
        .find(|o| o.script == CHILD)
        .and_then(|o| o.object_identifier.clone())
        .context("child on the quay")?;
    put(
        room,
        CASEY,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[HORN]),
            c("iftrue", &["MnCaseyHome"]),
            c("checkevent", &[LIGHT]),
            c("iffalse", &["MnCaseyFog"]),
            c("opentext", &[]),
            c("writetext", &["MnCaseyWhistleText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnCaseyQuiet"]),
            c("closetext", &[]),
            c("turnobject", &[CASEY, "DOWN"]),
            c("playsound", &["SFX_BOAT"]),
            c("waitsfx", &[]),
            c("showemote", &["EMOTE_SHOCK", &child, "12"]),
            c("turnobject", &[&child, "DOWN"]),
            c("pause", &["8"]),
            c("playsound", &["SFX_BOAT"]),
            c("waitsfx", &[]),
            c("showemote", &["EMOTE_HAPPY", &child, "15"]),
            c("setevent", &[HORN]),
            c("faceplayer", &[]),
            c("jumptext", &["MnCaseyAnswerText"]),
        ],
    )?;
    put(
        room,
        "MnCaseyQuiet",
        vec![c("closetext", &[]), c("end", &[])],
    )?;
    put(room, "MnCaseyFog", vec![c("jumptext", &["MnCaseyFogText"])])
}

fn challenge(room: &mut MapModule) -> Result<()> {
    let rows = script(room, "MnLeagueChampionChallenge")?;
    let before = rows
        .iter()
        .position(|r| r == &c("writetext", &["MnLeagueChampionBeforeText"]))
        .context("first title challenge")?;
    let mut branches = Vec::new();
    for (event, label) in [
        (HORN, "MnCaseyTitleHorn"),
        (PIER, "MnCaseyTitlePier"),
        (LAP, "MnCaseyTitleLap"),
        (HILL, "MnCaseyTitleHill"),
    ] {
        branches.extend([c("checkevent", &[event]), c("iftrue", &[label])]);
    }
    rows.splice(before..before, branches);
    for label in [
        "MnCaseyTitleHorn",
        "MnCaseyTitlePier",
        "MnCaseyTitleLap",
        "MnCaseyTitleHill",
    ] {
        put(
            room,
            label,
            vec![
                c("writetext", &[&format!("{label}Text")]),
                c("promptbutton", &[]),
                c("closetext", &[]),
                c("sjump", &["MnLeagueChampionBattleStart"]),
            ],
        )?;
    }
    Ok(())
}

fn celebration(pack: &CompiledGamePack, room: &mut MapModule) -> Result<()> {
    const FANS: &[(&str, &str, [u16; 2])] = &[
        ("MN_ELY_SCARF", "SPRITE_YOUNGSTER", [21, 16]),
        ("MN_ELY_RADIO", "SPRITE_BEAUTY", [27, 18]),
        ("MN_ELY_NELL", "SPRITE_POKEFAN_F", [23, 19]),
        ("MN_ELY_TAMARACK", "SPRITE_MN_PROF_TAMARACK", [28, 16]),
        ("MN_ELY_CASEY", CHAMPION, [23, 17]),
        ("MN_ELY_GREYTAG", "SPRITE_GREYTAG", [22, 18]),
    ];
    for &(actor, sprite, at) in FANS {
        native::actor(pack, room, actor, sprite, at)?;
    }
    for (label, flag, actors) in [
        ("MnElyGrandstand", RESTORED, &FANS[..2]),
        ("MnElyPodium", TITLE, &FANS[2..]),
    ] {
        let mut show = vec![
            c("checkevent", &[flag]),
            c("iffalse", &[&format!("{label}Hide")]),
        ];
        let mut hide = Vec::new();
        for &(id, _, _) in actors {
            show.push(c("appear", &[id]));
            hide.push(c("disappear", &[id]));
        }
        show.push(c("endcallback", &[]));
        hide.push(c("endcallback", &[]));
        put(room, label, show)?;
        put(room, &format!("{label}Hide"), hide)?;
        for phase in ["MAPCALLBACK_OBJECTS", "MAPCALLBACK_SPRITES"] {
            native::callback(room, phase, label);
        }
    }
    for (id, label) in [
        ("MN_ELY_SCARF", "MnElyScarf"),
        ("MN_ELY_RADIO", "MnElyRadio"),
        ("MN_ELY_NELL", "MnElyNell"),
        ("MN_ELY_TAMARACK", "MnElyTamarack"),
    ] {
        put(
            room,
            id,
            vec![
                c("faceplayer", &[]),
                c("checkevent", &[CHEER]),
                c("iftrue", &[&format!("{label}After")]),
                c("jumptext", &[&format!("{label}Text")]),
            ],
        )?;
        put(
            room,
            &format!("{label}After"),
            vec![c("jumptext", &[&format!("{label}AfterText")])],
        )?;
    }
    put(
        room,
        "MN_ELY_GREYTAG",
        vec![
            c("cry", &["GREYTAG"]),
            c("checkevent", &[HILL]),
            c("iftrue", &["MnElyHillAgain"]),
            c("jumptext", &["MnElyTagText"]),
        ],
    )?;
    put(
        room,
        "MnElyHillAgain",
        vec![c("jumptext", &["MnElyHillAgainText"])],
    )?;
    put(
        room,
        "MN_ELY_CASEY",
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[CHEER]),
            c("iftrue", &["MnElyReplay"]),
            c("opentext", &[]),
            c("writetext", &["MnElyFirstLapText"]),
            c("promptbutton", &[]),
            c("sjump", &["MnElyFirstLap"]),
        ],
    )?;
    choice(
        room,
        "MnElyFirstLap",
        "MnElyForWhomText",
        &[
            ("MY TEAM", "MnElyTeamLap"),
            ("THE CREW", "MnElyCrewLap"),
            ("HOME", "MnElyHomeLap"),
        ],
        "MnElyLater",
    )?;
    put(room, "MnElyLater", vec![c("closetext", &[]), c("end", &[])])?;
    let mut replay = vec![c("opentext", &[])];
    for (label, flag) in [
        ("MnElyCrewLap", Some("EVENT_MN_ELY_CREW")),
        ("MnElyHomeLap", Some("EVENT_MN_ELY_HOME")),
        ("MnElyTeamLap", None),
    ] {
        let mut scene = Vec::new();
        let text = format!("{label}Text");
        if let Some(event) = flag {
            scene.push(c("setevent", &[event]));
            replay.extend([
                c("checkevent", &[event]),
                c("iftrue", &[&format!("{label}Replay")]),
            ]);
        } else {
            replay.push(c("sjump", &[&format!("{label}Replay")]));
        }
        scene.push(c("setevent", &[CHEER]));
        scene.push(c("sjump", &[&format!("{label}Replay")]));
        put(room, label, scene)?;
        put(
            room,
            &format!("{label}Replay"),
            vec![
                c("writetext", &[&text]),
                c("promptbutton", &[]),
                c("closetext", &[]),
                c("sjump", &["MnElyOvation"]),
            ],
        )?;
    }
    put(room, "MnElyReplay", replay)?;
    put(
        room,
        "MnElyOvation",
        vec![
            c("showemote", &["EMOTE_HAPPY", "MN_ELY_SCARF", "10"]),
            c("turnobject", &["MN_ELY_GREYTAG", "RIGHT"]),
            c("cry", &["GREYTAG"]),
            c("showemote", &["EMOTE_HAPPY", "MN_ELY_TAMARACK", "12"]),
            c("jumptext", &["MnElyOvationText"]),
        ],
    )
}
