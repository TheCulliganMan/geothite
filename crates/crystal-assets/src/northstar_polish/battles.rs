//! Practice opponents, the Minneapolis circuit, Reed and the returning League.

mod river;
mod teams;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::minnesota_runtime_policy::CYCLE_TRAINING;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, minnesota_biome_ecology, northstar_current};

pub(super) fn apply(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let roster = RegionalRoster::current()?;
    practice(pack, &roster)?;
    cyclists(pack, &roster)?;
    river::install(pack, &roster)?;
    teams::install(pack, &roster)?;
    let pages = &story["polish_battle_dialogue"];
    for id in pages.as_object().context("battle dialogue")?.keys() {
        let room = pack.data.maps.get_mut(id).context("battle location")?;
        northstar_current::dialogue(room, pages)?;
    }
    Ok(())
}

fn practice(pack: &mut CompiledGamePack, roster: &RegionalRoster) -> Result<()> {
    // Pat's bluff lesson uses Tesslarv's two natural moves at the actual
    // opening level. Keep the trainer ID and flag used for Josie's challenge.
    minnesota_biome_ecology::validate_species(pack, roster, "TESSLARV", 4)?;
    let data = &mut pack.data;
    let trainer = data.trainers.get("MN_R01_T03").context("Pat")?;
    let [partner] = trainer.party.as_slice() else {
        anyhow::bail!("expected a single practice partner");
    };
    let learner = data.create_pokemon("TESSLARV", 4, partner.dvs)?;
    let partner = &mut data
        .trainers
        .trainers
        .get_mut("MN_R01_T03")
        .context("Pat")?
        .party[0];
    partner.species = learner.species.id;
    partner.level = learner.level;
    partner.moves = learner.moves;
    Ok(())
}

fn cyclists(pack: &mut CompiledGamePack, roster: &RegionalRoster) -> Result<()> {
    // Each pair keeps its existing moves. Leave room for the level 22 gym
    // while observing evolution floors and late lessons such as Water Gun.
    let levels = [
        [17, 18],
        [17, 19],
        [18, 22],
        [19, 22],
        [16, 18],
        [18, 19],
        [18, 20],
        [19, 21],
        [17, 18],
        [17, 19],
        [18, 22],
        [19, 21],
        [17, 18],
        [17, 19],
        [18, 20],
        [19, 22],
        [17, 20],
        [19, 19],
    ];
    for (index, pair) in levels.into_iter().enumerate() {
        let id = format!("MN_EXTRA_MPLS_CYCLE_{:02}", index + 1);
        let mut party = pack
            .data
            .trainers
            .get(&id)
            .context("cyclist")?
            .party
            .clone();
        ensure!(party.len() == pair.len(), "unexpected cycling team {id}");
        for (member, level) in party.iter_mut().zip(pair) {
            // The two old Beetynamo were below their level 40 evolution.
            member.species = roster.target(pack, &member.species, Some(level))?;
            member.level = level;
            let lessons = pack
                .data
                .learnsets
                .get(&member.species)
                .context("cyclist lessons")?;
            let machines = &pack.data.pokemon[&member.species].tmhm_learnset;
            for attack in &member.moves {
                ensure!(
                    machines.contains(&attack.name)
                        || lessons.iter().any(|m| m.0 <= level && m.1 == attack.name),
                    "unavailable {} on {id} at {level}",
                    attack.name
                );
            }
        }
        pack.data
            .trainers
            .trainers
            .get_mut(&id)
            .context("cyclist")?
            .party = party;
    }
    ensure!(
        pack.data
            .story_event_script_constants
            .global
            .insert(CYCLE_TRAINING.into(), 1)
            .is_none(),
        "cycling experience already installed"
    );
    Ok(())
}
