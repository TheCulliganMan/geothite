//! Floorplans for the Voyageurs glacier and Granite Den.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::CompiledGamePack;
use crate::northstar_cave_design::Cave;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IceRooms {
    schema_version: u8,
    rooms: Vec<Cave>,
}

pub(super) fn install(
    pack: &mut CompiledGamePack,
    root: &Path,
    story: &Value,
) -> Result<Vec<(String, [u16; 2])>> {
    let mut arrivals = Vec::new();
    // Schema 3 stores the three inherited gym entrances alongside the cave
    // arrivals. Keep those entries tied to the parent's indexed doorways.
    for id in ["MnRochesterGym", "MnStPaulGym", "MnBrainerdGym"] {
        let room = pack.data.maps.get(id).context("inherited gym")?;
        let arrival = room
            .events
            .warps
            .iter()
            .find(|warp| warp.index == 3)
            .context("inherited gym entrance")?;
        arrivals.push((id.to_owned(), [arrival.x, arrival.y]));
    }
    // The inherited relay menus need their option records in both clients.
    let airworks = pack
        .data
        .maps
        .get_mut("MnStCloudGym")
        .context("St. Cloud Gym")?;
    airworks.script_menu_definitions =
        crate::parse_script_menu_definitions(&airworks.id, &airworks.scripts)?;
    airworks.script_vertical_menus = crate::parse_script_vertical_menus(
        &airworks.id,
        &airworks.scripts,
        &airworks.script_menu_definitions,
    )?;
    ensure!(
        airworks.script_vertical_menus.len() == 4,
        "four published fan controls"
    );
    let source: IceRooms = serde_json::from_slice(&fs::read(
        root.join("caves/floorplans-20261117/rooms.json"),
    )?)?;
    ensure!(
        source.schema_version == 1
            && source.rooms.len() == 2
            && source
                .rooms
                .iter()
                .map(|r| r.id.as_str())
                .collect::<BTreeSet<_>>()
                == BTreeSet::from(["MnVoyageursIce1F", "MnVoyageursIceB1F"]),
        "two Voyageurs ice floors required"
    );
    let granite: Cave = serde_json::from_slice(&fs::read(
        root.join("caves/floorplans-20261117/granite-den.json"),
    )?)?;
    ensure!(
        granite.id == "MnR17Cave1F" && granite.dimensions_metatiles == [12, 9],
        "Granite Den floorplan and extent"
    );
    for cave in source.rooms.into_iter().chain([granite]) {
        let mut room = pack
            .data
            .maps
            .get(&cave.id)
            .context("installed regional cavern")?
            .clone();
        ensure!(
            room.attributes.tileset_name == cave.tileset
                && crate::northstar_cave_overhaul::preimage(&room)? == cave.preimage_sha256,
            "cavern source preimage differs: {}",
            cave.id
        );
        if cave.id != "MnR17Cave1F" {
            ensure!(
                [room.attributes.width, room.attributes.height] == cave.dimensions_metatiles,
                "retain the linked ice floors' bounds"
            );
        }
        [room.attributes.width, room.attributes.height] = cave.dimensions_metatiles;
        room.blocks = cave.blocks()?;
        crate::northstar_cave_overhaul::validate_native_art(pack, &room)?;
        for (id, tile) in &cave.actor_positions {
            let actor = room
                .objects
                .iter_mut()
                .find(|a| a.object_identifier.as_ref() == Some(id))
                .context("retained cavern actor")?;
            [actor.x, actor.y] = *tile;
        }
        for cache in &cave.hidden_items {
            let event = room
                .events
                .bg_events
                .iter_mut()
                .find(|e| e.script == cache.id && e.event_type == "BGEVENT_ITEM")
                .context("retained cavern cache")?;
            ensure!(room.script_field_pickups.iter().any(|p|p.source_script==cache.id && p.item_id.as_ref()==Some(&cache.item)), "retained cavern reward receipt");
            [event.x, event.y] = cache.tile;
        }
        if let Some(labels) = story["floorplan_revision"]["cave_dialogue"][&room.id].as_object() {
            for (label, raw) in labels {
                ensure!(
                    room.script_text_bodies.contains_key(label)
                        && room
                            .scripts
                            .get(label)
                            .is_some_and(|text| text.as_array().is_some_and(|cmds| cmds
                                .iter()
                                .all(|c| matches!(
                                    c["command"].as_str(),
                                    Some("text" | "line" | "para" | "cont" | "done")
                                )))),
                    "retained plain room text {label}"
                );
                let pages: Vec<crate::authored_dialogue::AuthoredDialoguePage> =
                    serde_json::from_value(raw.clone())?;
                room.scripts
                    .insert(label.to_owned(), crate::authored_dialogue::compile(&pages)?);
            }
        }
        crate::northstar_cave_geometry::validate(pack, &room, &cave)
            .with_context(|| format!("cavern route in {}", room.id))?;
        crate::northstar_story_revision::publish(pack, room)?;
        arrivals.push((cave.id, cave.arrival));
    }
    Ok(arrivals)
}
