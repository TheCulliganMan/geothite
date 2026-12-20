//! Optional route challenges. No trainer table, sight trigger or story callback changes.
use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use crystal_core::battle::{double_trainers, start::TrainerBattleRequest};
use crystal_core::state::GameState;
use crystal_core::world::session::{OverworldInteraction, OverworldInteractionTarget};
use serde_json::json;

use crate::{GameDataSet, trainer_rematches::command as c};

const PREFIX: &str = "MnFieldReturn_";
const BOOKED: &str = "MN_FIELD_LINE_BOOKED";
const GAP: u64 = 3;

fn stamp(id: &str) -> String {
    format!("MN_FIELD_LINE_WIN_{id}")
}

fn route(id: &str) -> Option<u8> {
    let (road, number) = id.strip_prefix("MN_R")?.split_once("_T")?;
    (road.len() == 2 && number.len() == 2 && number.parse::<u8>().is_ok())
        .then_some(road.parse().ok()?)
}

pub(crate) fn script(source: &str) -> bool {
    source.starts_with(PREFIX)
}

/// A route contact is derived from a real trainer object and its own victory flag.
#[derive(Clone, Debug)]
pub struct FieldInvitation {
    pub id: String,
    pub name: String,
    pub road: u8,
    pub level: u8,
    pub tier: &'static str,
    pub wins_left: u64,
    pub booked: bool,
    pub needs_pair: bool,
}

impl FieldInvitation {
    pub fn ready(&self) -> bool {
        self.wins_left == 0 && !self.needs_pair
    }
}

fn has_gear(state: &GameState) -> bool {
    state.link_session.link_mode == 0
        && ["ENGINE_POKEGEAR", "ENGINE_PHONE_CARD"]
            .iter()
            .all(|f| state.flags.is_engine_flag_set(f).unwrap_or(false))
}

fn challenge(state: &GameState) -> (&'static str, u8, u8, u8) {
    if state.hall_of_fame.count > 0 || !state.hall_of_fame.entries.is_empty() {
        return ("MASTER", 52, 70, 3);
    }
    match state.badges.johto.iter().filter(|&&b| b).count() {
        0..=1 => ("ROOKIE", 5, 12, 0),
        2..=3 => ("SCOUT", 13, 24, 1),
        4..=5 => ("RANGER", 23, 36, 1),
        6..=7 => ("EXPERT", 33, 48, 2),
        _ => ("ACE", 43, 56, 2),
    }
}

impl GameDataSet {
    /// Install separate, reward-safe battle scripts on ordinary numbered routes only.
    pub fn materialize_field_invitations(&mut self) -> Result<()> {
        for (map, room) in self.maps.iter_mut().filter(|(m, _)| m.starts_with("MnR")) {
            let mut scripts = BTreeMap::new();
            for (label, r) in &room.trainer_scripts {
                let id = &r.trainer_id;
                let Some(road) = route(id) else { continue };
                if !map.starts_with(&format!("MnR{road:02}C"))
                    || label != id
                    || r.event_flag != format!("EVENT_MN_R{road:02}_TRAINER_{}", &id[8..])
                    || !room.objects.iter().any(|o| o.script == *label)
                {
                    continue;
                }
                let key = format!("{PREFIX}{id}");
                if room.scripts.contains_key(&key) {
                    continue;
                }
                scripts.insert(
                    key,
                    json!([
                        c("faceplayer", &[]),
                        c("winlosstext", &[&r.win_text, &r.loss_text]),
                        c("loadtrainer", &[&r.trainer_class, id]),
                        c("startbattle", &[]),
                        c("reloadmapafterbattle", &[]),
                        c("end", &[])
                    ]),
                );
            }
            if scripts.is_empty() {
                continue;
            }
            room.scripted_trainer_battles
                .extend(crate::parse_scripted_trainer_battles(map, &scripts)?);
            room.script_object_commands
                .extend(crate::parse_script_object_commands(map, &scripts)?);
            room.script_text_commands
                .extend(crate::parse_script_text_commands(map, &scripts)?);
            room.script_map_commands
                .extend(crate::parse_script_map_commands(
                    map,
                    &scripts,
                    &BTreeMap::new(),
                )?);
            room.script_control_commands
                .extend(crate::parse_script_control_commands(map, &scripts)?);
            room.script_runtime_commands
                .extend(crate::parse_script_runtime_commands(map, &scripts)?);
            self.map_scripts.extend(scripts.clone());
            room.scripts.extend(scripts);
        }
        Ok(())
    }

    fn invitation(&self, state: &GameState, map: &str, id: &str) -> Option<FieldInvitation> {
        let road = route(id)?;
        let room = self.maps.get(map)?;
        let r = room.trainer_scripts.get(id)?;
        if !room.scripts.contains_key(&format!("{PREFIX}{id}"))
            || !state.flags.is_event_flag_set(&r.event_flag).ok()?
        {
            return None;
        }
        let trainer = self.trainers.get(id)?;
        let base = trainer.party.iter().map(|p| p.level).max()?;
        let (tier, low, high, bonus) = challenge(state);
        if base > high {
            return None;
        }
        let lead = state
            .storage
            .party
            .pokemon
            .iter()
            .flatten()
            .filter(|p| !p.is_egg)
            .map(|p| p.level)
            .max()
            .unwrap_or(1);
        let memory = &state.script_runtime.memory;
        let last = memory.get(&stamp(id)).and_then(|s| s.parse::<u64>().ok());
        Some(FieldInvitation {
            id: id.into(),
            name: trainer.name.clone(),
            road,
            tier,
            level: lead.saturating_add(bonus).clamp(low.max(base), high),
            wins_left: last.map_or(GAP, |at| {
                at.saturating_add(GAP).saturating_sub(state.pve_wins())
            }),
            booked: memory.get(BOOKED).is_some_and(|s| s == id),
            needs_pair: double_trainers::is_double_trainer(&r.trainer_class, id)
                && !state.can_start_double_battle(),
        })
    }

    /// Old saves only record the trainer event. Start their first interval once,
    /// on opening the directory, without inventing a historical win time.
    pub fn field_invitations(&self, state: &mut GameState) -> Vec<FieldInvitation> {
        if !has_gear(state) {
            return vec![];
        }
        let mut list = Vec::new();
        let now = state.pve_wins();
        for (map, room) in self.maps.iter().filter(|(m, _)| m.starts_with("MnR")) {
            for id in room.trainer_scripts.keys() {
                if let Some(invite) = self.invitation(state, map, id) {
                    state
                        .script_runtime
                        .memory
                        .entry(stamp(id))
                        .or_insert_with(|| now.to_string());
                    list.push(invite);
                }
            }
        }
        list.sort_by_key(|i| (!i.booked, !i.ready(), i.road, i.id.clone()));
        list
    }

    pub fn book_field_invitation(&self, state: &mut GameState, id: &str) -> bool {
        let Some(item) = self
            .field_invitations(state)
            .into_iter()
            .find(|i| i.id == id && i.ready())
        else {
            return false;
        };
        if item.booked {
            state.script_runtime.memory.remove(BOOKED);
        } else {
            state.script_runtime.memory.insert(BOOKED.into(), id.into());
        }
        true
    }

    pub(crate) fn field_win(&self, state: &mut GameState, map: &str, id: &str) {
        if !self
            .maps
            .get(map)
            .is_some_and(|m| m.scripts.contains_key(&format!("{PREFIX}{id}")))
        {
            return;
        }
        let now = state.pve_wins();
        state
            .script_runtime
            .memory
            .insert(stamp(id), now.to_string());
        if state
            .script_runtime
            .memory
            .get(BOOKED)
            .is_some_and(|s| s == id)
        {
            state.script_runtime.memory.remove(BOOKED);
        }
    }

    pub(crate) fn field_talk(
        &self,
        state: &GameState,
        talk: &OverworldInteraction,
    ) -> Option<String> {
        if !matches!(talk.target, OverworldInteractionTarget::Object { .. }) || !has_gear(state) {
            return None;
        }
        let item = self.invitation(state, &talk.map_name, &talk.script)?;
        (item.ready() && item.booked).then(|| format!("{PREFIX}{}", item.id))
    }

    pub(crate) fn field_ace(&self, state: &GameState, r: &TrainerBattleRequest) -> Result<u8> {
        let (map, ..) = state
            .overworld
            .snapshot_identity()
            .ok_or_else(|| anyhow::anyhow!("no field location"))?;
        ensure!(has_gear(state), "rematches require the phone");
        ensure!(
            r.source_script.strip_prefix(PREFIX) == Some(r.trainer_id.as_str()),
            "mismatched rematch script"
        );
        let item = self.invitation(state, map, &r.trainer_id).ok_or_else(|| {
            anyhow::anyhow!("no defeated local trainer {} at {map}", r.trainer_id)
        })?;
        ensure!(
            item.ready() && item.booked,
            "{} is not booked and ready",
            item.name
        );
        Ok(item.level)
    }
}
