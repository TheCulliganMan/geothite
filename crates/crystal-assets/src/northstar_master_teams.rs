//! Full, independent teams for the eight optional Northstar master battles.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};

use crate::CompiledGamePack;
use crate::northstar_battle_balance::{AuthoredMember, build_member};
use crate::northstar_gym_design::MAPS;
use crate::northstar_regional_roster::RegionalRoster;

const SOURCE: &str = include_str!("../../../planning/minnesota/gyms/master_teams.json");
type Teams = BTreeMap<String, [AuthoredMember; 6]>;

fn teams() -> Result<Teams> {
    let teams: Teams = serde_json::from_str(SOURCE)?;
    ensure!(
        teams.len() == MAPS.len(),
        "expected one master team per Gym"
    );
    let mut species = BTreeSet::new();
    for (number, opening) in (1..=MAPS.len()).zip(60_u8..) {
        let id = format!("MN_GYM_{number}_MASTER");
        let party = teams.get(&id).with_context(|| format!("missing {id}"))?;
        // The invitation promises this range, with one ace in the final slot.
        for (member, offset) in party.iter().zip([0, 0, 1, 1, 2, 3]) {
            ensure!(member.level == opening + offset, "wrong level in {id}");
            ensure!(
                species.insert(&member.species),
                "repeated master partner {}",
                member.species
            );
        }
    }
    Ok(teams)
}

/// Adds master battles while retaining each rematch leader's class, AI and rewards.
///
/// # Errors
/// Rejects occupied identifiers, missing leaders, and illegal parties.
pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let roster = RegionalRoster::current()?;
    for (id, party) in teams()? {
        let base = id.strip_suffix("_MASTER").context("master trainer ID")?;
        let mut trainer = pack
            .data
            .trainers
            .get(&format!("{base}_REMATCH"))
            .with_context(|| format!("missing rematch for {id}"))?
            .clone();
        let dvs = trainer.party.first().context("rematch leader DVs")?.dvs;
        let constants = &pack.data.story_event_script_constants.global;
        ensure!(!constants.contains_key(&id), "occupied master trainer {id}");
        // Script trainer numbers are local to a class. Leave the original
        // leader and rematch numbers intact for existing saves.
        let next = pack
            .data
            .trainers
            .trainers
            .values()
            .filter(|other| other.trainer_class == trainer.trainer_class)
            .filter_map(|other| constants.get(&other.trainer_id))
            .max()
            .context("missing leader number")?
            .checked_add(1)
            .context("master trainer number overflow")?;
        trainer.trainer_id.clone_from(&id);
        trainer.party.clear();
        for member in &party {
            let partner = build_member(pack, &roster, member, dvs)
                .with_context(|| format!("{id}/{}", member.species))?;
            let species = &pack.data.pokemon[&member.species];
            ensure!(
                partner.moves.iter().any(|entry| {
                    let attack = &pack.data.moves[&entry.name];
                    attack.power > 0
                        && (attack.move_type == species.type1 || attack.move_type == species.type2)
                }),
                "{} needs a damaging attack of its own type",
                member.species
            );
            ensure!(
                partner
                    .item
                    .as_ref()
                    .is_some_and(|item| pack.data.items[item].held_effect != "HELD_NONE"),
                "{} needs a working held item",
                member.species
            );
            trainer.party.push(partner);
        }
        pack.data.trainers.insert(trainer)?;
        pack.data
            .story_event_script_constants
            .global
            .insert(id, next);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn master_partners_are_distinct_active_minnesota_species() -> Result<()> {
        let roster = RegionalRoster::current()?;
        let source = teams()?;
        for member in source.values().flatten() {
            ensure!(
                roster.allowed.contains(&member.species),
                "inactive {}",
                member.species
            );
            ensure!(member.item.is_some() && member.moves.len() == 4);
        }
        // The regional roster also contains the unique story encounters.
        let catalog: serde_json::Value = serde_json::from_str(include_str!(
            "../../../planning/minnesota/pokemon/roster.json"
        ))?;
        for family in catalog["families"]
            .as_array()
            .context("regional families")?
        {
            if matches!(family["rarity"].as_str(), Some("legendary" | "mythical")) {
                for member in family["members"].as_array().context("story family")? {
                    let name = member["name"].as_str().context("story species")?;
                    ensure!(
                        !source
                            .values()
                            .flatten()
                            .any(|m| m.species.eq_ignore_ascii_case(name)),
                        "{name} is reserved for its story encounter"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires the external master edition in MN_MASTERS_PACK"]
    fn installed_master_teams_and_scaled_partners() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("MN_MASTERS_PACK").context("master pack")?);
        let mut pack = crate::read_verified_compiled_game_pack(path)?;
        pack.data.minnesota_trainer_scaling = true;
        let data = pack.data();
        let roster = RegionalRoster::current()?;
        let source = teams()?;
        for (index, map) in MAPS.into_iter().enumerate() {
            let base = format!("MN_GYM_{}", index + 1);
            let id = format!("{base}_MASTER");
            let original = data
                .trainers
                .get(&format!("{base}_REMATCH"))
                .context("rematch")?;
            let master = data.trainers.get(&id).context("master")?;
            ensure!(
                data.maps[map]
                    .scripted_trainer_battles
                    .iter()
                    .any(|battle| {
                        battle.request.trainer_id == id
                            && battle.request.trainer_class == master.trainer_class
                    }),
                "missing master encounter in {map}"
            );
            let mut expected = original.clone();
            expected.trainer_id.clone_from(&id);
            let dvs = original.party.first().context("rematch DVs")?.dvs;
            expected.party = source[&id]
                .iter()
                .map(|member| build_member(&pack, &roster, member, dvs))
                .collect::<Result<_>>()?;
            ensure!(master == &expected, "unexpected master trainer {id}");
            let ace = source[&id][5].level;
            for level in ace..=100 {
                let scaled = data.rematch_trainer_at_ace(master, level)?;
                ensure!(scaled.party.len() == 6);
                for slot in [0, 5] {
                    ensure!(
                        scaled.party[slot].moves == master.party[slot].moves,
                        "{id} lost its opening or ace tactics at {level}"
                    );
                }
                for (member, authored) in scaled.party.iter().zip(&master.party) {
                    ensure!(
                        member.species == authored.species
                            && member.item == authored.item
                            && member.level == authored.level + (level - ace)
                            && member.moves.len() == 4
                            && member
                                .moves
                                .iter()
                                .all(|m| m.current_pp == data.moves[&m.name].pp),
                        "unexpected scaled partner {id}/{} at {level}",
                        member.species
                    );
                }
            }
        }
        Ok(())
    }
}
