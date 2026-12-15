//! Reed leaves through the relay stairs, the depot doors and the north road.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{REED, SERA, SKETCH};
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_current::{put, script};
use crate::{CompiledGamePack, MapModule};

const LOCK: &str = "EVENT_MN_ICE_HOLDING_POWER_OFF";
const RELAY: &str = "MN_NICE_RELAY_REED";
const DEPOT: &str = "MN_ARC_SP_REED";

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let maps = &mut pack.data.maps;
    relay(maps.get_mut("MnIceRelayFloor").context("relay")?)?;
    depot(maps.get_mut("MnStPaulUnionDepot").context("Union Depot")?)?;
    let town = maps.get_mut("MnStCloud").context("St Cloud")?;
    *script(town, "MN_ARC_SC_REED")? = vec![c("jumptext", &["MnSurveyReedBlockingText"])];
    // Reed has stepped back to (25, 4) to clear the way for Sera. The
    // north road is open all the way to the Route 6 seam at (25, 0).
    *script(town, "MnArcSCReedLeaves")? = walk(&[("UP", 4)]);
    let scene = script(town, "MnArcSCScene")?;
    let walk = scene
        .iter()
        .position(|row| row == &c("applymovement", &["MN_ARC_SC_SERA", "MnArcSeraLeaves"]))
        .context("Sera walks to the station window")?;
    scene.insert(walk + 1, c("writeobjectxy", &["MN_ARC_SC_SERA"]));
    Ok(())
}

fn walk(segments: &[(&str, usize)]) -> Vec<Value> {
    let mut steps = Vec::new();
    for &(direction, count) in segments {
        steps.extend(vec![c("big_step", &[direction]); count]);
    }
    steps.push(c("step_end", &[]));
    steps
}

fn relay(room: &mut MapModule) -> Result<()> {
    // Disappearing an actor sets its bound event. Use the power switch
    // it actually guards, never the future St Paul confrontation.
    let object = room
        .objects
        .iter_mut()
        .find(|obj| obj.script == RELAY)
        .context("Reed at relay")?;
    ensure!((object.x, object.y) == (21, 4) && object.event_flag == "EVENT_MN_REED_STPAUL_MET");
    object.event_flag = LOCK.into();
    let rows = script(room, "MnNICEHolding")?;
    ensure!(rows.ends_with(&[c("setevent", &[LOCK]), c("closetext", &[]), c("end", &[])]));
    rows.truncate(rows.len() - 3);
    rows.extend([
        c("closetext", &[]),
        c("applymovement", &[RELAY, "MnSurveyRelayExit"]),
        c("disappear", &[RELAY]),
        c("setevent", &[LOCK]),
        c("end", &[]),
    ]);
    // The two walls divide the room. Leave by the same ladder at (5, 14)
    // the player used to arrive, passing the standing guard on the north.
    put(
        room,
        "MnSurveyRelayExit",
        walk(&[
            ("DOWN", 10),
            ("LEFT", 4),
            ("UP", 4),
            ("LEFT", 12),
            ("DOWN", 4),
        ]),
    )
}

fn depot(room: &mut MapModule) -> Result<()> {
    // Show Reed at the loading bay when the player brings the sketch.
    // Talking to Mina should never conjure him in the middle of the room.
    let actors = script(room, "MnArcSPActors")?;
    ensure!(actors.get(2) == Some(&c("checkevent", &["EVENT_MN_COURIER_DEFEATED"])));
    actors[2] = c("checkevent", &[SKETCH]);
    let approach = script(room, "MnArcSPChoice")?;
    let enter = approach
        .iter()
        .position(|op| op == &c("appear", &[DEPOT]))
        .context("Reed's entrance")?;
    approach.remove(enter);
    let talk = script(room, DEPOT)?;
    let waiting = talk
        .iter_mut()
        .find(|op| **op == c("iffalse", &["MnArcSPEnd"]))
        .context("courier check")?;
    *waiting = c("iffalse", &["MnSurveyDepotWaiting"]);
    put(
        room,
        "MnSurveyDepotWaiting",
        vec![c("jumptext", &["MnSurveyDepotWaitingText"])],
    )?;
    script(room, "MnSPCourierAfter")?.splice(
        0..0,
        [
            c("checkevent", &[REED]),
            c("iftrue", &["MnSurveyCourierDone"]),
        ],
    );
    put(
        room,
        "MnSurveyCourierDone",
        vec![c("jumptext", &["MnSurveyCourierDoneText"])],
    )?;
    let battle = script(room, "MnArcSPBattle")?;
    let leave = battle
        .iter()
        .position(|op| op == &c("disappear", &[DEPOT]))
        .context("Reed's exit")?;
    ensure!(battle[..leave].contains(&c("setevent", &[REED])));
    let after = battle.split_off(leave);
    // A direct challenge from (22, 18) blocks the short way out. Reed
    // goes around the partition instead of walking through the player.
    battle.extend([
        c("readvar", &["VAR_YCOORD"]),
        c("ifequal", &["18", "MnSurveyDepotDetour"]),
        c("applymovement", &[DEPOT, "MnSurveyDepotExit"]),
        c("sjump", &["MnSurveyDepotDoor"]),
    ]);
    put(
        room,
        "MnSurveyDepotDetour",
        vec![
            c("applymovement", &[DEPOT, "MnSurveyDepotAisle"]),
            c("sjump", &["MnSurveyDepotDoor"]),
        ],
    )?;
    put(
        room,
        "MnSurveyDepotExit",
        walk(&[("DOWN", 2), ("LEFT", 5), ("DOWN", 4)]),
    )?;
    put(
        room,
        "MnSurveyDepotAisle",
        walk(&[
            ("RIGHT", 1),
            ("UP", 4),
            ("LEFT", 4),
            ("DOWN", 4),
            ("LEFT", 2),
            ("DOWN", 6),
        ]),
    )?;
    put(room, "MnSurveyDepotDoor", after)?;
    // After the roll call, make sure Mina actually tells the player
    // where the next witness is, including on a return after a refusal.
    for label in ["MnSurveyMinaSigns", "MnNSTPMinaAfter"] {
        script(room, label)?.splice(
            0..0,
            [
                c("checkevent", &[SERA]),
                c("iffalse", &["MnSurveyFindSera"]),
            ],
        );
    }
    put(
        room,
        "MnSurveyFindSera",
        vec![
            c("checkevent", &["EVENT_MN_DRILL_STOPPED"]),
            c("iftrue", &["MnSurveyMinaLate"]),
            c("jumptext", &["MnSurveyMinaSeraText"]),
        ],
    )
}
