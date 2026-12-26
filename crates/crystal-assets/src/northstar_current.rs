//! The Returning Current campaign, installed on the verified Daybreak pair.

mod battles;
mod beacon_battles;
mod beacon_fair;
mod beacon_ice;
mod beacon_partners;
mod beacon_places;
mod beacon_streets;
mod beacon_trails;
#[cfg(test)]
mod beacon_training;
mod calls;
mod champion;
mod departures;
mod ecology;
mod field_battles;
mod field_gyms;
mod investigation;
mod neighborhoods;
mod places;
mod shores;
#[cfg(test)]
mod tests;

use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
pub(crate) use crate::runtime_script_authoring::{choice, put};
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, northstar_casey_field, northstar_friend,
    northstar_journey_revision, northstar_shore_roster_repair, northstar_story_revision,
};

/// Builds both Returning Current editions, including their Daybreak save lineage.
///
/// # Errors
/// Rejects unexpected parents, invalid dialogue or encounters, unsafe map edits,
/// or a difference between rebuilding the hosted overlay and updating it in place.
pub fn build_northstar_current(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota");
    let story: Value = serde_json::from_slice(&std::fs::read(root.join("story.json"))?)?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::DAYBREAK,
        32,
        northstar_friend::CURRENT,
        |pack| {
            northstar_casey_field::install(pack)?;
            investigation::install(pack, &story["current_investigation"])?;
            places::install(pack, &story["current_places"])?;
            battles::install(pack, &root, &story["current_battles"])?;
            ecology::install(pack, &root)?;
            champion::install(pack, &story["current_champion"])?;
            shores::install(pack, &story["current_shores"])?;
            departures::install(pack, &story["current_travel"])?;
            calls::install(pack, &story["current_calls"])?;
            publish(pack, standard.pack())
        },
    )
}

/// Builds both Beacon editions from the matching Returning Current archives.
///
/// # Errors
/// Rejects other parents, invalid dialogue or maps, and divergent hosted data.
pub fn build_northstar_beacon(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota");
    let story: Value = serde_json::from_slice(&std::fs::read(root.join("story.json"))?)?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::CURRENT_PAIR,
        33,
        northstar_friend::BEACON,
        |pack| {
            crate::northstar_control_faces::headquarters(pack)?;
            beacon_battles::install(pack, &root)?;
            ensure!(
                pack.data
                    .story_event_script_constants
                    .global
                    .insert(
                        crate::minnesota_runtime_policy::EXPEDITION_TRAINING.into(),
                        1
                    )
                    .is_none(),
                "expedition training already installed"
            );
            beacon_places::install(pack, &story)?;
            beacon_trails::install(pack, &story)?;
            beacon_partners::install(pack, &story["beacon_dialogue"])?;
            beacon_fair::install(pack, &story)?;
            beacon_streets::install(pack, &root)?;
            beacon_ice::install(pack, standard.pack(), &story, &root)?;
            field_battles::install(pack, &root)?;
            field_gyms::install(pack, &root)?;
            neighborhoods::install(pack)?;
            publish(pack, standard.pack())
        },
    )
}

// Several stories share the same towns. Publish each completed room once,
// rebuilding both script indexes and the split event tables from the final edits.
pub(crate) fn publish(pack: &mut CompiledGamePack, parent: &CompiledGamePack) -> Result<()> {
    let changed: Vec<_> = pack
        .data
        .maps
        .iter()
        .filter(|(id, room)| id.starts_with("Mn") && parent.data.maps.get(*id) != Some(*room))
        .map(|(id, _)| id.clone())
        .collect();
    for id in changed {
        let mut room = pack.data.maps[&id].clone();
        let scripts = &room.scripts;
        room.script_menu_definitions = crate::parse_script_menu_definitions(&id, scripts)?;
        room.script_vertical_menus =
            crate::parse_script_vertical_menus(&id, scripts, &room.script_menu_definitions)?;
        room.scripted_wild_battles = crate::parse_scripted_wild_battles(&id, scripts)?;
        northstar_shore_roster_repair::validate_visible_species(pack, &room)?;
        if let Some(old) = parent.data.maps.get(&id) {
            // Restore the original keys for removal from the split payload,
            // including any programs retired by this revision.
            pack.data.maps.insert(id.clone(), old.clone());
        }
        northstar_story_revision::publish(pack, room).with_context(|| format!("publish {id}"))?;
    }
    Ok(())
}

pub(crate) fn script<'a>(room: &'a mut MapModule, label: &str) -> Result<&'a mut Vec<Value>> {
    room.scripts
        .get_mut(label)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing {}/{label}", room.id))
}

pub(crate) fn dialogue(room: &mut MapModule, section: &Value) -> Result<()> {
    let labels = section[&room.id]
        .as_object()
        .with_context(|| format!("dialogue for {}", room.id))?;
    for (label, raw) in labels {
        ensure!(
            !room.scripts.contains_key(label) || room.script_text_bodies.contains_key(label),
            "cannot overwrite program {}/{label}",
            room.id
        );
        let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(raw.clone())?;
        let mut body =
            authored_dialogue::compile(&pages).with_context(|| format!("{}/{label}", room.id))?;
        if let Some(last) = room
            .scripts
            .get(label)
            .and_then(Value::as_array)
            .and_then(|ops| ops.last())
            && last["command"] == "prompt"
        {
            *body
                .as_array_mut()
                .and_then(|ops| ops.last_mut())
                .context("text terminator")? = last.clone();
        }
        room.scripts.insert(label.clone(), body);
    }
    Ok(())
}
