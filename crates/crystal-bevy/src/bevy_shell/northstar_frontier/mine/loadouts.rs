//! Each opponent uses four legal moves at level 50. Score real attacks
//! using their move category, then reserve room for the trainer's tactics.
use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, TrainerBattleProfile};
use crystal_core::battle::damage;
use crystal_core::models::{LearnedMove, Move, Pokemon, PokemonSpecies, move_data};
use crystal_core::northstar::frontier::{GOLD_STREAK, SILVER_STREAK};

use super::super::league;

pub(super) struct Set {
    pub id: &'static str,
    moves: [&'static str; 4],
    item: &'static str,
}

// At silver, Noctector screens the slow, physically sturdy pair. Bankmaw
// can take the Electric and Rock attacks aimed at the opening flier.
const SILVER: [Set; 3] = [
    Set {
        id: "NOCTECTOR",
        moves: ["GALE_ARC", "PSYCHIC_M", "LIGHT_SCREEN", "TOXIC"],
        item: "MIRACLEBERRY",
    },
    Set {
        id: "BANKMAW",
        moves: ["EARTHQUAKE", "WATERFALL", "ROCK_SLIDE", "CRUNCH"],
        item: "SOFT_SAND",
    },
    Set {
        id: "FORTIGARD",
        moves: ["PSYCHIC_M", "ROCK_SLIDE", "AURORA_DOME", "REFLECT"],
        item: "LEFTOVERS",
    },
];

// At gold, slowing a threat helps Taconarch close. Ice and Fire moves
// aimed at Cyprielle give Borealynx room to enter and use its speed.
const GOLD: [Set; 3] = [
    Set {
        id: "CYPRIELLE",
        moves: ["FAIR_RIBBON", "GIGA_DRAIN", "STUN_SPORE", "PSYCHIC_M"],
        item: "LEFTOVERS",
    },
    Set {
        id: "BOREALYNX",
        moves: ["ICE_BEAM", "FLAMETHROWER", "QUICK_ATTACK", "BITE"],
        item: "NEVERMELTICE",
    },
    Set {
        id: "TACONARCH",
        moves: ["ORE_FANG", "EARTHQUAKE", "IRON_TAIL", "ROCK_SLIDE"],
        item: "MIRACLEBERRY",
    },
];

pub(super) fn keeper(win: u32) -> Option<&'static [Set; 3]> {
    match win {
        SILVER_STREAK => Some(&SILVER),
        GOLD_STREAK => Some(&GOLD),
        _ => None,
    }
}

pub(super) fn legal_moves<'a>(
    data: &'a GameDataSet,
    species: &PokemonSpecies,
) -> Result<Vec<&'a Move>> {
    let mut moves = league::move_pool(data, species, 50)?;
    moves.retain(|m| {
        move_data::allows_signature(&species.id, &m.name)
            && !matches!(
                m.name.as_str(),
                "STRUGGLE"
                    | "DREAM_EATER"
                    | "SNORE"
                    | "SLEEP_TALK"
                    | "HYPER_BEAM"
                    | "SOLARBEAM"
                    | "FISSURE"
                    | "GUILLOTINE"
                    | "HORN_DRILL"
                    | "ZAP_CANNON"
                    | "HIDDEN_POWER"
                    | "FRUSTRATION"
                    | "RETURN"
            )
    });
    moves.sort_by_key(|m| m.source_index);
    moves.dedup_by_key(|m| m.source_index);
    Ok(moves)
}

fn tactics(profile: TrainerBattleProfile) -> &'static [&'static str] {
    match profile {
        TrainerBattleProfile::Endurance => &[
            "RECOVER", "SYNTHESIS", "LEECH_SEED", "TOXIC", "REFLECT", "AURORA_DOME",
        ],
        TrainerBattleProfile::Setup => &["SWORDS_DANCE", "AGILITY", "GROWTH", "BARRIER"],
        TrainerBattleProfile::Disruption => {
            &["SLEEP_POWDER", "GLARE", "CONFUSE_RAY", "STUN_SPORE", "TOXIC"]
        }
        TrainerBattleProfile::Switching => &["SPIKES", "LIGHT_SCREEN", "REFLECT", "THUNDER_WAVE"],
        TrainerBattleProfile::Offensive => &["SWORDS_DANCE", "EXTREMESPEED", "MACH_PUNCH"],
        TrainerBattleProfile::Balanced | TrainerBattleProfile::Ryan | TrainerBattleProfile::Adena => &[
            "THUNDER_WAVE", "GLARE", "LIGHT_SCREEN", "CONFUSE_RAY", "RECOVER",
        ],
    }
}

pub(super) fn equip(
    data: &GameDataSet,
    mon: &mut Pokemon,
    pool: &[&Move],
    profile: TrainerBattleProfile,
    win: u32,
    seed: u32,
    team: &[Pokemon],
) -> Result<()> {
    let p = &mon.species;
    let mut attacks = Vec::new();
    for &m in pool.iter().filter(|m| m.power > 1) {
        let physical = damage::is_physical_move(&data.type_categories, m)
            .map_err(|err| anyhow::anyhow!("Soudan move category: {err:?}"))?;
        let offense = if physical {
            p.base_stats.attack
        } else {
            p.base_stats.special_attack
        };
        let native = m.move_type == p.type1 || m.move_type == p.type2;
        let quality = u64::from(m.power.min(115))
            * u64::from(m.accuracy.max(1))
            * u64::from(offense)
            * if native { 3 } else { 2 };
        let variety = league::mix(seed ^ u32::from(p.int_id) ^ u32::from(m.source_index)) % 16;
        attacks.push((quality * (100 + u64::from(variety)), m, physical));
    }
    attacks.sort_by_key(|(score, ..)| std::cmp::Reverse(*score));
    let &(_, strongest, physical) = attacks.first().context("no legal Soudan attack")?;
    let slot = team.len();
    let fixed = keeper(win).map(|team| &team[slot]);
    let mut chosen = Vec::with_capacity(4);
    // Resolve the keeper's plan through the same legal pool. If a lesson
    // changes in a pack update, fill the open slot from the rest of the pool.
    let find = |id: &str| pool.iter().copied().find(|m| m.name == id);
    if let Some(set) = fixed {
        chosen.extend(set.moves.into_iter().filter_map(find));
    }
    if chosen.len() < 4 && !chosen.contains(&strongest) {
        chosen.push(strongest);
    }
    if fixed.is_none()
        && let Some(option) = tactics(profile)
            .iter()
            .copied()
            .filter(|&id| (id != "SWORDS_DANCE" || physical) && (id != "GROWTH" || !physical))
            .filter_map(find)
            .find(|m| !chosen.contains(m))
    {
        chosen.push(option);
    }
    for &(_, m, _) in &attacks {
        if chosen.len() < 4 && !chosen.iter().any(|s| s.power > 1 && s.move_type == m.move_type) {
            chosen.push(m);
        }
    }
    for m in attacks.iter().map(|&(_, m, _)| m).chain(pool.iter().copied()) {
        if chosen.len() == 4 {
            break;
        }
        if !chosen.contains(&m) {
            chosen.push(m);
        }
    }
    ensure!(chosen.len() == 4, "incomplete moves for {}", p.id);
    mon.moves = chosen
        .iter()
        .map(|m| LearnedMove {
            name: m.name.clone(),
            current_pp: m.pp,
            pp_ups: 0,
        })
        .collect();

    let attack = strongest.move_type.as_str();
    let boost = match attack {
        "WATER" => "MYSTIC_WATER",
        "FIRE" => "CHARCOAL",
        "GRASS" => "MIRACLE_SEED",
        "ELECTRIC" => "MAGNET",
        "ROCK" => "HARD_STONE",
        "GROUND" => "SOFT_SAND",
        "STEEL" => "METAL_COAT",
        "FLYING" => "SHARP_BEAK",
        "ICE" => "NEVERMELTICE",
        "PSYCHIC_TYPE" => "TWISTEDSPOON",
        "FIGHTING" => "BLACKBELT_I",
        "POISON" => "POISON_BARB",
        "GHOST" => "SPELL_TAG",
        "DRAGON" => "DRAGON_FANG",
        "DARK" => "BLACKGLASSES",
        "BUG" => "SILVERPOWDER",
        _ => "SCOPE_LENS",
    };
    let preferred = match slot {
        0 => "MIRACLEBERRY",
        1 => "LEFTOVERS",
        _ => "GOLD_BERRY",
    };
    let first = match fixed {
        Some(set) => set.item,
        None if slot == 2 || (win < SILVER_STREAK && seed % 3 == 0) => boost,
        _ => preferred,
    };
    let item = [first, preferred, "GOLD_BERRY", "LEFTOVERS", "MIRACLEBERRY", "SCOPE_LENS"]
        .into_iter()
        .find(|&id| {
            data.items.contains_key(id) && team.iter().all(|m| m.item.as_deref() != Some(id))
        })
        .context("not enough different Soudan held items")?;
    mon.item = Some(item.into());
    Ok(())
}
