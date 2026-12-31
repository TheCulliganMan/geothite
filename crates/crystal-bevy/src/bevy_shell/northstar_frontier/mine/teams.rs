//! Deal a whole set without replacement. Recreating the same seven on
//! resume keeps the save small and closing the desk cannot change a draw.
use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, TrainerBattleProfile};
use crystal_core::battle::damage;
use crystal_core::models::{Dv, Move, Pokemon, PokemonSpecies, Trainer};

use super::super::league;
use super::loadouts::{self, keeper};
use super::{BOUTS, Station, restricted};

struct Candidate<'a> {
    species: &'a PokemonSpecies,
    moves: Vec<&'a Move>,
    strength: u16,
    weak: u32,
    resists: u32,
}

fn pool(data: &GameDataSet) -> Result<Vec<Candidate<'_>>> {
    let types = data
        .type_effectiveness
        .matchups
        .iter()
        .chain(&data.type_effectiveness.foresight_matchups)
        .map(|row| row.attacker.as_str())
        .collect::<BTreeSet<_>>();
    ensure!(types.len() <= 32, "too many types for a Soudan matchup mask");
    let mut pool = Vec::new();
    for id in data.minnesota_dex_members() {
        if restricted(id) || data.evolutions.0.get(id).is_some_and(|row| !row.is_empty()) {
            continue;
        }
        let Some(p) = data.pokemon.get(id) else {
            continue;
        };
        let b = &p.base_stats;
        let strength = b.hp + b.attack + b.defense + b.speed + b.special_attack + b.special_defense;
        if strength < 395 || !data.learnsets.contains_key(id) {
            continue;
        }
        let moves = loadouts::legal_moves(data, p)?;
        if moves.len() < 4 || !moves.iter().any(|m| m.power >= 50) {
            continue;
        }
        let mut weak = 0;
        let mut resists = 0;
        let mut defense = vec![p.type1.clone()];
        if p.type1 != p.type2 {
            defense.push(p.type2.clone());
        }
        for (i, &attack) in types.iter().enumerate() {
            let hit = damage::calculate_type_effectiveness_multiplier(
                &data.type_effectiveness,
                attack,
                &defense,
            )
            .map_err(|err| anyhow::anyhow!("Soudan type chart: {err:?}"))?;
            if hit.numerator > hit.denominator {
                weak |= 1 << i;
            } else if hit.numerator < hit.denominator {
                resists |= 1 << i;
            }
        }
        pool.push(Candidate {
            species: p,
            moves,
            strength,
            weak,
            resists,
        });
    }
    Ok(pool)
}

// The lead fits the station. A pivot wants safe switch-ins. The closer
// wants speed and the opposite attacking stat. Later crews give more
// weight to coverage and resistances, without raising the level ceiling.
fn trio<'a>(
    cards: &'a [Candidate<'a>],
    used: &BTreeSet<u16>,
    station: Station,
    seed: u32,
    tier: u8,
) -> Result<Vec<&'a Candidate<'a>>> {
    let mut picks: Vec<&Candidate<'a>> = Vec::with_capacity(3);
    let mut weak = 0u32;
    let mut covered = 0u32;
    for slot in 0_u32..3 {
        let score = |c: &Candidate<'_>| {
            let p = c.species;
            let stats = &p.base_stats;
            let theme = station
                .affinity
                .iter()
                .any(|&kind| p.type1 == kind || p.type2 == kind);
            let role = match slot {
                0 if theme => 500,
                0 => 0,
                1 => i32::from(stats.hp + stats.defense + stats.special_defense) / 7,
                _ => {
                    let lead = &picks[0].species.base_stats;
                    let mixed = (stats.attack > stats.special_attack)
                        != (lead.attack > lead.special_attack);
                    i32::from(stats.speed) / 2 + if mixed { 24 } else { 0 }
                }
            };
            let target = 470 + u16::from(tier) * 12;
            let balance = i32::from(c.strength.abs_diff(target));
            let overlap = i32::from(picks.iter().any(|other| other.species.type1 == p.type1));
            let shared = (weak & c.weak).count_ones() as i32;
            let safe = (weak & !covered & c.resists).count_ones() as i32;
            let roll = league::mix(seed ^ (slot << 24) ^ u32::from(p.int_id)) % 76;
            role + roll as i32 - balance - overlap * 80
                + (safe - shared) * (9 + i32::from(tier) * 3)
        };
        let pick = cards
            .iter()
            .filter(|card| !used.contains(&card.species.int_id))
            .filter(|card| !picks.iter().any(|p| p.species.id == card.species.id))
            .max_by_key(|card| score(card))
            .context("not enough distinct active species for a Soudan set")?;
        weak |= pick.weak;
        covered |= pick.resists;
        picks.push(pick);
    }
    Ok(picks)
}

pub(super) fn draw(
    data: &GameDataSet,
    seed: u32,
    start: u32,
    stations: &[Station; BOUTS],
    hosts: &[&Trainer],
) -> Result<Vec<Vec<Pokemon>>> {
    let cards = pool(data)?;
    let mut shift = Vec::with_capacity(BOUTS);
    let mut used = BTreeSet::new();
    // Reserve the keeper's signature trio *before* drawing earlier stops.
    for n in 1..=BOUTS {
        if let Some(team) = keeper(start.saturating_add(n as u32)) {
            used.extend(
                team.iter()
                    .filter_map(|slot| data.pokemon.get(slot.id).map(|p| p.int_id)),
            );
        }
    }
    for (i, &station) in stations.iter().enumerate() {
        let win = start.saturating_add(i as u32 + 1);
        let key = league::mix(seed ^ 0x27a0_0000 ^ i as u32);
        let profile = TrainerBattleProfile::for_class(&hosts[i].trainer_class);
        // Tighten the stat and coverage targets in the last two drifts
        // and again at the stope. Late streaks settle at the same ceiling.
        let tier = ((win - 1) / BOUTS as u32 + u32::from(i >= 4) + u32::from(i == 6))
            .min(6) as u8;
        let lineup = if let Some(fixed) = keeper(win) {
            fixed
                .iter()
                .map(|slot| {
                    cards
                        .iter()
                        .find(|c| c.species.id == slot.id)
                        .with_context(|| format!("inactive Soudan keeper partner {}", slot.id))
                })
                .collect::<Result<Vec<_>>>()?
        } else {
            trio(&cards, &used, station, key, tier)?
        };
        used.extend(lineup.iter().map(|c| c.species.int_id));
        let dv = if keeper(win).is_some() {
            15
        } else {
            (9 + tier + u8::from(i == BOUTS - 1)).min(15)
        };
        let mut team = Vec::with_capacity(3);
        for card in lineup {
            let dvs = Dv::from_non_hp(dv, dv, dv, dv);
            let mut partner = league::build(data, card.species, 50, dvs)?;
            loadouts::equip(data, &mut partner, &card.moves, profile, win, key, &team)?;
            team.push(partner);
        }
        shift.push(team);
    }
    Ok(shift)
}

