//! Keep the verified archive and its save identity intact while updating Ivy's call.

use std::collections::BTreeMap;

use anyhow::Result;
use serde_json::Value;

use crate::GameDataSet;

const CLINIC: &str = "MnRochesterPokecenter1F";
const ENDING: &str = "MnLifeCutText";

impl GameDataSet {
    /// Update the text shared by all three rescue outcomes without touching
    /// the menu, the delivery event or the script cursor.
    ///
    /// # Errors
    /// Returns an error if the compiled dialogue cannot be indexed.
    pub fn materialize_clinic_rescue(&mut self) -> Result<()> {
        let Some(room) = self.maps.get_mut(CLINIC) else {
            return Ok(());
        };
        let [original, revised]: [Value; 2] =
            serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/clinic.json")))?;
        if room.scripts.get(ENDING) != Some(&original) {
            return Ok(());
        }
        let scripts = BTreeMap::from([(ENDING.to_owned(), revised)]);
        room.script_text_bodies
            .extend(crate::parse_script_text_bodies(CLINIC, &scripts)?);
        if self.map_scripts.get(ENDING) == Some(&original) {
            self.map_scripts.extend(scripts.clone());
        }
        room.scripts.extend(scripts);
        Ok(())
    }
}
