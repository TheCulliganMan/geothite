//! Boundary Basecamp's freight and waterworks levels. The lower rooms
//! share the Intake landmark, return music and indoor escape rules.
mod deep;
mod floor;
mod lift;
mod lower;
mod scripts;
mod sluice;
mod turbine;

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use super::art::pixels::Block;
use crate::GameDataSet;
use crate::minnesota_talk::street_homes::{resident, warp};
use crate::trainer_rematches::command as op;

const LIFT: &str = "MN_BOUNDARY_LIFT";
const SLUICE: &str = "MN_BOUNDARY_SLUICE";
const TURBINE: &str = "MN_BOUNDARY_TURBINE";
const SHELTER: &str = "MN_BOUNDARY_WATERS_SURVEY_SHELTER";
const INTAKE: &str = "MN_BOUNDARY_INTAKE";

struct Level {
    name: &'static str,
    id: &'static str,
    rows: &'static [&'static str],
    symbols: &'static [u8],
    draw: fn(u8) -> Option<Block>,
    floor_color: &'static str,
    warps: Vec<Value>,
    panels: &'static [(u16, u16, &'static str)],
    actors: &'static [(&'static str, &'static str, u16, u16)],
    callbacks: &'static [(&'static str, &'static str)],
}

pub(super) fn install(data: &mut GameDataSet, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    for room in [
        Level {
            name: "MnBoundaryLift",
            id: LIFT,
            rows: lift::ROWS,
            symbols: lift::SYMBOLS,
            draw: lift::draw,
            floor_color: "RGB 31,28,20, 23,21,17, 17,15,13, 6,6,9",
            warps: vec![
                warp(13, 19, SHELTER, 5),
                warp(13, 18, SHELTER, 5),
                warp(3, 3, SLUICE, 2),
                warp(3, 4, SLUICE, 2),
                warp(23, 3, TURBINE, 2),
                warp(23, 4, TURBINE, 2),
                warp(21, 3, lower::CISTERN, 2),
                warp(21, 4, lower::CISTERN, 2),
                warp(25, 3, lower::DOCKS, 4),
                warp(25, 4, lower::DOCKS, 4),
            ],
            panels: &[
                (22, 7, "MnBasinEastGate"),
                (23, 7, "MnBasinEastGate"),
                (23, 3, "MnBasinInterlock"),
                (25, 3, "MnBasinInterlock"),
            ],
            actors: &[
                ("MN_BASIN_GUARD", "SPRITE_ROCKET", 13, 14),
                ("MN_BASIN_WORKER", "SPRITE_SAILOR", 13, 10),
            ],
            callbacks: &[
                ("MAPCALLBACK_TILES", "MnBasinLiftTiles"),
                ("MAPCALLBACK_OBJECTS", "MnBasinLiftObjects"),
            ],
        },
        Level {
            name: "MnBoundarySluice",
            id: SLUICE,
            rows: sluice::ROWS,
            symbols: sluice::SYMBOLS,
            draw: sluice::draw,
            floor_color: "RGB 25,31,26, 17,24,21, 13,19,17, 4,6,9",
            warps: vec![warp(27, 19, LIFT, 4), warp(27, 18, LIFT, 4)],
            panels: &[(22, 5, "MnBasinValve"), (23, 5, "MnBasinValve")],
            actors: &[("MN_BASIN_FISH", "SPRITE_BARBELISK", 9, 11)],
            callbacks: &[
                ("MAPCALLBACK_TILES", "MnBasinSluiceTiles"),
                ("MAPCALLBACK_OBJECTS", "MnBasinSluiceObjects"),
            ],
        },
        Level {
            name: "MnBoundaryTurbine",
            id: TURBINE,
            rows: turbine::ROWS,
            symbols: turbine::SYMBOLS,
            draw: turbine::draw,
            floor_color: "RGB 28,30,31, 19,22,26, 13,16,21, 4,5,10",
            warps: vec![
                warp(3, 21, LIFT, 6),
                warp(3, 20, LIFT, 6),
                warp(25, 3, INTAKE, 2),
                warp(25, 4, INTAKE, 2),
                warp(3, 9, deep::FORK, 2),
                warp(3, 10, deep::FORK, 2),
            ],
            panels: &[],
            actors: &[("MN_BASIN_FOREMAN", "SPRITE_ROCKET", 21, 8)],
            callbacks: &[("MAPCALLBACK_OBJECTS", "MnBasinTurbineObjects")],
        },
    ] {
        install_level(data, files, room)?;
    }
    for room in lower::levels() {
        install_level(data, files, room)?;
    }
    scripts::install(&mut data.map_scripts);
    Ok(())
}

// Map numbers follow registration order within a group. Append these
// rooms only after every existing station and Basin floor has its ID.
pub(super) fn install_channels(
    data: &mut GameDataSet,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    for room in deep::levels() {
        install_level(data, files, room)?;
    }
    Ok(())
}

fn install_level(
    data: &mut GameDataSet,
    files: &mut BTreeMap<String, Vec<u8>>,
    room: Level,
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
        .and_then(|last| last.checked_add(1))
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
        events.push(op(
            "bg_event",
            &[&x.to_string(), &y.to_string(), "BGEVENT_UP", script],
        ));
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
