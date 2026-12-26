//! Boundary Basecamp's freight and waterworks levels. The lower rooms
//! share the Intake landmark, return music and indoor escape rules.
mod crossing;
mod floor;
mod landing;
mod reservoir;
mod scenery;
mod scripts;

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use super::art::pixels::Block;
use crate::GameDataSet;
use crate::minnesota_talk::street_homes::resident;
use crate::trainer_rematches::command as op;

const LANDING: &str = "MN_BOUNDARY_LANDING";
const RESERVOIR: &str = "MN_BOUNDARY_RESERVOIR";
const CROSSING: &str = "MN_BOUNDARY_CROSSING";
const SHELTER: &str = "MN_BOUNDARY_WATERS_SURVEY_SHELTER";
const INTAKE: &str = "MN_BOUNDARY_INTAKE";

struct Level {
    name: &'static str,
    id: &'static str,
    rows: &'static [&'static str],
    symbols: &'static [u8],
    draw: fn(u8) -> Option<Block>,
    ramps: [&'static str; 8],
    warps: Vec<Value>,
    panels: &'static [(u16, u16, &'static str)],
    actors: &'static [(&'static str, &'static str, u16, u16)],
    callbacks: &'static [(&'static str, &'static str)],
}

pub(super) fn install(data: &mut GameDataSet, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    // Older releases registered six floors here. Keep the following
    // radio rooms at their original indices even in a shared map group.
    for (room, step) in [
        (landing::level(), 1),
        (reservoir::level(), 1),
        (crossing::level(), 4),
    ] {
        install_level(data, files, room, step)?;
    }
    scripts::install(&mut data.map_scripts);
    Ok(())
}

fn install_level(
    data: &mut GameDataSet,
    files: &mut BTreeMap<String, Vec<u8>>,
    room: Level,
    step: u16,
) -> Result<()> {
    let name = room.name;
    ensure!(!data.map_attributes.contains_key(name), "occupied {name}");
    let width = u16::try_from(room.rows[0].len())?;
    let height = u16::try_from(room.rows.len())?;
    let bank = room.id.to_ascii_lowercase();
    let blocks = floor::install(data, files, &room, &bank)?;
    let mut attrs = data.maps["MnBoundaryIntake"].attributes.clone();
    attrs.map_constant = Some(room.id.into());
    attrs.tileset_name = bank;
    attrs.width = width;
    attrs.height = height;
    attrs.border_block = 0;
    let tiles = format!("{name}_Blocks");
    let programs = format!("{name}_MapScripts");
    let triggers = format!("{name}_MapEvents");
    attrs.blocks_label = Some(tiles.clone());
    attrs.map_events_label = Some(triggers.clone());
    attrs.map_scripts_label = Some(programs.clone());
    let mut meta = data
        .runtime_map_metadata
        .get(INTAKE)
        .context("intake metadata")?
        .clone();
    meta.map_id = data
        .runtime_map_metadata
        .values()
        .filter(|m| m.group_id == meta.group_id)
        .map(|m| m.map_id)
        .max()
        .and_then(|last| last.checked_add(step))
        .context("Boundary map capacity")?;
    meta.name = name.into();
    meta.constant = room.id.into();
    meta.width = width;
    meta.height = height;
    data.runtime_map_metadata.insert(room.id.into(), meta);
    data.map_attributes.insert(name.into(), attrs);
    data.map_dimensions
        .insert(room.id.into(), json!({ "width": width, "height": height }));
    data.map_blocks
        .insert(tiles, crate::encode_base64_bytes(&blocks));
    if let Some(mark) = data
        .pokegear_landmarks
        .map_to_landmark
        .get("MnBoundaryIntake")
        .cloned()
    {
        data.pokegear_landmarks
            .map_to_landmark
            .insert(name.into(), mark);
    }
    let mut events = vec![op("db", &["0", "0"]), op("def_warp_events", &[])];
    events.extend(room.warps);
    events.extend([op("def_coord_events", &[]), op("def_bg_events", &[])]);
    for &(x, y, script) in room.panels {
        // Signs and machines occupy a full 2x2 metatile. Both listed
        // bottom quadrants and both upper quadrants can be inspected
        // from any accessible side. This does not change collision or
        // prerequisites; it eliminates the hidden facing/pixel puzzle.
        for face_y in [y, y - 1] {
            events.push(op(
                "bg_event",
                &[&x.to_string(), &face_y.to_string(), "BGEVENT_READ", script],
            ));
        }
    }
    events.push(op("def_object_events", &[]));
    let mut cast = Vec::new();
    for &(script, sprite, x, y) in room.actors {
        let (actor, event) = resident(script, sprite, (x, y), "DOWN");
        cast.push(actor);
        events.push(event);
    }
    let mut init = vec![op("def_scene_scripts", &[]), op("def_callbacks", &[])];
    for &(kind, label) in room.callbacks {
        init.push(op("callback", &[kind, label]));
    }
    data.map_scripts.insert(triggers, Value::Array(events));
    data.map_scripts.insert(programs, Value::Array(init));
    data.npcs.insert(name.into(), serde_json::to_value(cast)?);
    Ok(())
}
