//! Independent, optional Hall of Fame matches in the Baptism River cabin.
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use crystal_core::models::Trainer;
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
pub(crate) use tactics::{
    adena_position, adena_restore_margin, adena_switch_margin, anticipate_reply, position_value,
    restore_margin, switch_margin,
};

pub(crate) const TRAINER: &str = "MN_RYAN_FINAL";
pub(crate) const ADENA_TRAINER: &str = "MN_ADENA_FINAL";
const HOUSE: &str = "MnRyansHouse";
const CHALLENGE: &str = "MnRyanChallenge";
const RETURN: &str = "MnRyanAgain";
const ADENA_FIRST: &str = "MnAdenaChallenge";
const ADENA_RETURN: &str = "MnAdenaAgain";
const ADENA_WITNESS: &str = "MnAdenaWitness";
const GUEST: &str = "MnRyanWitness";
const ADENA: &str = "MN_SMALL_INTERIOR_RYAN_CABIN_GUEST";

#[path = "adena.rs"]
mod adena;

pub(crate) fn is_challenger(id: &str) -> bool {
    matches!(id, TRAINER | ADENA_TRAINER)
}

pub(crate) fn unlocked(state: &GameState) -> bool {
    state.hall_of_fame.count > 0 || !state.hall_of_fame.entries.is_empty()
}

fn faced_key(trainer: &str) -> String {
    format!("GEOTHITE_CABIN_FACED_{trainer}")
}

// A blackout can skip the scripted victory callback. Record the accepted
// match at activation so declining or losing never counts as a victory.
pub(crate) fn remember_match(state: &mut GameState, trainer: &str) {
    if is_challenger(trainer) {
        state.script_runtime.memory.insert(faced_key(trainer), "1".into());
    }
}

fn invitation(state: &GameState, actor: &str, adena_available: bool) -> Option<&'static str> {
    let memory = &state.script_runtime.memory;
    // Saves from before the first-match markers already have win records.
    let beat_ryan = memory.contains_key(&win_key(HOUSE, TRAINER));
    match actor {
        "MN_RYAN" if beat_ryan || memory.contains_key(&faced_key(TRAINER)) => Some(RETURN),
        "MN_RYAN" => Some(CHALLENGE),
        ADENA if adena_available => {
            if memory.contains_key(&faced_key(ADENA_TRAINER))
                || memory.contains_key(&win_key(HOUSE, ADENA_TRAINER))
            {
                Some(ADENA_RETURN)
            } else if beat_ryan {
                Some(ADENA_WITNESS)
            } else {
                Some(ADENA_FIRST)
            }
        }
        ADENA if beat_ryan => Some(GUEST),
        _ => None,
    }
}

fn challenge_scripts(
    scripts: &mut BTreeMap<String, Value>,
    trainer: &Trainer,
    prefix: &str,
    invitation: &str,
    opening: &str,
) {
    let wait = format!("{prefix}Wait");
    let battle = format!("{prefix}Battle");
    for (suffix, line) in [("Challenge", invitation), ("Again", "Return")] {
        scripts.insert(
            format!("{prefix}{suffix}"),
            json!([
                command("faceplayer", &[]),
                command("opentext", &[]),
                command("writetext", &[&format!("{prefix}{line}Text")]),
                command("yesorno", &[]),
                command("iffalse", &[&wait]),
                command("sjump", &[&battle]),
            ]),
        );
    }
    scripts.insert(
        wait,
        json!([
            command("writetext", &[&format!("{prefix}WaitText")]),
            command("waitbutton", &[]),
            command("closetext", &[]),
            command("end", &[]),
        ]),
    );
    scripts.insert(
        battle,
        json!([
            command("writetext", &[&format!("{prefix}{opening}Text")]),
            command("waitbutton", &[]),
            command("closetext", &[]),
            command("winlosstext", &[&format!("{prefix}WonText"), &format!("{prefix}LostText")]),
            command("loadtrainer", &[&trainer.trainer_class, &trainer.trainer_id]),
            command("startbattle", &[]),
            command("reloadmapafterbattle", &[]),
            command("jumptextfaceplayer", &[&format!("{prefix}AfterText")]),
        ]),
    );
}

impl GameDataSet {
    /// Add the cabin challenges to compatible packs. Keep original object
    /// IDs, welcome scripts, saved conversation cursors and exits in place.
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
        challenge_scripts(&mut scripts, &trainer, "MnRyan", "Champion", "Heel");
        let adena = self
            .maps
            .get(HOUSE)
            .filter(|room| room.objects.iter().any(|actor| actor.script == ADENA))
            .filter(|_| self.trainers.get(ADENA_TRAINER).is_none())
            .and_then(|_| team::adena(self));
        if let Some(opponent) = &adena {
            challenge_scripts(&mut scripts, opponent, "MnAdena", "Challenge", "Tap");
            scripts.insert(
                ADENA_WITNESS.into(),
                json!([
                    command("faceplayer", &[]),
                    command("opentext", &[]),
                    command("writetext", &["MnRyanWitnessText"]),
                    command("waitbutton", &[]),
                    command("closetext", &[]),
                    command("sjump", &[ADENA_FIRST]),
                ]),
            );
        }
        // Existing saves can be paused in the original witness conversation.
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
        if let Some(opponent) = adena {
            self.trainers.insert(opponent).context("register Adena")?;
        }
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
        {
            return None;
        }
        let scripts = &self.maps.get(HOUSE)?.scripts;
        let label = invitation(state, &talk.script, scripts.contains_key(ADENA_FIRST))?;
        scripts.contains_key(label).then_some(label)
    }
}

#[cfg(test)]
mod tests {
    use crystal_core::state::GameState;

    use super::{ADENA, ADENA_TRAINER, HOUSE, TRAINER, invitation, remember_match, win_key};

    #[test]
    fn either_challenger_offers_rematches_without_awarding_a_win() {
        let mut state = GameState::default();
        assert_eq!(invitation(&state, ADENA, true), Some("MnAdenaChallenge"));
        remember_match(&mut state, ADENA_TRAINER);
        assert_eq!(invitation(&state, ADENA, true), Some("MnAdenaAgain"));
        assert_eq!(invitation(&state, "MN_RYAN", true), Some("MnRyanChallenge"));
        remember_match(&mut state, TRAINER);
        assert_eq!(invitation(&state, "MN_RYAN", true), Some("MnRyanAgain"));
        assert_eq!(invitation(&state, ADENA, true), Some("MnAdenaAgain"));
        for id in [TRAINER, ADENA_TRAINER] {
            assert!(!state.script_runtime.memory.contains_key(&win_key(HOUSE, id)));
        }
    }

    #[test]
    fn older_wins_keep_their_rematches_and_witness_dialogue() {
        let mut state = GameState::default();
        state.script_runtime.memory.insert(win_key(HOUSE, TRAINER), "1".into());
        assert_eq!(invitation(&state, "MN_RYAN", true), Some("MnRyanAgain"));
        assert_eq!(invitation(&state, ADENA, true), Some("MnAdenaWitness"));
        assert_eq!(invitation(&state, ADENA, false), Some("MnRyanWitness"));
        state.script_runtime.memory.insert(win_key(HOUSE, ADENA_TRAINER), "1".into());
        assert_eq!(invitation(&state, ADENA, true), Some("MnAdenaAgain"));
    }
}
