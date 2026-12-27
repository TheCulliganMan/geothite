//! Small, authored opening beats. This runtime-only text overlay deliberately
//! preserves all script bodies, flags, map geometry, gifts and party mechanics.
use crate::{
    GameDataSet,
    authored_dialogue::{AuthoredDialoguePage, compile},
};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

const SOURCE: &str =
    include_str!("../../../planning/minnesota/revisions/opening-quality/dialogue.json");

impl GameDataSet {
    pub fn materialize_northstar_opening_quality(&mut self) -> Result<()> {
        let rooms: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>> =
            serde_json::from_str(SOURCE)?;
        for (id, labels) in rooms {
            let room = self
                .maps
                .get_mut(&id)
                .with_context(|| format!("opening room {id}"))?;
            for (label, pages) in labels {
                ensure!(
                    room.scripts.contains_key(&label),
                    "missing opening dialogue {id}/{label}"
                );
                let raw = compile(&pages).with_context(|| format!("opening pages {id}/{label}"))?;
                let isolated = BTreeMap::from([(label.clone(), raw.clone())]);
                let compiled = crate::parse_script_text_bodies(&id, &isolated)?;
                ensure!(
                    compiled.contains_key(&label),
                    "uncompiled opening dialogue {label}"
                );
                room.scripts.insert(label.clone(), raw.clone());
                room.script_text_bodies.extend(compiled);
                self.map_scripts.insert(label, raw);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_quality_dialogue_fits_native_lcd() {
        let rooms: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>> =
            serde_json::from_str(SOURCE).unwrap();
        for (id, labels) in rooms {
            for (label, pages) in labels {
                compile(&pages).unwrap_or_else(|e| panic!("{id}/{label}: {e}"));
            }
        }
    }
}
