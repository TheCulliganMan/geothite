//! The house stays open to everyone. Only a conversation with Ryan after
//! entering the Hall of Fame can route into the optional six-partner match.
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use crystal_core::state::GameState;
use crystal_core::world::session::{OverworldInteraction, OverworldInteractionTarget};
use serde_json::{Value, json};

use crate::GameDataSet;
use crate::trainer_rematches::{command, win_key};

#[path = "team.rs"]
mod team;
pub(crate) use team::{apply_training, prior_opponent};

#[path = "tactics.rs"]
mod tactics;
pub(crate) use tactics::{anticipate_reply, position_value, restore_margin, switch_margin};

pub(crate) const TRAINER: &str = "MN_RYAN_FINAL";
const HOUSE: &str = "MnRyansHouse";
const CHALLENGE: &str = "MnRyanChallenge";
const RETURN: &str = "MnRyanAgain";
const BATTLE: &str = "MnRyanBattle";
const WAIT: &str = "MnRyanWait";
const GUEST: &str = "MnRyanWitness";
const ADENA: &str = "MN_SMALL_INTERIOR_RYAN_CABIN_GUEST";

#[path = "adena.rs"]
mod adena;

pub(crate) fn unlocked(state: &GameState) -> bool {
    state.hall_of_fame.count > 0 || !state.hall_of_fame.entries.is_empty()
}

impl GameDataSet {
    /// Adds the challenge to the assembled runtime room when the verified
    /// pack supplies Ryan, the League and all six regional partners. Original
    /// object IDs, script cursors, save identity and exits stay in place.
    ///
    /// # Errors
    /// Returns an error if the encounter cannot be indexed as native scripts.
    pub fn materialize_ryan_challenge(&mut self) -> Result<()> {
        if self.trainers.get(TRAINER).is_some()
            || !self.maps.get(HOUSE).is_some_and(|room| {
                room.scripts.contains_key("MN_RYAN") && room.scripts.contains_key("MN_RYANText")
            })
        {
            return Ok(());
        }
        let Some(trainer) = team::trainer(self) else {
            return Ok(());
        };
        let mut scripts: BTreeMap<String, Value> =
            serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/ryan.json")))?;
        for (label, line) in [(CHALLENGE, "MnRyanChampionText"), (RETURN, "MnRyanReturnText")] {
            scripts.insert(
                label.into(),
                json!([
                    command("faceplayer", &[]),
                    command("opentext", &[]),
                    command("writetext", &[line]),
                    command("yesorno", &[]),
                    command("iffalse", &[WAIT]),
                    command("sjump", &[BATTLE]),
                ]),
            );
        }
        scripts.insert(
            WAIT.into(),
            json!([
                command("writetext", &["MnRyanWaitText"]),
                command("waitbutton", &[]),
                command("closetext", &[]),
                command("end", &[]),
            ]),
        );
        scripts.insert(
            BATTLE.into(),
            json!([
                command("writetext", &["MnRyanHeelText"]),
                command("waitbutton", &[]),
                command("closetext", &[]),
                command("winlosstext", &["MnRyanWonText", "MnRyanLostText"]),
                command("loadtrainer", &[&trainer.trainer_class, TRAINER]),
                command("startbattle", &[]),
                command("reloadmapafterbattle", &[]),
                command("jumptextfaceplayer", &["MnRyanAfterText"]),
            ]),
        );
        scripts.insert(
            GUEST.into(),
            json!([command("jumptextfaceplayer", &["MnRyanWitnessText"])]),
        );

        // Index only the added scripts. The existing welcome uses the same
        // label so a save taken during the conversation can still resume.
        let room = self.maps.get_mut(HOUSE).context("Baptism River cabin")?;
        room.scripted_trainer_battles
            .extend(crate::parse_scripted_trainer_battles(HOUSE, &scripts)?);
        room.script_object_commands
            .extend(crate::parse_script_object_commands(HOUSE, &scripts)?);
        room.script_text_commands
            .extend(crate::parse_script_text_commands(HOUSE, &scripts)?);
        room.script_text_bodies
            .extend(crate::parse_script_text_bodies(HOUSE, &scripts)?);
        room.script_map_commands.extend(crate::parse_script_map_commands(
            HOUSE,
            &scripts,
            &BTreeMap::new(),
        )?);
        room.script_control_commands
            .extend(crate::parse_script_control_commands(HOUSE, &scripts)?);
        room.script_runtime_commands
            .extend(crate::parse_script_runtime_commands(HOUSE, &scripts)?);
        self.map_scripts.extend(scripts.clone());
        room.scripts.extend(scripts);
        self.trainers.insert(trainer).context("register Ryan")?;
        Ok(())
    }

    pub(crate) fn cabin_conversation(
        &self,
        state: &GameState,
        talk: &OverworldInteraction,
    ) -> Option<&'static str> {
        if talk.map_name != HOUSE
            || !matches!(talk.target, OverworldInteractionTarget::Object { .. })
            || !unlocked(state)
            || !self.maps.get(HOUSE)?.scripts.contains_key(CHALLENGE)
        {
            return None;
        }
        let won = state.script_runtime.memory.contains_key(&win_key(HOUSE, TRAINER));
        match talk.script.as_str() {
            "MN_RYAN" => Some(if won { RETURN } else { CHALLENGE }),
            ADENA if won => Some(GUEST),
            _ => None,
        }
    }
}
