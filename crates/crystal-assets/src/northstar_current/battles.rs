//! Native trainer parties and boss names between Minneapolis and Ely.
//! Retain each party size, trainer class, payout rate and victory flag.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::dialogue;
use crate::CompiledGamePack;
use crate::northstar_battle_balance::{self, AuthoredMember};
use crate::northstar_regional_roster::RegionalRoster;

fn plans(root: &Path) -> Result<BTreeMap<String, Vec<AuthoredMember>>> {
    let file = root.join("revisions/current-v01/battles.json");
    let teams: BTreeMap<String, Vec<AuthoredMember>> = serde_json::from_slice(&fs::read(file)?)?;
    ensure!(teams.len() == 66, "incomplete Returning Current battles");
    Ok(teams)
}

pub(super) fn install(pack: &mut CompiledGamePack, root: &Path, pages: &Value) -> Result<()> {
    let park = pack
        .data
        .maps
        .get_mut("MnMinneapolis")
        .context("park witness")?;
    dialogue(park, pages)?;
    install_teams(pack, plans(root)?)
}

pub(super) fn install_teams(
    pack: &mut CompiledGamePack,
    teams: BTreeMap<String, Vec<AuthoredMember>>,
) -> Result<()> {
    let roster = RegionalRoster::current()?;
    let mut bound = BTreeSet::new();
    for room in pack.data.maps.values().filter(|m| m.id.starts_with("Mn")) {
        for trainer in room.trainer_scripts.values() {
            bound.insert(trainer.trainer_id.as_str());
        }
        for battle in &room.scripted_trainer_battles {
            bound.insert(&battle.request.trainer_id);
        }
    }

    for (id, design) in teams {
        ensure!(
            id.starts_with("MN_") && bound.contains(id.as_str()),
            "unbound regional trainer {id}"
        );
        let trainer = pack
            .data
            .trainers
            .get(&id)
            .with_context(|| format!("missing trainer {id}"))?;
        ensure!(
            trainer.party.len() == design.len(),
            "unexpected team size for {id}"
        );
        let mut party = Vec::with_capacity(design.len());
        for (slot, member) in trainer.party.iter().zip(design) {
            let partner = northstar_battle_balance::build_member(pack, &roster, &member, slot.dvs)
                .with_context(|| format!("{id}/{}", member.species))?;
            let species = &pack.data.pokemon[&partner.species];
            ensure!(
                partner.moves.iter().any(|m| {
                    let attack = &pack.data.moves[&m.name];
                    attack.power > 0
                        && (attack.move_type == species.type1 || attack.move_type == species.type2)
                }),
                "{id}/{} needs a damaging move of its own type",
                partner.species
            );
            party.push(partner);
        }

        let trainer = pack
            .data
            .trainers
            .trainers
            .get_mut(&id)
            .context("regional trainer")?;
        trainer.party = party;
        // Match the introductions players just heard in the room.
        match id.as_str() {
            "MN_ICE_ENFORCER" => trainer.name = "VOSS".into(),
            "MN_LODE_CHIEF" => trainer.name = "HALE".into(),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
