//! Bind the existing cabin conversation to Adena in installed packs.
use std::collections::BTreeMap;

use anyhow::Result;
use serde::Deserialize;
use serde_json::Value;

use super::{ADENA, HOUSE};
use crate::{GameDataSet, minnesota_native_npc};

const SPRITE: &str = "SPRITE_MN_CABIN_ADENA";

#[derive(Deserialize)]
struct Art {
    palette_rgb555: [u16; 4],
    frames: Value,
}

fn field_art() -> Result<BTreeMap<String, Vec<u8>>> {
    let art: Art = serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/adena.json")))?;
    minnesota_native_npc::compile_field(
        "mn_cabin_adena",
        &art.palette_rgb555,
        &art.frames.to_string(),
    )
}

fn update_events(events: &mut Value) {
    if let Some(rows) = events.as_array_mut() {
        for row in rows {
            if row["command"] == "object_event" && row["args"][11] == ADENA {
                row["args"][2] = SPRITE.into();
            }
        }
    }
}

impl GameDataSet {
    /// Update only the original guest. Keep object IDs, movement, event flags,
    /// dialogue labels and saved script positions intact.
    ///
    /// # Errors
    /// Returns an error if the authored field bank or dialogue cannot be decoded.
    pub fn materialize_cabin_guest(&mut self, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
        let Some(room) = self.maps.get_mut(HOUSE) else {
            return Ok(());
        };
        let Some(actor) = room.objects.iter_mut().find(|actor| actor.script == ADENA) else {
            return Ok(());
        };
        if actor.sprite != "SPRITE_POKEFAN_M" {
            return Ok(());
        }
        files.extend(field_art()?);
        self.sprite_palette_defaults.insert(SPRITE.into(), 0);
        actor.sprite = SPRITE.into();
        actor.sprite_has_facings = true;
        self.npcs.insert(HOUSE.into(), serde_json::to_value(&room.objects)?);
        for event in &mut room.map_event_section_commands {
            if event.command == "object_event" && event.args.get(11).is_some_and(|s| s == ADENA) {
                event.args[2] = SPRITE.into();
            }
        }
        if let Some(label) = &room.attributes.map_events_label {
            if let Some(events) = room.scripts.get_mut(label) {
                update_events(events);
            }
            if let Some(events) = self.map_scripts.get_mut(label) {
                update_events(events);
            }
        }
        let scripts: BTreeMap<String, Value> =
            serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/adena_text.json")))?;
        room.script_text_bodies.extend(crate::parse_script_text_bodies(HOUSE, &scripts)?);
        self.map_scripts.extend(scripts.clone());
        room.scripts.extend(scripts);
        Ok(())
    }
}
