//! Voluntary town and Battle Club challenges, and the Fair's entrance plaza.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::state::GameState;
use crystal_core::world::session::{OverworldInteraction, OverworldInteractionTarget};
use serde_json::json;

use crate::trainer_rematches::{command as c, talk_script_label};
use crate::{GameDataSet, MapModule};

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
        let cities: BTreeMap<String, BTreeMap<String, serde_json::Value>> = serde_json::from_slice(
            include_bytes!(concat!(env!("OUT_DIR"), "/city_invitations.json")),
        )?;
        let practice = self.journey_team(COACH).is_some();
        // Each greeting names its exact street or building and opponent.
        // The Fair is a TOWN too, and routes can share a city's landmark.
        for (name, mut questions) in cities {
            let name = name.as_str();
            let Some(room) = self.maps.get_mut(name) else {
                continue;
            };
            let in_town = matches!(room.attributes.environment.as_deref(), Some("TOWN" | "INDOOR"));
            if name == FAIR || (!in_town && name != CLUB) {
                continue;
            }
            let decline = format!("{name}SkipChallenge");
            let mut additions = BTreeMap::new();
            let mut targets = BTreeMap::new();
            for actor in &mut room.objects {
                let id = &actor.script;
                let Some(request) = room.trainer_scripts.get(id) else {
                    continue;
                };
                // Never interpose on a story program, even if it reuses a
                // familiar trainer or calls one after a progression check.
                if actor.object_type != "OBJECTTYPE_TRAINER"
                    || actor.object_identifier.as_deref() != Some(id.as_str())
                    || request.source_script != *id
                    || request.trainer_id != *id
                    || request.event_flag.is_empty()
                    || !room.scripts.commands(id).is_some_and(|code| {
                        code.len() == 1 && code.name(0) == Some("trainer")
                    })
                {
                    continue;
                }
                let Some(question) = questions.remove(id) else {
                    continue;
                };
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
                let prompt = format!("{id}ChallengeText");
                additions.insert(prompt.clone(), question);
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
            // Preserve the original object row, including its patrol and
            // position. Only the sight distance changes.
            for row in &mut room.map_event_section_commands {
                if row.command == "object_event"
                    && row.args.len() == 13
                    && row.args[9] == "OBJECTTYPE_TRAINER"
                    && targets.contains_key(&row.args[11])
                {
                    row.args[10] = "0".into();
                }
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
        }
        if let Some(room) = self.maps.get_mut(FAIR) {
            fair_plaza(room);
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
        if !matches!(
            &talk.target,
            OverworldInteractionTarget::Object { object_type, .. }
                if object_type == "OBJECTTYPE_TRAINER"
        ) {
            return None;
        }
        let room = self.maps.get(&talk.map_name)?;
        let request = room.trainer_scripts.get(&talk.script)?;
        // Only the exact object and target pairs installed above have a wrapper.
        let ask = invitation(rematch.unwrap_or(&talk.script));
        if !room.scripts.contains_key(&ask) {
            return None;
        }
        if rematch.is_none() && state.flags.is_event_flag_set(&request.event_flag).ok()? {
            return None;
        }
        if talk.map_name == CLUB && talk.script == COACH && !state.can_start_double_battle()
            && room.scripts.contains_key(PAIR)
        {
            return Some(PAIR.into());
        }
        Some(ask)
    }
}

// The two perpendicular sight lines cover the west and north approaches.
// Key them to the plaza itself so Gate 5 and its landing stay clear.
fn fair_plaza(room: &mut MapModule) {
    if room.attributes.width != 48 || room.attributes.height != 36
        || room.attributes.tileset_name != "mn_state_fair_native"
        || room.blocks.get(32 * 48 + 46) != Some(&0x71)
        || ![DAIRY, RING].iter().all(|id| room.trainer_scripts.contains_key(*id))
        || room.objects.iter().any(|actor| {
            matches!((actor.x, actor.y), (89, 61) | (93, 60))
                && !matches!(actor.script.as_str(), DAIRY | RING)
        })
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
        // These are deliberately fixed facing lanes, not ordinary wandering
        // Minnesota trainers. A None override enables periodic turns and
        // the core eight-tile minimum, letting Hugo challenge straight
        // south onto Gate 5 after the child's unavoidable arrival scene.
        // Preserve both original challenge posts and their intended lanes.
        actor.sightline_direction_override = Some(direction.into());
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
