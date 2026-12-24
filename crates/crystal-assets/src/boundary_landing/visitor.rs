//! The public visitor hall shares Ely's supplies and standard healing.
//! It does not register a League run or set a new blackout point.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::super::street_homes::{blocks, resident, warp};
use super::{CENTER, CENTER_ID, HALL, LANDING};
use crate::GameDataSet;
use crate::trainer_rematches::command;

pub(super) fn install(data: &mut GameDataSet, text: &BTreeMap<String, Value>) -> Result<()> {
    let route = &data.maps[LANDING].attributes;
    let mut attrs = data.maps["MnLeagueLobby"].attributes.clone();
    let scripts = format!("{CENTER}_MapScripts");
    let events = format!("{CENTER}_MapEvents");
    let bank = format!("{CENTER}_Blocks");
    attrs.width = HALL[0].len() as u16;
    attrs.height = HALL.len() as u16;
    attrs.environment = Some("GATE".into());
    attrs
        .map_group_constant
        .clone_from(&route.map_group_constant);
    attrs.location.clone_from(&route.location);
    attrs.music.clone_from(&route.music);
    attrs.map_constant = Some(CENTER_ID.into());
    attrs.blocks_label = Some(bank.clone());
    attrs.map_scripts_label = Some(scripts.clone());
    attrs.map_events_label = Some(events.clone());

    let mut meta = data.runtime_map_metadata[LANDING].clone();
    meta.map_id = data
        .runtime_map_metadata
        .values()
        .filter(|m| m.group_id == meta.group_id)
        .map(|m| m.map_id)
        .max()
        .and_then(|id| id.checked_add(1))
        .context("Boundary Waters map group full")?;
    meta.name = CENTER.into();
    meta.constant = CENTER_ID.into();
    meta.width = attrs.width;
    meta.height = attrs.height;
    meta.environment = attrs
        .environment
        .clone()
        .context("visitor hall environment")?;
    meta.phone_service = attrs.phone_service;
    data.runtime_map_metadata.insert(CENTER_ID.into(), meta);
    data.map_dimensions.insert(
        CENTER_ID.into(),
        json!({"width": attrs.width, "height": attrs.height}),
    );
    data.map_attributes.insert(CENTER.into(), attrs);
    data.map_blocks.insert(bank, blocks(HALL.as_flattened())?);
    if let Some(landmark) = data
        .pokegear_landmarks
        .map_to_landmark
        .get(LANDING)
        .cloned()
    {
        data.pokegear_landmarks
            .map_to_landmark
            .insert(CENTER.into(), landmark);
    }

    data.map_scripts.insert(
        scripts,
        json!([
            command("def_scene_scripts", &[]),
            command("def_callbacks", &[]),
        ]),
    );
    data.map_scripts.insert(
        "MnBoundaryVisitorNurse".into(),
        json!([command("jumpstd", &["PokecenterNurseScript"])]),
    );
    data.map_scripts.insert(
        "MnBoundaryVisitorClerk".into(),
        json!([
            command("faceplayer", &[]),
            command("opentext", &[]),
            command("pokemart", &["MARTTYPE_STANDARD", "MART_MN_ELY"]),
            command("closetext", &[]),
            command("end", &[]),
        ]),
    );
    for (script, op) in [
        ("MnBoundaryWelcome", "jumptextfaceplayer"),
        ("MnBoundaryPaddler", "jumptextfaceplayer"),
        ("MnBoundaryHiker", "jumptextfaceplayer"),
        ("MnBoundaryLakeChart", "jumptext"),
        ("MnBoundaryCanoeRack", "jumptext"),
    ] {
        let label = format!("{script}Text");
        data.map_scripts
            .insert(script.into(), json!([command(op, &[&label])]));
        data.map_scripts.insert(label.clone(), text[&label].clone());
    }

    // The double carpet and the dry tiles just inside it are separate warp
    // pairs. Stepping back out always returns to the same side of the walk.
    let mut rows = vec![
        command("db", &["0", "0"]),
        command("def_warp_events", &[]),
        warp(11, 17, LANDING, 3),
        warp(12, 17, LANDING, 4),
        warp(11, 16, LANDING, 3),
        warp(12, 16, LANDING, 4),
        command("def_coord_events", &[]),
        command("def_bg_events", &[]),
        command(
            "bg_event",
            &["4", "11", "BGEVENT_READ", "MnBoundaryLakeChart"],
        ),
        command(
            "bg_event",
            &["19", "11", "BGEVENT_READ", "MnBoundaryCanoeRack"],
        ),
        command("def_object_events", &[]),
    ];
    let mut people = Vec::new();
    for (name, sprite, at, facing) in [
        ("MnBoundaryVisitorNurse", "SPRITE_NURSE", (4, 6), "DOWN"),
        ("MnBoundaryWelcome", "SPRITE_OFFICER", (11, 6), "DOWN"),
        ("MnBoundaryVisitorClerk", "SPRITE_CLERK", (19, 6), "DOWN"),
        ("MnBoundaryPaddler", "SPRITE_FISHER", (6, 13), "UP"),
        ("MnBoundaryHiker", "SPRITE_LASS", (17, 13), "RIGHT"),
    ] {
        let (person, event) = resident(name, sprite, at, facing);
        people.push(person);
        rows.push(event);
    }
    data.map_scripts.insert(events, Value::Array(rows));
    data.npcs.insert(CENTER.into(), json!(people));
    let room = data.assemble_map_module_from_compiled_payloads(CENTER)?;
    data.maps.insert(CENTER.into(), room);
    Ok(())
}
