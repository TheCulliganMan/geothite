//! Dialogue edits for existing external packs. Preserve a custom or newer
//! script unless its map, label and original native text all match.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{GameDataSet, MapModule};

#[path = "boundary_landing.rs"]
pub(crate) mod boundary_landing;
#[path = "brainerd_streets.rs"]
mod brainerd_streets;
#[path = "city_challenges.rs"]
mod city_challenges;
#[path = "duluth_neighborhoods.rs"]
mod duluth_neighborhoods;
#[path = "glacier_home.rs"]
mod glacier_home;
#[path = "itasca_station.rs"]
mod itasca_station;
#[path = "kettle_trail.rs"]
mod kettle_trail;
#[path = "mankato_valley.rs"]
pub(crate) mod mankato_valley;
#[path = "neighborhood_homes.rs"]
pub(crate) mod neighborhood_homes;
#[path = "street_homes.rs"]
pub(crate) mod street_homes;
#[path = "late_routes/mod.rs"]
mod late_routes;
#[path = "district_landmarks.rs"]
mod district_landmarks;
#[path = "lake_prairie_polish.rs"]
mod lake_prairie_polish;
#[path = "league_lobby.rs"]
mod league_lobby;
#[path = "minneapolis_streets.rs"]
mod minneapolis_streets;
#[path = "mill_clinic.rs"]
mod mill_clinic;
#[path = "prairie_gift.rs"]
mod prairie_gift;
#[path = "st_cloud_neighborhoods.rs"]
mod st_cloud_neighborhoods;
#[path = "st_paul_fair_gate.rs"]
mod st_paul_fair_gate;
#[path = "st_paul_streets.rs"]
mod st_paul_streets;
#[path = "rose_walk.rs"]
mod rose_walk;
#[path = "stillroot_grove.rs"]
mod stillroot_grove;
#[path = "northern_towns.rs"]
pub(crate) mod northern_towns;
#[path = "town_neighbors.rs"]
mod town_neighbors;

// A walk-through gate replaces both map edges. Keep the serialized flags
// in the same order as the remaining live connections.
fn disconnect(room: &mut MapModule, target: &str) {
    let attrs = &mut room.attributes;
    attrs.connections.retain(|link| link.target_map != target);
    attrs.connection_flags = (!attrs.connections.is_empty()).then(|| {
        attrs.connections.iter()
            .map(|link| link.direction.to_ascii_uppercase())
            .collect::<Vec<_>>()
            .join(" | ")
    });
}

impl GameDataSet {
    /// Apply regional dialogue and visitors, returning the newly installed
    /// garden trainers and their portrait templates.
    ///
    /// # Errors
    /// Reports malformed room, script or encounter data.
    pub fn materialize_minnesota_talk(&mut self) -> Result<Vec<(String, String)>> {
        self.apply_minnesota_dialogue(include_bytes!(concat!(env!("OUT_DIR"), "/talk.json")))?;
        self.materialize_brainerd_streets()?;
        self.materialize_duluth_neighborhoods()?;
        self.materialize_glacier_home()?;
        self.materialize_mankato_valley()?;
        self.materialize_neighborhood_homes()?;
        self.materialize_league_lobby()?;
        self.materialize_mill_clinic()?;
        self.materialize_minneapolis_streets()?;
        self.materialize_st_cloud_neighborhoods()?;
        self.materialize_st_paul_streets()?;
        self.materialize_prairie_gift()?;
        let mut portraits = Vec::new();
        self.materialize_rose_walk(&mut portraits)?;
        self.materialize_city_challenges()?;
        self.materialize_town_neighbors()?;
        self.materialize_stillroot_grove()?;
        Ok(portraits)
    }

    // Mirror the live room into the split catalogs used for map loads and
    // exports, including any changed warp, coordinate event or script.
    fn publish_approach(&mut self, name: &str) -> Result<()> {
        let room = self.maps.get_mut(name).context("approach map")?;
        for (index, row) in room.map_event_section_commands.iter_mut().enumerate() {
            row.command_index = index;
        }
        let attributes = &room.attributes;
        self.map_attributes.insert(name.to_owned(), attributes.clone());
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            name,
            attributes.map_scripts_label.as_deref().context("approach scripts")?,
            attributes.map_events_label.as_deref().context("approach events")?,
            room,
        )?;
        let bytes = room.blocks.iter().copied().map(u8::try_from).collect::<Result<Vec<_>, _>>()?;
        let label = attributes.blocks_label.as_ref().context("approach blocks")?;
        self.map_blocks.insert(label.clone(), crate::encode_base64_bytes(&bytes));
        Ok(())
    }

    fn apply_minnesota_dialogue(&mut self, edits: &[u8]) -> Result<()> {
        let changes: BTreeMap<String, BTreeMap<String, (String, Value)>> =
            serde_json::from_slice(edits)?;
        for (map, entries) in changes {
            let Some(room) = self.maps.get_mut(&map) else {
                continue;
            };
            let mut scripts = BTreeMap::new();
            for (label, (expected, mut revised)) in entries {
                let Some(original) = room.scripts.get(&label) else {
                    continue;
                };
                let Some(body) = room.script_text_bodies.get(&label) else {
                    continue;
                };
                let mut hash = Sha256::new();
                for command in &body.commands {
                    hash.update(&command.command);
                    for arg in &command.args {
                        hash.update(arg);
                    }
                    hash.update([0]);
                }
                if format!("{:x}", hash.finalize()) != expected {
                    continue;
                }
                // Partner scenes start with a speaker prefix and a native nickname.
                // Keep the verified pack's variable and its empty-prefix sentinel.
                if let Some(name) = original.get(1).filter(|op| op["command"] == "text_ram") {
                    let lines = revised.as_array_mut().context("compiled dialogue")?;
                    ensure!(
                        lines[0]["args"][0].as_str().is_some_and(|s| s.ends_with("{name}\"")),
                        "missing partner name in {map}/{label}"
                    );
                    lines[0] = original[0].clone();
                    lines.insert(1, name.clone());
                }
                if self.map_scripts.get(&label) == Some(original) {
                    self.map_scripts.insert(label.clone(), revised.clone());
                }
                scripts.insert(label, revised);
            }
            if !scripts.is_empty() {
                room.script_text_bodies.extend(
                    crate::parse_script_text_bodies(&map, &scripts)
                        .with_context(|| format!("Minnesota dialogue in {map}"))?,
                );
                room.scripts.extend(scripts);
            }
        }
        Ok(())
    }
}
