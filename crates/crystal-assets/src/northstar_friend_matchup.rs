//! Rebuild Josie's challenge from the same party on battle start and save load.

use std::collections::BTreeSet;

use anyhow::{Context, Result};
use crystal_core::battle::damage::calculate_type_effectiveness_multiplier;
use crystal_core::models::{Party, PokemonType, Trainer, TrainerPartyPokemon};

use crate::GameDataSet;
use crate::northstar_friend_reserves::{candidates, ensure_starter_attack};

impl GameDataSet {
    /// Keeps the duck lead and original starter. Fill the intervening slots
    /// with counters to as many different party members as possible.
    /// Returns an error for incomplete trainer, move or type data.
    pub(crate) fn adapt_friend_team(&self, trainer: &mut Trainer, party: &Party) -> Result<()> {
        let team = &mut trainer.party;
        let (ace, others) = team.split_last_mut().context("missing Josie's starter")?;
        // Adjusted campaign teams have a distinct recorded ace. Keep their
        // travelling partners fixed even if a weak catch adds a weakness.
        // Authored saves, postgame and collection scaling still use counters.
        if self.campaign_battle(&trainer.trainer_id).is_some()
            && self
                .trainers
                .get(&trainer.trainer_id)
                .is_some_and(|original| original.party.last().is_some_and(|p| ace.level < p.level))
        {
            return Ok(());
        }
        ensure_starter_attack(self, ace)?;
        let (duck, slots) = others.split_first_mut().context("missing Josie's duck")?;

        // Species survive switching, fainting and temporary changes in battle.
        // Do not use current HP, PP, player level or the order of the party.
        let mut defenders = Vec::new();
        for mon in party.pokemon.iter().flatten().filter(|p| !p.is_egg) {
            let species = self
                .pokemon
                .get(&mon.species.id)
                .context("player species")?;
            let mut types = vec![species.type1.clone(), species.type2.clone()];
            types.dedup();
            defenders.push(types);
        }
        if defenders.is_empty() {
            return Ok(());
        }
        let mut covered = coverage(self, ace, &defenders)?.0 | coverage(self, duck, &defenders)?.0;
        let all = (1 << defenders.len()) - 1;
        let mut chosen = BTreeSet::new();
        // At the bluff, a lone starter faces only the original pair. Bring a
        // third partner if a companion introduces an unanswered weakness.
        let opening = slots.is_empty() && defenders.len() > 1;
        for slot in slots.iter_mut().chain(opening.then_some(duck)) {
            if covered == all {
                break;
            }
            let (hits, stab) = coverage(self, slot, &defenders)?;
            let score = |hits: u8, stab: u8| {
                (
                    (hits & !covered).count_ones(),
                    (stab & !covered).count_ones(),
                )
            };
            let mut best = score(hits, stab);
            let mut replacement = None;
            for (index, reserve) in candidates(self, slot.level, slot.dvs)?
                .into_iter()
                .enumerate()
            {
                if chosen.contains(&index) {
                    continue;
                }
                let (hits, stab) = coverage(self, &reserve, &defenders)?;
                if score(hits, stab) > best {
                    best = score(hits, stab);
                    replacement = Some((index, reserve, hits));
                }
            }
            if let Some((index, reserve, hits)) = replacement {
                if opening {
                    team.insert(1, reserve);
                    return Ok(());
                }
                chosen.insert(index);
                *slot = reserve;
                covered |= hits;
            } else {
                covered |= hits;
            }
        }
        Ok(())
    }
}

// One bit per party member. Prefer same-type attacks when coverage ties,
// then the original travelling companion or the first eligible family.
fn coverage(
    data: &GameDataSet,
    member: &TrainerPartyPokemon,
    defenders: &[Vec<PokemonType>],
) -> Result<(u8, u8)> {
    let species = data
        .pokemon
        .get(&member.species)
        .context("Josie's partner")?;
    let mut hits = 0;
    let mut stab = 0;
    for learned in &member.moves {
        let attack = data.moves.get(&learned.name).context("Josie's move")?;
        if attack.power <= 1 {
            continue;
        }
        for (index, types) in defenders.iter().enumerate() {
            let ratio = calculate_type_effectiveness_multiplier(
                &data.type_effectiveness,
                &attack.move_type,
                types,
            )
            .map_err(|e| anyhow::anyhow!("regional type chart: {e:?}"))?;
            if ratio.numerator > ratio.denominator {
                hits |= 1 << index;
                if attack.move_type == species.type1 || attack.move_type == species.type2 {
                    stab |= 1 << index;
                }
            }
        }
    }
    Ok((hits, stab))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crystal_core::battle::start::{TrainerBattleRequest, TrainerBattleStartStatus};
    use crystal_core::models::Dv;
    use crystal_core::state::GameState;

    use super::*;

    #[test]
    #[ignore = "requires the external friend edition in MN_FRIEND_PACK"]
    fn counter_teams_follow_the_party_and_resume_without_rerolling() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("MN_FRIEND_PACK").context("friend pack")?);
        let mut pack = crate::read_verified_compiled_game_pack(path)?;
        for scaling in [false, true] {
            pack.data.minnesota_trainer_scaling = scaling;
            let data = pack.data();
            let trainer = data
                .trainers
                .get("MN_JOSIE_FARM_BIRCHIT")
                .context("farm team")?;
            let request =
                TrainerBattleRequest::new(&trainer.trainer_class, &trainer.trainer_id, "");
            let mut state = GameState::reset_wram_for_new_game();
            let mut teams = BTreeSet::new();
            for partner in ["BIRCHIT", "POUCHID", "NIBBIN", "KINDLIT"] {
                let party = &mut state.storage.party;
                party.pokemon[0] = Some(data.create_pokemon("KINDLIT", 19, Dv::default())?);
                party.pokemon[1] = Some(data.create_pokemon(partner, 6, Dv::default())?);
                let TrainerBattleStartStatus::Started(battle) =
                    data.trainer_battle_start(&state, request.clone())?
                else {
                    anyhow::bail!("unexpected defeat flag");
                };
                let members = &battle.enemy_party;
                assert_eq!(
                    members.last().context("ace")?.species.id,
                    if scaling { "PORTABEAU" } else { "BIRCHIT" }
                );
                if scaling {
                    let target = &data.pokemon[partner];
                    let mut types = vec![target.type1.clone(), target.type2.clone()];
                    types.dedup();
                    assert!(
                        members.iter().flat_map(|p| &p.moves).any(|m| {
                            let attack = &data.moves[&m.name];
                            attack.power > 1
                                && calculate_type_effectiveness_multiplier(
                                    &data.type_effectiveness,
                                    &attack.move_type,
                                    &types,
                                )
                                .is_ok_and(|m| m.numerator > m.denominator)
                        }),
                        "team cannot challenge {partner}"
                    );
                } else {
                    assert_eq!(members.len(), 2);
                }
                teams.insert(
                    members
                        .iter()
                        .map(|p| p.species.id.clone())
                        .collect::<Vec<_>>(),
                );
                let party = &mut state.storage.party;
                party.pokemon.swap(0, 1);
                party.pokemon[0].as_mut().context("companion")?.hp = 0;
                data.validate_saved_trainer_enemy_party_for_player(
                    trainer,
                    members,
                    &battle.enemy_pokemon,
                    "",
                    party,
                )?;
                let mut tampered = members.clone();
                tampered[1] = data.create_pokemon("CROOKIT", members[1].level, Dv::default())?;
                assert!(
                    data.validate_saved_trainer_enemy_party_for_player(
                        trainer,
                        &tampered,
                        &battle.enemy_pokemon,
                        "",
                        party
                    )
                    .is_err()
                );
            }
            if scaling {
                assert!(teams.len() >= 3, "unchanging counters: {teams:?}");
            } else {
                assert_eq!(teams.len(), 1);
            }
        }
        Ok(())
    }
}
