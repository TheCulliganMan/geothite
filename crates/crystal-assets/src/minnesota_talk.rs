//! Dialogue edits for existing external packs. Preserve a custom or newer
//! script unless its map, label and original native text all match.
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::GameDataSet;

#[path = "city_challenges.rs"]
mod city_challenges;
#[path = "mill_clinic.rs"]
mod mill_clinic;
#[path = "prairie_gift.rs"]
mod prairie_gift;
#[path = "st_paul_fair_gate.rs"]
mod st_paul_fair_gate;
#[path = "st_paul_streets.rs"]
mod st_paul_streets;

impl GameDataSet {
    pub fn materialize_minnesota_talk(&mut self) -> Result<()> {
        self.apply_minnesota_dialogue(include_bytes!(concat!(env!("OUT_DIR"), "/talk.json")))?;
        self.materialize_mill_clinic()?;
        self.materialize_st_paul_streets()?;
        self.materialize_prairie_gift()?;
        self.materialize_city_challenges()
    }

    fn apply_minnesota_dialogue(&mut self, edits: &[u8]) -> Result<()> {
        let changes: BTreeMap<String, BTreeMap<String, (String, Value)>> =
            serde_json::from_slice(edits)?;
        for (map, entries) in changes {
            let Some(room) = self.maps.get_mut(&map) else {
                continue;
            };
            let mut scripts = BTreeMap::new();
            for (label, (expected, revised)) in entries {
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
