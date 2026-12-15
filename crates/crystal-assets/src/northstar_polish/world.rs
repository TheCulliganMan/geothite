//! Field skills, optional hall lessons and the dispatch investigation.

mod clues;
mod halls;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::minnesota_runtime_policy::CUT_MANUAL;
use crate::{CompiledGamePack, northstar_current};

pub(super) fn apply(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let rule = &pack.data.field_moves.cut;
    ensure!(
        rule.move_id == "CUT"
            && rule.badge.region == "johto"
            && rule.badge.index == 1
            && pack.data.item("HM_CUT")?.tmhm_move.as_deref() == Some("CUT"),
        "expected Prairie Badge and HM Cut"
    );
    ensure!(
        pack.data
            .story_event_script_constants
            .global
            .insert(CUT_MANUAL.into(), 1)
            .is_none(),
        "Cut manual already installed"
    );
    let dialogue = &story["polish_world_dialogue"];
    for id in dialogue.as_object().context("field dialogue")?.keys() {
        let room = pack
            .data
            .maps
            .get_mut(id)
            .with_context(|| format!("missing {id}"))?;
        northstar_current::dialogue(room, dialogue)?;
    }
    clues::install(pack)?;
    halls::install(pack)
}
