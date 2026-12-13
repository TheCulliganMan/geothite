//! Teams for the eighteen sight trainers on the way to the eight leaders.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::CompiledGamePack;
use crate::northstar_battle_balance::{AuthoredMember, build_member};
use crate::northstar_gym_design::MAPS;
use crate::northstar_regional_roster::RegionalRoster;

const SOURCE: &str = include_str!("../../../planning/minnesota/gyms/teams.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Team {
    name: String,
    party: Vec<AuthoredMember>,
}

fn teams() -> Result<BTreeMap<String, Team>> {
    let teams: BTreeMap<String, Team> = serde_json::from_str(SOURCE)?;
    ensure!(teams.len() == 18, "expected eighteen gym trainers");
    let mut species = BTreeSet::new();
    for (id, team) in &teams {
        ensure!((2..=3).contains(&team.party.len()), "party size for {id}");
        for member in &team.party {
            ensure!(
                species.insert(&member.species),
                "repeated hall partner {}",
                member.species
            );
        }
    }
    Ok(teams)
}

/// Replaces only the teams bound to the halls' native trainer encounters.
///
/// # Errors
/// Rejects a missing encounter, changed trainer name or level cap, or a
/// partner with an illegal species, evolution, move or held item.
pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let roster = RegionalRoster::current()?;
    let mut plans = teams()?;
    let mut parties = Vec::new();
    for (index, map) in MAPS.into_iter().enumerate() {
        let room = pack.data.maps.get(map).context(map)?;
        for number in 1..=room.trainer_scripts.len() {
            let id = format!("MN_GYM_{}_TRAINER_{number}", index + 1);
            let encounter = room.trainer_scripts.get(&id).context("gym encounter")?;
            let team = plans
                .remove(&id)
                .with_context(|| format!("no team for {id}"))?;
            let trainer = pack.data.trainers.get(&id).context("gym trainer")?;
            let first = trainer.party.first().context("empty trainer party")?;
            ensure!(
                encounter.trainer_id == id
                    && trainer.name == team.name
                    && trainer.party.iter().map(|p| p.level).max()
                        == team.party.iter().map(|p| p.level).max(),
                "unexpected trainer or peak level for {id}"
            );
            let mut party = Vec::new();
            for member in team.party {
                let partner = build_member(pack, &roster, &member, first.dvs)
                    .with_context(|| format!("{id}/{}", member.species))?;
                let species = &pack.data.pokemon[&partner.species];
                ensure!(
                    partner.moves.iter().any(|entry| {
                        let attack = &pack.data.moves[&entry.name];
                        attack.power > 0
                            && (attack.move_type == species.type1
                                || attack.move_type == species.type2)
                    }),
                    "{id}/{} needs a damaging attack of its own type",
                    partner.species
                );
                party.push(partner);
            }
            parties.push((id, party));
        }
    }
    ensure!(plans.is_empty(), "unbound gym trainer team");
    for (id, party) in parties {
        pack.data
            .trainers
            .trainers
            .get_mut(&id)
            .context("gym trainer")?
            .party = party;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result, ensure};
    use serde_json::Value;

    use crate::northstar_regional_roster::RegionalRoster;

    #[test]
    fn hall_partners_are_active_and_outside_story_encounters() -> Result<()> {
        let mut roster = RegionalRoster::current()?;
        let catalog: Value = serde_json::from_str(include_str!(
            "../../../planning/minnesota/pokemon/roster.json"
        ))?;
        for family in catalog["families"]
            .as_array()
            .context("regional families")?
        {
            if matches!(family["rarity"].as_str(), Some("legendary" | "mythical")) {
                for member in family["members"].as_array().context("story family")? {
                    let name = member["name"].as_str().context("story partner")?;
                    roster.allowed.remove(&name.to_ascii_uppercase());
                }
            }
        }
        for (id, team) in super::teams()? {
            for member in team.party {
                ensure!(
                    roster.allowed.contains(&member.species),
                    "{id}/{}",
                    member.species
                );
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a compiled Halls edition in CRYSTAL_HALLS_TARGET"]
    fn hall_teams_match_the_plan_and_scale_with_active_partners() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_HALLS_TARGET").context("Halls pack")?;
        let mut pack = crate::read_verified_compiled_game_pack(path)?;
        pack.data.minnesota_trainer_scaling = true;
        let roster = RegionalRoster::current()?;
        for (id, team) in super::teams()? {
            let trainer = pack.data.trainers.get(&id).context("gym trainer")?;
            let dvs = trainer.party.first().context("missing lead")?.dvs;
            let expected = team
                .party
                .iter()
                .map(|m| super::build_member(&pack, &roster, m, dvs))
                .collect::<Result<Vec<_>>>()?;
            ensure!(
                trainer.name == team.name && trainer.party == expected,
                "{id}"
            );
            let ace = expected
                .iter()
                .map(|p| p.level)
                .max()
                .context("empty team")?;
            for level in ace..=100 {
                let scaled = pack.data.rematch_trainer_at_ace(trainer, level)?;
                for partner in scaled.party {
                    ensure!(
                        roster.target(&pack, &partner.species, Some(partner.level))?
                            == partner.species,
                        "{id} has an invalid partner at level {level}"
                    );
                }
            }
        }
        Ok(())
    }
}
