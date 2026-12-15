//! The evidence follows the player. Visiting a place never counts as helping its people.

mod comparison;
mod departures;
mod leads;
mod returns;

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::dialogue;
use crate::{CompiledGamePack, northstar_lair_authoring};

const PROVEN: &str = "EVENT_MN_SURVEY_PROVEN";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
const READING: &str = "EVENT_MN_HEADWATERS_READING";
const RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const SKETCH: &str = "EVENT_MN_DISPATCH_NOTE";
const REED: &str = "EVENT_MN_REED_STPAUL_DEFEATED";
const DATE: &str = "EVENT_MN_DEEP_BORE_MANIFEST_READ";
const SERA: &str = "EVENT_MN_REED_WORKER_RELEASED";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Investigation {
    menus: BTreeMap<String, [String; 3]>,
    dialogue: Value,
}

pub(super) fn install(pack: &mut CompiledGamePack, source: &Value) -> Result<()> {
    let source = Investigation::deserialize(source).context("current investigation")?;
    northstar_lair_authoring::flag(pack, PROVEN)?;
    let pages = source.dialogue.as_object().context("investigation pages")?;
    for id in pages.keys() {
        let room = pack
            .data
            .maps
            .get_mut(id)
            .with_context(|| format!("missing {id}"))?;
        dialogue(room, &source.dialogue)?;
    }
    ensure!(
        pages.contains_key("MnBemidji")
            && pages.contains_key("MnLakeItasca")
            && source.menus.len() == 3,
        "missing comparison pages or choices"
    );
    comparison::install(pack, &source.menus)?;
    leads::install(pack)?;
    returns::install(pack)?;
    departures::install(pack)
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result, ensure};
    use serde::Deserialize;
    use serde_json::Value;

    use super::Investigation;
    use crate::authored_dialogue::{self, AuthoredDialoguePage};

    #[test]
    fn investigation_dialogue_and_choices_fit_the_native_windows() -> Result<()> {
        let source: Value =
            serde_json::from_str(include_str!("../../../../planning/minnesota/story.json"))?;
        let story = Investigation::deserialize(&source["current_investigation"])?;
        let maps = story
            .dialogue
            .as_object()
            .context("investigation dialogue")?;
        for (map, rows) in maps {
            for (label, pages) in rows.as_object().context("investigation labels")? {
                let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(pages.clone())?;
                authored_dialogue::compile(&pages).with_context(|| format!("{map}/{label}"))?;
            }
        }
        for (map, key) in [
            ("MnLakeItasca", "MnSurveyGauge"),
            ("MnBemidji", "MnSurveyCompare"),
            ("MnBemidji", "MnSurveyNumber"),
        ] {
            let labels = story.menus.get(key).context("comparison choices")?;
            ensure!(labels.iter().all(|s| !s.is_empty() && s.len() <= 15));
            let prompt = &maps[map][format!("{key}Text")];
            ensure!(prompt.as_array().is_some_and(|pages| pages.len() == 1));
        }
        Ok(())
    }
}
