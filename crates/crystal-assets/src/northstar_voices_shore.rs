//! Accept the evidence described by the rangers, lodge host and union recorder.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, northstar_rival_arc, northstar_story_revision};

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let mut trail = northstar_rival_arc::map(pack, "MnR19C00R00")?;
    observations(&mut trail, "MN_R19_PRAIRIE_WALKER", &["PRAIRIE"])?;
    observations(&mut trail, "MN_R19_OAK_READER", &["PINE", "WETLAND"])?;
    northstar_story_revision::publish(pack, trail)?;

    let mut lodge = northstar_rival_arc::map(pack, "MnMothlightLodge")?;
    find_cake(&mut lodge)?;
    northstar_story_revision::publish(pack, lodge)?;

    let mut hall = northstar_rival_arc::map(pack, "MnDuluthUnionHall2F")?;
    accept_crew_list(&mut hall)?;
    northstar_story_revision::publish(pack, hall)
}

// Learn each fact either in conversation or at the original observation site.
// Reuse the site's event so a mixed route and a return visit count identically.
fn observations(room: &mut MapModule, speaker: &str, sites: &[&str]) -> Result<()> {
    let text = format!("{speaker}Text");
    let mut reply = vec![
        command("faceplayer", &[]),
        command("opentext", &[]),
        command("writetext", &[&text]),
        command("waitbutton", &[]),
        command("closetext", &[]),
    ];
    for site in sites {
        let label = format!("MN_R19_OBSERVE_{site}");
        let credit = room
            .scripts
            .get(&label)
            .and_then(Value::as_array)
            .and_then(|steps| steps.iter().find(|step| step["command"] == "setevent"))
            .with_context(|| format!("missing credit for {label}"))?;
        reply.push(credit.clone());
    }
    reply.push(command("end", &[]));
    let script = room
        .scripts
        .get_mut(speaker)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing Route 19 speaker {speaker}"))?;
    ensure!(
        *script == [command("jumptextfaceplayer", &[&text])],
        "unexpected Route 19 conversation {speaker}"
    );
    *script = reply;
    Ok(())
}

// The cookbook and the shelf share the same discovery. Marnie still handles the
// one-time reward, including a full Pack.
fn find_cake(room: &mut MapModule) -> Result<()> {
    let book = room
        .scripts
        .get_mut("MnMothlightBook")
        .and_then(Value::as_array_mut)
        .context("lodge cookbook")?;
    ensure!(
        *book == [command("jumptext", &["MnMothlightBookText"])],
        "unexpected lodge cookbook"
    );
    *book = vec![
        command("opentext", &[]),
        command("writetext", &["MnMothlightBookText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("sjump", &["MnMothlightFindCake"]),
    ];
    Ok(())
}

// The warehouse can hand out the list before the player visits Union Hall.
// Keep the list requirement and the separate book entry and Ether receipts.
fn accept_crew_list(room: &mut MapModule) -> Result<()> {
    const MISSING: &str = "MN_DULUTH_X_UNIONHALL_F2_HOSTInteriorNeed";
    let recorder = room
        .scripts
        .get_mut("MN_DULUTH_X_UNIONHALL_F2_HOST")
        .and_then(Value::as_array_mut)
        .context("Union Hall recorder")?;
    let checks = [
        command("checkevent", &["EVENT_MN_INTERIOR_UNION_WELCOME"]),
        command("iffalse", &[MISSING]),
        command("checkevent", &["EVENT_MN_INTERIOR_SHIFT_NAMES"]),
        command("iffalse", &[MISSING]),
    ];
    let at = recorder
        .windows(checks.len())
        .position(|steps| steps == checks)
        .context("expected Union Hall welcome and crew list checks")?;
    recorder.drain(at..at + 2);
    Ok(())
}
