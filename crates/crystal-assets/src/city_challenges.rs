//! Minneapolis street and club challenges, and the Fair's east gate.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::state::GameState;
use crystal_core::world::session::{OverworldInteraction, OverworldInteractionTarget};
use serde_json::json;

use crate::trainer_rematches::{command as c, talk_script_label};
use crate::{GameDataSet, MapModule};

const CITY: &str = "MnMinneapolis";
const CLUB: &str = "MnMinneapolisBattleClub";
const COACH: &str = "MN_MP_CLUB_COACH_INEZ";
const PAIR: &str = "MnInezNeedsPair";
const FAIR: &str = "MnStateFairgrounds";
const DAIRY: &str = "MN_FAIR_DAIRY_KID_TRAINER";
const RING: &str = "MN_FAIR_RING_FAN_TRAINER";

fn invitation(label: &str) -> String {
    format!("MnCityAsk_{label}")
}

impl GameDataSet {
    pub(super) fn materialize_city_challenges(&mut self) -> Result<()> {
        let mut questions: BTreeMap<String, serde_json::Value> = serde_json::from_slice(
            include_bytes!(concat!(env!("OUT_DIR"), "/city_invitations.json")),
        )?;
        let practice = self.journey_team(COACH).is_some();
        for (name, prefix) in [(CITY, "MN_EXTRA_MPLS_CYCLE_"), (CLUB, "MN_MP_CLUB_")] {
            let Some(room) = self.maps.get_mut(name) else { continue };
            let decline = format!("{name}SkipChallenge");
            let mut additions = BTreeMap::new();
            let mut targets = BTreeMap::new();
            for actor in &mut room.objects {
                let id = &actor.script;
                let Some(request) = room.trainer_scripts.get(id) else { continue };
                if !id.starts_with(prefix)
                    || actor.object_type != "OBJECTTYPE_TRAINER"
                    || request.trainer_id != *id
                    || request.event_flag.is_empty()
                {
                    continue;
                }
                // Keep the actor's identity, patrol and native table intact.
                // The core only extends regional sight for positive radii.
                actor.radius = 0;
                if name == CLUB && id == COACH {
                    for label in ["MnInezPair", "MnInezExpert"] {
                        additions.insert(label.into(), questions.remove(label).context("Inez prompt")?);
                    }
                    additions.insert(PAIR.into(), json!([
                        c("faceplayer", &[]),
                        c("opentext", &[]),
                        c("writetext", &["MnInezPair"]),
                        c("waitbutton", &[]),
                        c("closetext", &[]),
                        c("end", &[]),
                    ]));
                }
                let prompt = if let Some(question) = questions.remove(id) {
                    let label = format!("{id}ChallengeText");
                    additions.insert(label.clone(), question);
                    label
                } else {
                    let label = format!("{name}ChallengeText");
                    additions.entry(label.clone()).or_insert_with(|| json!([
                        c("text", &["\"Up for a battle?\""]),
                        c("done", &[]),
                    ]));
                    label
                };
                for target in [id.clone(), talk_script_label(name, &request.trainer_id, id)] {
                    let Some(original) = room.scripts.get(&target) else { continue };
                    let prompt = if name == CLUB && id == COACH && (!practice || target != *id) {
                        "MnInezExpert"
                    } else {
                        prompt.as_str()
                    };
                    additions.insert(invitation(&target), json!([
                        c("faceplayer", &[]),
                        c("opentext", &[]),
                        c("writetext", &[prompt]),
                        c("yesorno", &[]),
                        c("iffalse", &[&decline]),
                        c("closetext", &[]),
                        c("sjump", &[&target]),
                    ]));
                    targets.insert(target, original.clone());
                }
            }
            if additions.is_empty() {
                continue;
            }
            additions.insert(decline, json!([c("closetext", &[]), c("end", &[])]));
            ensure!(
                additions.keys().all(|key| !room.scripts.contains_key(key)),
                "city trainer invitation label already exists on {name}"
            );
            room.script_object_commands.extend(crate::parse_script_object_commands(name, &additions)?);
            room.script_text_commands.extend(crate::parse_script_text_commands(name, &additions)?);
            room.script_text_bodies.extend(crate::parse_script_text_bodies(name, &additions)?);
            room.script_runtime_commands.extend(crate::parse_script_runtime_commands(name, &additions)?);
            // Resolve the Yes jump into the original trainer (or its eligible
            // rematch wrapper), without changing existing script offsets.
            targets.extend(additions.clone());
            room.script_control_commands.extend(
                crate::parse_script_control_commands(name, &targets)?
                    .into_iter()
                    .filter(|cmd| additions.contains_key(&cmd.source_script)),
            );
            self.map_scripts.extend(additions.clone());
            room.scripts.extend(additions);
            sync_trainers(room, |id| id.starts_with(prefix));
        }
        if let Some(room) = self.maps.get_mut(FAIR) {
            east_gate(room);
        }
        Ok(())
    }

    /// Only explicit, eligible challenges ask. A beaten trainer without an
    /// available rematch keeps the normal after-battle conversation.
    pub(crate) fn city_challenge(
        &self,
        state: &GameState,
        talk: &OverworldInteraction,
        rematch: Option<&str>,
    ) -> Option<String> {
        if !matches!(talk.map_name.as_str(), CITY | CLUB)
            || !matches!(talk.target, OverworldInteractionTarget::Object { .. })
        {
            return None;
        }
        let room = self.maps.get(&talk.map_name)?;
        let request = room.trainer_scripts.get(&talk.script)?;
        if rematch.is_none() && state.flags.is_event_flag_set(&request.event_flag).ok()? {
            return None;
        }
        if talk.map_name == CLUB && talk.script == COACH && !state.can_start_double_battle()
            && room.scripts.contains_key(PAIR)
        {
            return Some(PAIR.into());
        }
        let ask = invitation(rematch.unwrap_or(&talk.script));
        room.scripts.contains_key(&ask).then_some(ask)
    }
}

// The east road and St. Paul's south gate both arrive inside the plaza.
// The two perpendicular lanes seal the west and north sides of the plaza.
// Neither trainer sees the landing or the first steps away from it.
fn east_gate(room: &mut MapModule) {
    if room.attributes.width != 48 || room.attributes.height != 36
        || !room.attributes.connections.iter().any(|link| {
            link.direction == "east" && link.target_map == "MnR05C00R02"
        })
        || ![DAIRY, RING].iter().all(|id| room.trainer_scripts.contains_key(*id))
        || room.objects.iter().any(|actor| matches!((actor.x, actor.y), (89, 61) | (93, 60)))
    {
        return;
    }
    for actor in &mut room.objects {
        let (x, y, direction, radius) = match actor.script.as_str() {
            DAIRY => (89, 61, "DOWN", 8),
            RING => (93, 60, "LEFT", 4),
            _ => continue,
        };
        actor.x = x;
        actor.y = y;
        actor.move_range_x = 0;
        actor.move_range_y = 0;
        actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{direction}");
        actor.radius = radius;
        actor.sightline_direction_override = None;
    }
    sync_trainers(room, |id| matches!(id, DAIRY | RING));
}

#[cfg(test)]
#[path = "city_challenges_tests.rs"]
mod tests;

fn sync_trainers(room: &mut MapModule, changed: impl Fn(&str) -> bool) {
    for row in &mut room.map_event_section_commands {
        if row.command != "object_event" || row.args.len() != 13 || !changed(&row.args[11]) {
            continue;
        }
        if let Some(actor) = room.objects.iter().find(|actor| actor.script == row.args[11]) {
            row.args[0] = actor.x.to_string();
            row.args[1] = actor.y.to_string();
            row.args[3].clone_from(&actor.spritemovedata);
            row.args[4] = actor.move_range_x.to_string();
            row.args[5] = actor.move_range_y.to_string();
            row.args[10] = actor.radius.to_string();
        }
    }
}
