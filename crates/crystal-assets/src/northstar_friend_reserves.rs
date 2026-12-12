//! Partners Josie can rotate into her field team to answer the player's party.

use anyhow::{Context, Result, ensure};
use crystal_core::models::{Dv, LearnedMove, Move, TrainerPartyPokemon};

use crate::GameDataSet;

// Keep a stable order for ties. Each entry is the first form of an ordinary
// Minnesota line, disjoint from the fixed itinerary, starters and Reed's ace.
const FAMILIES: [&str; 17] = [
    "MUDNIP",
    "RICELING",
    "TUGGET",
    "RIFFBIT",
    "SKIMNYMPH",
    "SNUGSLUG",
    "VANECHICK",
    "MIDGEBIT",
    "PODLET",
    "HUSHBAT",
    "BLUESTIP",
    "SODCALF",
    "SETTKIT",
    "CINDORE",
    "HATCHIT",
    "MITWIST",
    "REKINK",
];

/// Builds Josie's reserves at the actual level of the open slot. The index of
/// each family stays constant across levels, including after evolution.
/// Returns an error for a missing regional form, learnset or move.
pub(crate) fn candidates(
    data: &GameDataSet,
    level: u8,
    dvs: Dv,
) -> Result<Vec<TrainerPartyPokemon>> {
    let mut partners = Vec::with_capacity(FAMILIES.len());
    for family in FAMILIES {
        let species = data.rematch_evolved_species(family, level)?;
        ensure!(
            data.minnesota_dex_members().any(|name| name == species),
            "inactive Josie partner {species}"
        );
        partners.push(TrainerPartyPokemon {
            moves: moves(data, &species, level)?,
            species,
            level,
            dvs,
            item: None,
        });
    }
    Ok(partners)
}

/// Keeps the starter's original element through rematch scaling. Replace only
/// the oldest move when all four slots have lost that attack.
/// Returns an error if no legal damaging move of the original type exists.
pub(crate) fn ensure_starter_attack(
    data: &GameDataSet,
    starter: &mut TrainerPartyPokemon,
) -> Result<()> {
    let element = data
        .pokemon
        .get(&starter.species)
        .context("Josie's starter")?
        .type1
        .as_str();
    let counters = |m: &LearnedMove| {
        data.moves
            .get(&m.name)
            .is_some_and(|attack| attack.power > 1 && attack.move_type == element)
    };
    if starter.moves.iter().any(counters) {
        return Ok(());
    }
    let attack = moves(data, &starter.species, starter.level)?
        .into_iter()
        .find(counters)
        .context("no damaging starter move of the original type")?;
    if starter.moves.len() == 4 {
        starter.moves[0] = attack;
    } else {
        starter.moves.push(attack);
    }
    Ok(())
}

fn moves(data: &GameDataSet, species: &str, level: u8) -> Result<Vec<LearnedMove>> {
    let profile = data.pokemon.get(species).context("regional partner")?;
    let learnset = data.learnsets.get(species).context("regional learnset")?;
    let mut available = Vec::new();
    for entry in learnset.iter().filter(|entry| entry.0 <= level) {
        // Fixed damage and delayed hits do not reliably exploit a weakness.
        if !matches!(entry.1.as_str(), "DRAGON_RAGE" | "FUTURE_SIGHT") {
            available.push(data.moves.get(&entry.1).context("regional move")?);
        }
    }
    // Neither line learns a Fighting move naturally before level 13.
    // Rock Smash is a legal, low-power machine lesson for the opening bout.
    let fighter = matches!(species, "SETTKIT" | "BLUESTIP");
    if fighter && level < 13 && profile.tmhm_learnset.iter().any(|m| m == "ROCK_SMASH") {
        available.push(data.moves.get("ROCK_SMASH").context("Rock Smash")?);
    }

    // Reserve the strongest accurate attack of each native type before
    // filling the remaining slots with the most recent level-up lessons.
    let mut selected: Vec<&Move> = Vec::with_capacity(4);
    for element in [profile.type1.as_str(), profile.type2.as_str()]
        .into_iter()
        .chain(fighter.then_some("FIGHTING"))
    {
        if let Some(attack) = available
            .iter()
            .copied()
            .filter(|m| m.move_type == element && m.power > 1)
            .max_by_key(|m| u32::from(m.power) * u32::from(m.accuracy))
            && !selected.contains(&attack)
        {
            selected.push(attack);
        }
    }
    for entry in available.into_iter().rev() {
        if selected.len() == 4 {
            break;
        }
        if !selected.contains(&entry) {
            selected.push(entry);
        }
    }
    ensure!(!selected.is_empty(), "no moves for {species} at {level}");
    Ok(selected
        .into_iter()
        .map(|m| LearnedMove {
            name: m.name.clone(),
            current_pp: m.pp,
            pp_ups: 0,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use crystal_core::battle::damage;

    use super::*;
    use crate::northstar_regional_roster::RegionalRoster;

    #[test]
    #[ignore = "requires the revised external pack in MN_FRIEND_PACK"]
    fn reserves_cover_the_active_dex_at_every_battle_level() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("MN_FRIEND_PACK").context("friend pack")?);
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let data = pack.data();
        let roster = RegionalRoster::current()?;
        let mut defenders = BTreeSet::new();
        let mut types = BTreeSet::new();
        for name in &roster.allowed {
            let mon = &data.pokemon[name];
            let mut pair = vec![mon.type1.clone(), mon.type2.clone()];
            pair.sort();
            pair.dedup();
            types.extend(pair.iter().cloned());
            defenders.insert(pair);
        }
        // Include single-type defenses even when the regional type occurs
        // exclusively in dual-type species.
        defenders.extend(types.iter().map(|t| vec![t.clone()]));
        let mut matchups = Vec::new();
        for defender in defenders {
            let mut weaknesses = BTreeSet::new();
            for attacking in &types {
                let ratio = damage::calculate_type_effectiveness_multiplier(
                    &data.type_effectiveness,
                    attacking,
                    &defender,
                )
                .map_err(|e| anyhow::anyhow!("regional type chart: {e:?}"))?;
                if ratio.numerator > ratio.denominator {
                    weaknesses.insert(attacking.as_str());
                }
            }
            matchups.push((defender, weaknesses));
        }
        for level in 6..=100 {
            let pool = candidates(data, level, Dv::default())?;
            let mut seen = BTreeSet::new();
            let mut attacks = Vec::new();
            for partner in &pool {
                let name = &partner.species;
                assert!(seen.insert(name));
                assert!(roster.allowed.contains(name));
                assert_eq!(&roster.target(&pack, name, Some(level))?, name);
                let p = &data.pokemon[name];
                let mut coverage = BTreeSet::new();
                for m in &partner.moves {
                    let attack = &data.moves[&m.name];
                    assert!(
                        data.learnsets[name]
                            .iter()
                            .any(|e| e.0 <= level && e.1 == m.name)
                            || p.tmhm_learnset.contains(&m.name)
                    );
                    if attack.power > 1 {
                        coverage.insert(attack.move_type.as_str());
                    }
                }
                assert!(
                    coverage.contains(p.type1.as_str()) || coverage.contains(p.type2.as_str()),
                    "{name} lacks a same-type attack at {level}"
                );
                attacks.push(coverage);
            }
            for (defender, weaknesses) in &matchups {
                // Crowscare's only weakness is Fairy. The earliest legal
                // damaging Fairy attack in these lines is Mitwist's at L9.
                if level < 9 && defender.as_slice() == ["DARK", "GHOST"] {
                    continue;
                }
                let count = attacks
                    .iter()
                    .filter(|c| !c.is_disjoint(weaknesses))
                    .count();
                let minimum = if defender.len() == 1 || level >= 13 {
                    2
                } else {
                    1
                };
                assert!(
                    count >= minimum,
                    "{defender:?} at {level}: {count} counters"
                );
            }
        }
        Ok(())
    }
}
