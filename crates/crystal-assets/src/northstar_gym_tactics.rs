//! Paired lessons for Northstar students, leaders and the rematch circuit.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::models::Trainer;

use crate::northstar_battle_balance::{self, AuthoredMember};
use crate::northstar_gym_design::MAPS;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, GameDataSet};

const SOURCE: &str = include_str!("../../../planning/minnesota/gyms/tactics.json");

// Each party uses distinct species. Only list the partners learning new sets,
// keeping level, held item, DVs and position under the original team's control.
type MoveSets = BTreeMap<String, Vec<String>>;

/// Installs the Gym lessons without changing the opponents' progression.
///
/// # Errors
/// Rejects a missing team, illegal move set, inactive partner or lost TM lesson.
pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let roster = RegionalRoster::current()?;
    let mut changes: BTreeMap<String, MoveSets> = serde_json::from_str(SOURCE)?;
    for (index, map) in MAPS.into_iter().enumerate() {
        let leader = format!("MN_GYM_{}", index + 1);
        let rematch = format!("{leader}_REMATCH");
        ensure!(
            changes.contains_key(&leader) && changes.contains_key(&rematch),
            "missing leader tactics in {map}"
        );
        let room = pack.data.maps.get(map).context("Gym map")?;
        let mut teams = vec![leader.clone(), rematch];
        for request in room.trainer_scripts.values() {
            ensure!(
                request
                    .trainer_id
                    .starts_with(&format!("{leader}_TRAINER_")),
                "unexpected sight trainer in {map}"
            );
            teams.push(request.trainer_id.clone());
        }
        for id in teams {
            let lessons = changes.remove(&id).unwrap_or_default();
            teach(pack, &roster, &id, lessons).with_context(|| format!("Gym tactics for {id}"))?;
        }
        let prize = prize_move(&pack.data, map)?;
        let team = pack.data.trainers.get(&leader).context("Gym leader")?;
        ensure!(demonstrates(team, prize), "{leader} lost {prize}");
    }
    ensure!(
        changes.is_empty(),
        "unassigned Gym teams: {:?}",
        changes.keys()
    );
    Ok(())
}

fn teach(
    pack: &mut CompiledGamePack,
    roster: &RegionalRoster,
    id: &str,
    mut lessons: MoveSets,
) -> Result<()> {
    let trainer = pack.data.trainers.get(id).context("installed trainer")?;
    let mut party = trainer.party.clone();
    for member in &mut party {
        let Some(moves) = lessons.remove(&member.species) else {
            ensure!(
                roster.target(pack, &member.species, Some(member.level))? == member.species,
                "invalid retained partner {}",
                member.species
            );
            continue;
        };
        let lesson = AuthoredMember {
            species: member.species.clone(),
            level: member.level,
            moves,
            item: member.item.clone(),
        };
        *member = northstar_battle_balance::build_member(pack, roster, &lesson, member.dvs)?;
    }
    ensure!(
        lessons.is_empty(),
        "missing Gym partners: {:?}",
        lessons.keys()
    );
    pack.data
        .trainers
        .trainers
        .get_mut(id)
        .context("retained trainer")?
        .party = party;
    Ok(())
}

fn prize_move<'a>(data: &'a GameDataSet, map: &str) -> Result<&'a str> {
    let reward = format!("{map}LeaderReward");
    data.maps[map]
        .script_item_grants
        .iter()
        .filter(|grant| grant.source_script == reward)
        .find_map(|grant| data.items.get(&grant.item_id)?.tmhm_move.as_deref())
        .with_context(|| format!("no Gym TM reward in {map}"))
}

fn demonstrates(team: &Trainer, lesson: &str) -> bool {
    team.party
        .iter()
        .any(|member| member.moves.iter().any(|entry| entry.name == lesson))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn students_introduce_the_leaders_combinations() -> Result<()> {
        let sets: BTreeMap<String, MoveSets> = serde_json::from_str(SOURCE)?;
        for (slot, student, lesson) in [
            (1, 2, "PROTECT"),
            (2, 1, "MUD_SLAP"),
            (2, 2, "DIG"),
            (3, 2, "THUNDER_WAVE"),
            (4, 1, "DEFENSE_CURL"),
            (4, 2, "ROLLOUT"),
            (6, 1, "AQUA_JET"),
            (6, 2, "RAIN_DANCE"),
            (7, 1, "SOLARBEAM"),
            (7, 2, "SUNNY_DAY"),
        ] {
            let leader = format!("MN_GYM_{slot}");
            for id in [format!("{leader}_TRAINER_{student}"), leader] {
                ensure!(
                    sets[&id].values().flatten().any(|name| name == lesson),
                    "{id} lost {lesson}"
                );
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a revised external pack in MN_GYM_TACTICS_PACK"]
    fn installed_gym_teams_and_scaled_evolutions() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("MN_GYM_TACTICS_PACK").context("Gym pack")?);
        let mut pack = crate::read_verified_compiled_game_pack(path)?;
        let roster = RegionalRoster::current()?;
        let sets: BTreeMap<String, MoveSets> = serde_json::from_str(SOURCE)?;
        // Also exercise the optional collection scaling rules, even if the
        // supplied edition keeps its original level curve.
        pack.data.minnesota_trainer_scaling = true;
        let data = pack.data();
        for (index, map) in MAPS.into_iter().enumerate() {
            let leader = format!("MN_GYM_{}", index + 1);
            let prize = prize_move(data, map)?;
            let room = &data.maps[map];
            let requests = room
                .scripted_trainer_battles
                .iter()
                .map(|battle| &battle.request)
                .chain(room.trainer_scripts.values());
            let master = format!("{leader}_MASTER");
            let has_master = data.trainers.get(&master).is_some();
            ensure!(room.scripted_trainer_battles.len() == if has_master { 3 } else { 2 });
            ensure!(
                room.scripted_trainer_battles
                    .iter()
                    .any(|battle| battle.request.trainer_id == master)
                    == has_master,
                "master encounter and team disagree in {map}"
            );
            ensure!(room.trainer_scripts.len() == if index >= 6 { 3 } else { 2 });
            for request in requests {
                let id = &request.trainer_id;
                let trainer = data.trainers.get(id).context("Gym battle")?;
                if let Some(lessons) = sets.get(id) {
                    for (species, moves) in lessons {
                        let partner = trainer
                            .party
                            .iter()
                            .find(|p| p.species == *species)
                            .context("Gym partner")?;
                        ensure!(
                            partner.moves.iter().map(|m| &m.name).eq(moves),
                            "{id}/{species} lost its tactics"
                        );
                    }
                }
                let ace = trainer.party.iter().map(|p| p.level).max().context("ace")?;
                for level in ace..=100 {
                    let scaled = data.rematch_trainer_at_ace(trainer, level)?;
                    if id == &leader {
                        ensure!(
                            demonstrates(&scaled, prize),
                            "{leader} lost {prize} at {level}"
                        );
                    }
                    for partner in &scaled.party {
                        ensure!(
                            roster.allowed.contains(&partner.species)
                                && (1..=4).contains(&partner.moves.len())
                                && partner
                                    .moves
                                    .iter()
                                    .all(|m| m.current_pp == data.moves[&m.name].pp),
                            "invalid Gym partner at {id}/{level}: {}",
                            partner.species
                        );
                    }
                }
            }
        }
        Ok(())
    }
}
