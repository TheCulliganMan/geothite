//! Optional stops on either side of the prairie. Install on the same
//! verified Shores data as the town trades, before the runtime snapshot.

mod detroit;
mod moorhead;
mod quests;

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde_json::Value;

use crate::GameDataSet;
use crate::authored_dialogue::{AuthoredDialoguePage, compile};

const BITE: &str = "EVENT_MN_DETROIT_BITE";
const PIER: &str = "FISHGROUP_MN_DETROIT_PIER";

/// Credit the local catch on either a rod battle or a landed outing fish.
/// Releasing the fish on its catch card still counts. Choosing to battle
/// from the same card rewrites only the same Boolean.
pub fn record_pier_landing(state: &mut crystal_core::state::GameState, group: &str) {
    if group == PIER {
        state.flags.event_flags.insert(BITE.into(), true);
        quests::record_course_catch(state);
    }
}

type Scripts = BTreeMap<String, Value>;

impl GameDataSet {
    /// Make the Red River press and Detroit Lakes fishing lessons available
    /// without moving an object or changing an existing event identity.
    ///
    /// # Errors
    /// Returns an error for an invalid local rod table, recipe or script.
    pub fn materialize_western_towns(&mut self) -> Result<()> {
        moorhead::install(self)?;
        detroit::install(self)?;
        self.western_signs()
    }

    fn western_signs(&mut self) -> Result<()> {
        for (map, label, lines) in [
            (
                "MnR15C00R00",
                "MN_R15_SIGN_01Text",
                &[
                    "DETROIT LAKES west",
                    "BRAINERD east",
                    "ICE BEAM lessons",
                    "at the lake!",
                ][..],
            ),
            (
                "MnR16C00R00",
                "MN_R16_SIGN_MOORHEADText",
                &[
                    "West to MOORHEAD",
                    "APRICORN PRESS",
                    "East to the pier",
                    "in DETROIT LAKES.",
                ][..],
            ),
            (
                "MnR16C01R00",
                "MN_R16_SIGN_SEEDText",
                &[
                    "PRAIRIE RUN",
                    "Beat LYLE, JUNE",
                    "and FINCH. Claim",
                    "a NUGGET by the",
                    "MOORHEAD MART.",
                    "APRICORN PRESS",
                    "south of the MART.",
                ][..],
            ),
        ] {
            let Some(room) = self.maps.get_mut(map) else {
                continue;
            };
            if !room.scripts.contains_key(label) {
                continue;
            }
            let mut edits = Scripts::new();
            text(&mut edits, label, lines)?;
            room.script_text_bodies
                .extend(crate::parse_script_text_bodies(map, &edits)?);
            self.map_scripts.extend(edits.clone());
            room.scripts.extend(edits);
        }
        Ok(())
    }

    fn install_town_scripts(&mut self, map: &str, edits: Scripts) -> Result<()> {
        let room = self.maps.get_mut(map).context("missing western town")?;
        // The signs and speakers keep their labels. Replace their old text
        // and control rows too, or a stale jump can bypass the service.
        room.script_text_commands
            .retain(|cmd| !edits.contains_key(&cmd.source_script));
        room.script_flag_commands
            .retain(|cmd| !edits.contains_key(&cmd.source_script));
        room.script_text_commands
            .extend(crate::parse_script_text_commands(map, &edits)?);
        room.script_text_bodies
            .extend(crate::parse_script_text_bodies(map, &edits)?);
        room.script_flag_commands
            .extend(crate::parse_script_flag_commands(map, &edits)?);
        room.script_object_commands
            .extend(crate::parse_script_object_commands(map, &edits)?);
        room.script_item_grants
            .extend(crate::parse_script_item_grants(map, &edits)?);
        let (checks, takes) = crate::parse_script_item_accesses(map, &edits)?;
        room.script_item_checks.extend(checks);
        room.script_item_takes.extend(takes);
        room.script_shop_commands
            .extend(crate::parse_script_shop_commands(map, &edits)?);
        room.script_variable_commands
            .extend(crate::parse_script_variable_commands(map, &edits)?);
        room.script_runtime_commands
            .extend(crate::parse_script_runtime_commands(map, &edits)?);
        let menus = crate::parse_script_menu_definitions(map, &edits)?;
        room.script_vertical_menus
            .extend(crate::parse_script_vertical_menus(map, &edits, &menus)?);
        room.script_menu_definitions.extend(menus);
        self.map_scripts.extend(edits.clone());
        room.scripts.extend(edits);
        // Resolve branches against the complete room, including the original
        // high-water and observation conversations.
        room.script_control_commands = crate::parse_script_control_commands(map, &room.scripts)?;
        Ok(())
    }
}

fn text(scripts: &mut Scripts, label: &str, lines: &[&str]) -> Result<()> {
    let pages = lines
        .chunks(2)
        .map(|pair| AuthoredDialoguePage {
            lines: pair.iter().map(|s| (*s).to_owned()).collect(),
        })
        .collect::<Vec<_>>();
    let body = compile(&pages).with_context(|| format!("town dialogue {label}"))?;
    scripts.insert(label.into(), body);
    Ok(())
}
