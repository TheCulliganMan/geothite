//! Movement and travel conversations for the Winona, mine and intake scenes.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{dialogue, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring as native};

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    let maps = &mut pack.data.maps;
    for id in pages.as_object().context("travel dialogue")?.keys() {
        dialogue(maps.get_mut(id).context("travel stop")?, pages)?;
    }
    // Gale staffs the northern station. Tamarack is still needed in Winona
    // for the envelope, the egg and the player's later visits.
    let researcher = maps
        .get_mut("MnGrandMaraisFieldStation")
        .and_then(|room| {
            room.objects
                .iter_mut()
                .find(|o| o.script == "MnGrandMaraisWelcome")
        })
        .context("researcher at Grand Marais")?;
    ensure!(researcher.sprite == "SPRITE_MN_PROF_TAMARACK");
    researcher.sprite = "SPRITE_SCIENTIST".into();
    // She can be spoken to again before the player steps indoors or crosses
    // a connection. The existing arrival callbacks handle the next visit.
    for (map, actor, scene, event, stop) in [
        ("MnR01C00R00", "TRAIL", "MnJosieTrailPlan", "MET", "Trail"),
        (
            "MnR01Farmhouse",
            "NELSON",
            "MN_FRIEND_NELSON",
            "FARM_VISIT",
            "Nelson",
        ),
        (
            "MnR01C00R00",
            "BLUFF",
            "MnJosieFarmVictory",
            "BLUFF_WON",
            "Bluff",
        ),
        (
            "MnR02C00R00",
            "PRAIRIE",
            "MnJosiePrairieVictory",
            "PRAIRIE_WON",
            "Prairie",
        ),
        (
            "MnBrainerd",
            "LAKE",
            "MnJosieLakeVictory",
            "LAKE_WON",
            "Lake",
        ),
        (
            "MnDuluth",
            "HARBOR",
            "MnJosieHarborVictory",
            "HARBOR_WON",
            "Harbor",
        ),
        (
            "MnEly",
            "LEAGUE",
            "MnJosieLeagueVictory",
            "LEAGUE_WON",
            "League",
        ),
    ] {
        let room = maps.get_mut(map).context(map)?;
        let actor = format!("MN_FRIEND_{actor}");
        let event = format!("EVENT_MN_JOSIE_{event}");
        let next = format!("MnJosieNext{stop}");
        let rows = script(room, scene)?;
        ensure!(
            rows.ends_with(&[c("disappear", &[&actor]), c("end", &[])])
                && rows.contains(&c("setevent", &[&event])),
            "Josie's departure at {map}"
        );
        rows.remove(rows.len() - 2);
        script(room, &actor)?.splice(0..0, [c("checkevent", &[&event]), c("iftrue", &[&next])]);
        put(
            room,
            &next,
            vec![c("jumptextfaceplayer", &[&format!("{next}Text")])],
        )?;
    }
    station(maps.get_mut("MnWinonaFieldStation").context("station")?)?;
    drill(maps.get_mut("MnIronDrillCore").context("drill")?)?;
    intake(maps.get_mut("MnBoundaryIntake").context("intake")?)
}

fn station(room: &mut MapModule) -> Result<()> {
    const REED: &str = "MN_NSE_REED";
    let rows = script(room, "MnNSEReedEncounter")?;
    let entrance = rows
        .iter()
        .position(|op| op == &c("appear", &[REED]))
        .context("Reed enters the lab")?;
    let mut cue = vec![c("playsound", &["SFX_ENTER_DOOR"]), c("waitsfx", &[])];
    cue.extend(native::say("MnReedDoorText"));
    rows.splice(entrance..entrance, cue);
    // Six steps from the door, down to put the case down, then one up
    // to challenge. He is already at (4,3) when the battle begins.
    let reset = rows
        .iter()
        .position(|op| op == &c("moveobject", &[REED, "4", "3"]))
        .context("Reed at the bench")?;
    ensure!(
        rows[reset + 1] == c("appear", &[REED]),
        "post-battle position"
    );
    rows.drain(reset..reset + 3);
    Ok(())
}

fn drill(room: &mut MapModule) -> Result<()> {
    let scene = script(room, "MnNDrillStop")?;
    let enter = scene
        .iter()
        .position(|op| op == &c("appear", &["MN_NDRILL_FINN"]))
        .context("ladder")?;
    scene.splice(enter..enter, native::say("MnFinnLadderText"));
    let landing = scene
        .iter()
        .position(|op| op == &c("applymovement", &["MN_NDRILL_FINN", "MnNDrillCrewOut"]))
        .context("Finn clears the ladder")?;
    scene.insert(landing + 1, c("writeobjectxy", &["MN_NDRILL_FINN"]));
    script(room, "MnNDrillReedAfter")?.splice(
        0..0,
        [
            c("checkevent", &["EVENT_MN_DRILL_STOPPED"]),
            c("iftrue", &["MnReedNorth"]),
        ],
    );
    put(
        room,
        "MnReedNorth",
        vec![c("jumptext", &["MnReedNorthText"])],
    )?;
    Ok(())
}

fn intake(room: &mut MapModule) -> Result<()> {
    const REED: &str = "MN_ARC_INTAKE_REED";
    const FINN: &str = "MN_ARC_INTAKE_FINN";
    const IVY: &str = "MN_ARC_INTAKE_IVY";
    const WOLF: &str = "MN_VERDIGRIM_INTAKE";
    // Asking again at the last switch is a natural way to recover a missed
    // direction. Finn gives the same answer in person or across the water.
    script(room, "MnVerdigrimAlready")?.splice(
        0..0,
        [
            c("checkevent", &["EVENT_MN_VERDIGRIM_CLEAN_BYPASS"]),
            c("iffalse", &["MnCurrentNextSwitch"]),
        ],
    );
    script(room, "MnArcFinalAfter")?.splice(
        0..0,
        [
            c("checkevent", &["EVENT_MN_VERDIGRIM_DRILL_STOPPED"]),
            c("iftrue", &["MnCurrentNextSwitch"]),
        ],
    );
    put(
        room,
        "MnCurrentNextSwitch",
        vec![
            c("checkevent", &["EVENT_MN_VERDIGRIM_OUTLET_CLOSED"]),
            c("iftrue", &["MnFlowFinnBypass"]),
            c("sjump", &["MnFlowFinnOutlet"]),
        ],
    )?;
    // A mistimed tug gets immediate help instead of another identical menu.
    for (branch, next) in [
        ("MnLifeTug", "MnLifeLift"),
        ("MnLifeEarly", "MnLifeReady"),
        ("MnLifeAgain", "MnLifeHaul"),
    ] {
        let last = script(room, branch)?.last_mut().context("rope response")?;
        ensure!(last["command"] == "sjump", "rope continuation");
        *last = c("sjump", &[next]);
    }
    // On a return trip, restore the pin or retreat tile before loading the
    // actor. Changing the anchor of an already visible actor leaves it behind.
    let visit = room
        .map_script_section_commands
        .iter_mut()
        .find(|row| row.args == ["MAPCALLBACK_NEWMAP", "MnVerdigrimNewVisit"])
        .context("intake arrival")?;
    visit.args[0] = "MAPCALLBACK_OBJECTS".into();
    let exposure = script(room, "MnVerdigrimExposure")?;
    let pin = exposure
        .iter()
        .position(|op| op == &c("applymovement", &[WOLF, "MnVerdigrimDrop"]))
        .context("Verdigrim at the cage")?;
    exposure.insert(pin + 1, c("writeobjectxy", &[WOLF]));
    let rows = script(room, "MnVerdigrimBypass")?;
    // The crew can start outside the camera. Load each at the existing
    // controls before walking, then keep the landing when the camera moves.
    for (actor, label) in [
        (IVY, "MnIvyCrossingText"),
        (REED, "MnArcIntakeReedExitText"),
    ] {
        let i = rows
            .iter()
            .position(|op| op == &c("appear", &[actor]))
            .context("intake actor")?;
        rows.splice(i..i, native::say(label));
    }
    for (actor, walk) in [
        (WOLF, "MnVerdigrimRetreat"),
        (IVY, "MnArcIvyCrosses"),
        (FINN, "MnArcFinnCrosses"),
    ] {
        let i = rows
            .iter()
            .position(|op| op == &c("applymovement", &[actor, walk]))
            .context("intake crossing")?;
        rows.insert(i + 1, c("writeobjectxy", &[actor]));
    }
    let leave = script(room, "MnArcReedLeaves")?;
    ensure!(leave.pop() == Some(c("step_end", &[])), "exit movement");
    // The inherited walk stopped in the middle of the walkway at (9,17).
    leave.extend([
        c("step", &["DOWN"]),
        c("step", &["LEFT"]),
        c("step", &["LEFT"]),
        c("step", &["LEFT"]),
        c("step", &["LEFT"]),
        c("step_end", &[]),
    ]);
    let visitors = script(room, "MnVerdigrimPreviousActors")?;
    ensure!(
        visitors.ends_with(&[
            c("disappear", &[FINN]),
            c("moveobject", &[FINN, "11", "15"]),
            c("appear", &[FINN]),
            c("endcallback", &[])
        ]),
        "returning crew"
    );
    // Tile refresh also runs when closing a menu. Leave Finn with the
    // crew on screen and retire him only on a fresh arrival from the shelter.
    visitors.truncate(visitors.len() - 4);
    visitors.push(c("endcallback", &[]));
    put(
        room,
        "MnFinnHomebound",
        vec![
            c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
            c("iffalse", &["MnArcIntakeCallbackEnd"]),
            c("disappear", &[FINN]),
            c("endcallback", &[]),
        ],
    )?;
    native::callback(room, "MAPCALLBACK_OBJECTS", "MnFinnHomebound");
    Ok(())
}
