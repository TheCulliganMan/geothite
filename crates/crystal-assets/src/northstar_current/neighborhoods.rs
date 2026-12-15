//! Visit a pair of neighborhood workshops in either order. Talk and cancel
//! always retain the room's original conversations, including return visits.

#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{choice, places, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring};

const POSTER: &str = "EVENT_MN_ENCORE_POSTER";
const SUN: &str = "EVENT_MN_ENCORE_SUN";
const SONG: &str = "EVENT_MN_ENCORE_PLAYED";
const SONG_PAID: &str = "EVENT_MN_ENCORE_GIFT";
const TOOL: &str = "EVENT_MN_COOP_RUBBING";
const BOOK: &str = "EVENT_MN_COOP_BOOK";
const BOOK_PAID: &str = "EVENT_MN_COOP_GIFT";
const RIB: &str = "EVENT_MN_CEDAR_RIB";
const LAUNCH: &str = "EVENT_MN_CEDAR_LAUNCH";
const LAUNCH_PAID: &str = "EVENT_MN_CEDAR_GIFT";

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    for flag in [
        POSTER,
        SUN,
        SONG,
        SONG_PAID,
        TOOL,
        BOOK,
        BOOK_PAID,
        RIB,
        LAUNCH,
        LAUNCH_PAID,
    ] {
        northstar_lair_authoring::flag(pack, flag)?;
    }
    let maps = &mut pack.data.maps;
    poster(maps.get_mut("MnMinneapolisArtsStudio").context("studio")?)?;
    encore(
        maps.get_mut("MnMinneapolisMusicRoom")
            .context("music room")?,
    )?;
    rubbing(maps.get_mut("MnStPaulBoatCoop").context("co-op")?)?;
    library(maps.get_mut("MnStPaulCapitolLibrary").context("library")?)?;
    cedar(maps.get_mut("MnDuluthBoatBuilder").context("builder")?)?;
    launch(
        maps.get_mut("MnDuluthHarborHouse")
            .context("harbor house")?,
    )?;
    meter(
        maps.get_mut("MnGrandRapidsSurveyDepot")
            .context("survey depot")?,
    )
}

fn invite(
    room: &mut MapModule,
    actor: &str,
    done: &str,
    scene: &str,
    mut steps: Vec<Value>,
) -> Result<()> {
    let old = script(room, actor)?;
    let talk_label = format!("{scene}Talk");
    let mut rows = vec![
        c("faceplayer", &[]),
        c("checkevent", &[done]),
        c("iftrue", &[&talk_label]),
    ];
    rows.append(&mut steps);
    let talk = std::mem::replace(old, rows);
    put(room, &talk_label, talk)?;
    put(
        room,
        &format!("{scene}Leave"),
        vec![c("closetext", &[]), c("sjump", &[&talk_label])],
    )
}

fn start(room: &mut MapModule, actor: &str, done: &str, scene: &str) -> Result<()> {
    invite(
        room,
        actor,
        done,
        scene,
        vec![c("opentext", &[]), c("sjump", &[scene])],
    )
}

struct Job {
    actor: &'static str,
    needs: &'static str,
    solved: &'static str,
    paid: &'static str,
    item: &'static str,
    cue: &'static str,
}

fn finish(room: &mut MapModule, job: Job, scene: &str) -> Result<()> {
    invite(
        room,
        job.actor,
        job.paid,
        scene,
        vec![
            c("checkevent", &[job.solved]),
            c("iftrue", &[&format!("{scene}Gift")]),
            c("opentext", &[]),
            c("checkevent", &[job.needs]),
            c("iffalse", &[&format!("{scene}Tip")]),
            c("sjump", &[scene]),
        ],
    )?;
    put(
        room,
        &format!("{scene}Tip"),
        vec![
            c("writetext", &[&format!("{scene}TipText")]),
            c("promptbutton", &[]),
            c("sjump", &[&format!("{scene}Leave")]),
        ],
    )?;
    put(
        room,
        &format!("{scene}Win"),
        vec![
            c("playsound", &[job.cue]),
            c("waitsfx", &[]),
            c("writetext", &[&format!("{scene}WinText")]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[job.solved]),
            c("sjump", &[&format!("{scene}Gift")]),
        ],
    )?;
    places::gift(room, &format!("{scene}Gift"), job.item, job.paid)
}

fn retry(room: &mut MapModule, scene: &str) -> Result<()> {
    put(
        room,
        &format!("{scene}Retry"),
        vec![
            c("writetext", &[&format!("{scene}RetryText")]),
            c("promptbutton", &[]),
            c("sjump", &[scene]),
        ],
    )
}

fn claim(room: &mut MapModule, label: &str, flag: &str) -> Result<()> {
    put(
        room,
        label,
        vec![
            c("setevent", &[flag]),
            c("closetext", &[]),
            c("jumptext", &[&format!("{label}Text")]),
        ],
    )
}

fn poster(room: &mut MapModule) -> Result<()> {
    start(room, "MN_MP_ARTSSTUDIO_HOST", POSTER, "MnPoster")?;
    choice(
        room,
        "MnPoster",
        "MnPosterText",
        &[
            ("COPPER SUN", "MnPosterSun"),
            ("GRAY RIVER", "MnPosterRiver"),
            ("JUST TALK", "MnPosterLeave"),
        ],
        "MnPosterLeave",
    )?;
    claim(room, "MnPosterRiver", POSTER)?;
    claim(room, "MnPosterSun", POSTER)?;
    script(room, "MnPosterSun")?.insert(0, c("setevent", &[SUN]));
    Ok(())
}

// The fifth bar echoes the player's design. Each sound has a written cue.
fn encore(room: &mut MapModule) -> Result<()> {
    finish(
        room,
        Job {
            actor: "MN_MP_MUSICROOM_HOST",
            needs: POSTER,
            solved: SONG,
            paid: SONG_PAID,
            item: "MYSTERYBERRY",
            cue: "SFX_ENCORE",
        },
        "MnEncore",
    )?;
    put(
        room,
        "MnEncore",
        vec![
            c("checkevent", &[SUN]),
            c("iftrue", &["MnSunBeat"]),
            c("sjump", &["MnRiverBeat"]),
        ],
    )?;
    for (intro, label, sun) in [
        ("MnSunBeat", "MnSunEcho", true),
        ("MnRiverBeat", "MnRiverEcho", false),
    ] {
        let mut beats = Vec::new();
        for high in [sun, !sun, sun] {
            let sound = if high { "SFX_GLASS_TING" } else { "SFX_STOMP" };
            beats.extend([c("playsound", &[sound]), c("waitsfx", &[])]);
        }
        beats.push(c("sjump", &[label]));
        put(room, intro, beats)?;
        let (a, b) = if sun {
            ("MnEncoreWin", "MnEncoreRetry")
        } else {
            ("MnEncoreRetry", "MnEncoreWin")
        };
        choice(
            room,
            label,
            &format!("{label}Text"),
            &[
                ("HIGH LOW HIGH", a),
                ("LOW HIGH LOW", b),
                ("PLAY AGAIN", intro),
                ("JUST TALK", "MnEncoreLeave"),
            ],
            "MnEncoreLeave",
        )?;
    }
    retry(room, "MnEncore")
}

fn rubbing(room: &mut MapModule) -> Result<()> {
    start(room, "MN_SPX_BOATCOOP_HOST", TOOL, "MnCoop")?;
    choice(
        room,
        "MnCoop",
        "MnCoopText",
        &[
            ("TRACE THE NAME", "MnCoopTrace"),
            ("JUST TALK", "MnCoopLeave"),
        ],
        "MnCoopLeave",
    )?;
    claim(room, "MnCoopTrace", TOOL)
}

fn library(room: &mut MapModule) -> Result<()> {
    finish(
        room,
        Job {
            actor: "MN_SPX_CAPITOLLIBRARY_HOST",
            needs: TOOL,
            solved: BOOK,
            paid: BOOK_PAID,
            item: "ETHER",
            cue: "SFX_4_NOTE_DITTY",
        },
        "MnBook",
    )?;
    choice(
        room,
        "MnBook",
        "MnBookText",
        &[
            ("MIRROR", "MnBookRetry"),
            ("MINNOW", "MnBookWin"),
            ("WILLOW", "MnBookRetry"),
            ("JUST TALK", "MnBookLeave"),
        ],
        "MnBookLeave",
    )?;
    retry(room, "MnBook")
}

fn cedar(room: &mut MapModule) -> Result<()> {
    start(room, "MN_DL_INTERIOR_BOAT_APPRENTICE", RIB, "MnCedar")?;
    choice(
        room,
        "MnCedar",
        "MnCedarText",
        &[
            ("BEND IT DRY", "MnCedarRetry"),
            ("STEAM IT", "MnCedarBend"),
            ("JUST TALK", "MnCedarLeave"),
        ],
        "MnCedarLeave",
    )?;
    claim(room, "MnCedarBend", RIB)?;
    retry(room, "MnCedar")
}

fn launch(room: &mut MapModule) -> Result<()> {
    finish(
        room,
        Job {
            actor: "MnDuluthHarborHouse_MN_DULUTH_HARBOR_HOST",
            needs: RIB,
            solved: LAUNCH,
            paid: LAUNCH_PAID,
            item: "MAX_REPEL",
            cue: "SFX_BOAT",
        },
        "MnLaunch",
    )?;
    choice(
        room,
        "MnLaunch",
        "MnLaunchText",
        &[
            ("WEST SLIP", "MnLaunchRetry"),
            ("PUBLIC PIER", "MnLaunchWin"),
            ("JUST TALK", "MnLaunchLeave"),
        ],
        "MnLaunchLeave",
    )?;
    retry(room, "MnLaunch")
}

// The technician only takes the meter after a player accepts the handoff.
// Back delegates the reading to the technician, preserving the agreed handoff.
fn meter(room: &mut MapModule) -> Result<()> {
    let rows = script(room, "MN_DEPOT_RECIPIENT")?;
    let at = rows
        .iter()
        .position(|op| op == &c("writetext", &["MnGrandRapidsDepotReadText"]))
        .context("meter reading")?;
    ensure!(rows[..at].contains(&c("yesorno", &[])), "meter consent");
    rows.splice(
        at..at,
        [
            c("writetext", &["MnMeterDialsText"]),
            c("promptbutton", &[]),
            c("scall", &["MnMeter"]),
        ],
    );
    choice(
        room,
        "MnMeter",
        "MnMeterAskText",
        &[
            ("DAWN AND DUSK", "MnMeterTry"),
            ("DAWN AND NOON", "MnMeterMatch"),
            ("ASK THE TECH", "MnMeterShow"),
        ],
        "MnMeterShow",
    )?;
    for label in ["MnMeterTry", "MnMeterMatch", "MnMeterShow"] {
        let next = if label == "MnMeterTry" {
            c("sjump", &["MnMeter"])
        } else {
            c("end", &[])
        };
        put(
            room,
            label,
            vec![
                c("writetext", &[&format!("{label}Text")]),
                c("promptbutton", &[]),
                next,
            ],
        )?;
    }
    Ok(())
}
