//! Exclusive singles teams for the two post-League matches at the cabin.
use anyhow::{Context, Result, ensure};
use crystal_core::battle::start::TrainerBattleStart;
use crystal_core::models::pokemon::StatExperience;
use crystal_core::models::{
    Dv, LearnedMove, Pokemon, Trainer, TrainerPartyPokemon, calculate_stats, max_move_pp,
};

use crate::GameDataSet;

struct Partner {
    species: &'static str,
    item: &'static str,
    moves: [&'static str; 4],
}

impl Partner {
    fn at_level(&self, data: &GameDataSet, level: u8) -> Option<TrainerPartyPokemon> {
        let moves = self
            .moves
            .iter()
            .map(|&name| {
                Some(LearnedMove {
                    name: name.into(),
                    current_pp: max_move_pp(data.moves.get(name)?.pp, 3),
                    pp_ups: 3,
                })
            })
            .collect::<Option<_>>()?;
        Some(TrainerPartyPokemon {
            species: self.species.into(),
            level,
            item: Some(self.item.into()),
            moves,
            dvs: Dv::from_non_hp(15, 15, 15, 15),
        })
    }
}

// Bankmaw and Mosquitan can finish a weakened target before it moves.
// Keep the full six fixed across challenges, including the opening partner.
const PARTY: [Partner; 6] = [
    Partner {
        species: "BANKMAW",
        item: "MIRACLEBERRY",
        moves: ["TIP_UP_STRIKE", "SACRED_FIRE", "EARTHQUAKE", "EXTREMESPEED"],
    },
    Partner {
        species: "MOSQUITAN",
        item: "MIRACLEBERRY",
        moves: ["BOG_SIPHON", "POISON_JAB", "EARTHQUAKE", "EXTREMESPEED"],
    },
    Partner {
        species: "TACONARCH",
        item: "MIRACLEBERRY",
        moves: ["BOG_SIPHON", "SACRED_FIRE", "IRON_HEAD", "THUNDERPUNCH"],
    },
    Partner {
        species: "SHAWLTER",
        item: "MIRACLEBERRY",
        moves: ["SPORE", "LEECH_SEED", "LOON_ECHO", "MOONBLAST"],
    },
    Partner {
        species: "TORROUT",
        item: "MIRACLEBERRY",
        moves: ["SPORE", "DRAIN_PUNCH", "WATERFALL", "SWORDS_DANCE"],
    },
    Partner {
        species: "INVERVEIL",
        item: "MIRACLEBERRY",
        moves: ["ICE_BEAM", "TIP_UP_STRIKE", "AEROBLAST", "DESTINY_BOND"],
    },
];

const HARESKIFT: Partner = Partner {
    species: "HARESKIFT",
    item: "MINT_BERRY",
    moves: ["BANK_SHOT", "ICE_SHARD", "PLAY_ROUGH", "SNOW_FENCE"],
};

const ADENA_PARTY: [Partner; 6] = [
    Partner {
        species: "GLOAMOWL",
        item: "MINT_BERRY",
        moves: ["ENERGY_BALL", "GALE_ARC", "THUNDERBOLT", "COLD_SNAP"],
    },
    Partner {
        species: "WAYWOLF",
        item: "MINT_BERRY",
        moves: ["BONEMERANG", "REED_LASH", "RAIL_SPIKE", "RIMEBRAND"],
    },
    Partner {
        species: "REVERLOON",
        item: "MINT_BERRY",
        moves: ["DUSK_CHORUS", "SHADOW_BALL", "SUGAR_SURGE", "PSYCHIC_M"],
    },
    HARESKIFT,
    Partner {
        species: "CRAPPELLER",
        item: "LEFTOVERS",
        moves: ["SKY_FERRY", "PIKE_DRILL", "BELLY_DRUM", "AQUA_JET"],
    },
    Partner {
        species: "PYROPINE",
        item: "MINT_BERRY",
        moves: ["SPIKES", "SLEEP_POWDER", "FLAMETHROWER", "GIGA_DRAIN"],
    },
];

// Only used to resume battles saved with the original lineup.
const POLARISMA_TEAM: [Partner; 6] = [
    Partner {
        species: "POLARISMA",
        item: "MINT_BERRY",
        moves: ["SAFEGUARD", "PSYCHIC_M", "THUNDERBOLT", "COLD_SNAP"],
    },
    Partner {
        species: "WAYWOLF",
        item: "MINT_BERRY",
        moves: ["BONEMERANG", "MEGAHORN", "RAIL_SPIKE", "RIMEBRAND"],
    },
    Partner {
        species: "REVERLOON",
        item: "MINT_BERRY",
        moves: ["DUSK_CHORUS", "SHADOW_BALL", "SURF", "SAP_FLARE"],
    },
    HARESKIFT,
    Partner {
        species: "CRAPPELLER",
        item: "MINT_BERRY",
        moves: ["MAGNETIC_RAIL", "PIKE_DRILL", "BELLY_DRUM", "AQUA_JET"],
    },
    Partner {
        species: "PYROPINE",
        item: "MINT_BERRY",
        moves: ["SPIKES", "SLEEP_POWDER", "FLAMETHROWER", "ENERGY_BALL"],
    },
];

// Only used to resume a saved battle that started with this roster.
const INVERVEIL_TEAM: [Partner; 6] = [
    Partner {
        species: "INVERVEIL",
        item: "MIRACLEBERRY",
        moves: ["SPORE", "SPIKES", "ENCORE", "AEROBLAST"],
    },
    Partner {
        species: "SHAWLTER",
        item: "LEFTOVERS",
        moves: ["SHADOW_BALL", "THUNDERBOLT", "ICE_BEAM", "DESTINY_BOND"],
    },
    Partner {
        species: "MOSQUITAN",
        item: "LEFTOVERS",
        moves: ["BOG_SIPHON", "POISON_JAB", "EARTHQUAKE", "HAZE"],
    },
    Partner {
        species: "BARBELISK",
        item: "LEFTOVERS",
        moves: ["SACRED_FIRE", "LEECH_SEED", "RECOVER", "THAW_SONG"],
    },
    Partner {
        species: "WAYWOLF",
        item: "MIRACLEBERRY",
        moves: ["SPORE", "BELLY_DRUM", "EXTREMESPEED", "EARTHQUAKE"],
    },
    Partner {
        species: "CRAPPELLER",
        item: "MIRACLEBERRY",
        moves: ["WATERFALL", "THUNDERPUNCH", "TIP_UP_STRIKE", "SWORDS_DANCE"],
    },
];

/// Older packs can include the cabin without the complete regional battle catalog.
pub(super) fn trainer(data: &GameDataSet) -> Option<Trainer> {
    challenger(data, super::TRAINER, "RYAN", "FISHER", "MUSIC_MN_TIGHT_LINE", &PARTY)
}

pub(super) fn adena(data: &GameDataSet) -> Option<Trainer> {
    challenger(
        data,
        super::ADENA_TRAINER,
        "ADENA",
        "COOLTRAINERF",
        "MUSIC_MN_EYES_UP",
        &ADENA_PARTY,
    )
}

fn challenger(
    data: &GameDataSet,
    id: &str,
    name: &str,
    class: &str,
    approach: &str,
    members: &[Partner; 6],
) -> Option<Trainer> {
    let champion = data.trainers.get("MN_CHAMPION")?;
    if !data.items.contains_key("FULL_RESTORE")
        || members.iter().any(|member| {
            !data.minnesota_dex_members().any(|id| id == member.species)
                || !data.pokemon.contains_key(member.species)
                || !data.items.contains_key(member.item)
        })
    {
        return None;
    }
    let party = members.iter().map(|member| member.at_level(data, 100)).collect::<Option<_>>()?;

    Some(Trainer {
        name: name.into(),
        trainer_id: id.into(),
        // Class and approach music are checked against existing saves. The
        // final battle selects its own policy and score by trainer ID.
        trainer_class: class.into(),
        party,
        win_quote: String::new(),
        lose_quote: String::new(),
        // Each slot is spent independently by the competitive trainer AI.
        items: vec![Some("FULL_RESTORE".into()), Some("FULL_RESTORE".into())],
        base_reward: champion.base_reward,
        ai_move_flags: champion.ai_move_flags,
        ai_item_switch_flags: champion.ai_item_switch_flags,
        ai_layers: champion.ai_layers.clone(),
        encounter_music: approach.into(),
    })
}

/// Select a complete historical lineup for the normal save identity check.
/// Never source expected moves or individual levels from saved slots.
pub(crate) fn prior_opponent(
    data: &GameDataSet,
    trainer: &Trainer,
    saved: &[Pokemon],
    scaled: bool,
) -> Result<Option<Trainer>> {
    if trainer.trainer_id == super::TRAINER
        && saved.first().is_some_and(|p| p.species.id == "PADDARRAY")
    {
        let ace = saved.last().context("missing Ryan's ace")?.level;
        return paddarray_team(data, trainer, ace, scaled).map(Some);
    }
    let lineup = match trainer.trainer_id.as_str() {
        super::TRAINER => &INVERVEIL_TEAM,
        super::ADENA_TRAINER => &POLARISMA_TEAM,
        _ => return Ok(None),
    };
    if saved
        .iter()
        .map(|p| p.species.id.as_str())
        .eq(lineup.iter().map(|p| p.species))
    {
        return saved_team(data, trainer, lineup).map(Some);
    }
    Ok(None)
}

fn saved_team(data: &GameDataSet, trainer: &Trainer, lineup: &[Partner; 6]) -> Result<Trainer> {
    let mut previous = trainer.clone();
    previous.party = lineup
        .iter()
        .map(|member| member.at_level(data, 100))
        .collect::<Option<_>>()
        .context("missing move in saved cabin challenge")?;
    Ok(previous)
}

fn paddarray_team(
    data: &GameDataSet,
    trainer: &Trainer,
    ace: u8,
    scaled: bool,
) -> Result<Trainer> {
    ensure!(ace == 94 || (scaled && (95..=100).contains(&ace)), "invalid Ryan level");
    let previous = [
        (86, "PADDARRAY", "MAGNET", ["THUNDERBOLT", "SURF", "THUNDER_WAVE", "LIGHT_SCREEN"]),
        (87, "GLOAMOWL", "SPELL_TAG", ["SHADOW_BALL", "GALE_ARC", "CONFUSE_RAY", "HYPNOSIS"]),
        (88, "MOSQUITAN", "LEFTOVERS", ["BOG_SIPHON", "POISON_JAB", "GIGA_DRAIN", "HAZE"]),
        (89, "WAYWOLF", "SOFT_SAND", ["EARTHQUAKE", "PLAY_ROUGH", "EXTREMESPEED", "THAW_SONG"]),
        (90, "BOREALYNX", "SCOPE_LENS", ["RIMEBRAND", "ICE_BEAM", "SLASH", "AURORA_DOME"]),
        (94, "CRAPPELLER", "MIRACLEBERRY", ["WATERFALL", "IRON_HEAD", "TIP_UP_STRIKE", "SWORDS_DANCE"]),
    ];
    let mut original = trainer.clone();
    original.party = previous
        .into_iter()
        .map(|(level, species, item, moves)| {
            Partner { species, item, moves }.at_level(data, level + (ace - 94))
        })
        .collect::<Option<_>>()
        .context("missing move in Ryan's saved challenge")?;
    Ok(original)
}

/// Apply the same maximum stat experience available to trained player partners.
/// Battle activation stores a separate copy of the lead.
pub(crate) fn apply_training(start: &mut TrainerBattleStart) {
    let exp = StatExperience {
        hp: u16::MAX,
        attack: u16::MAX,
        defense: u16::MAX,
        speed: u16::MAX,
        special: u16::MAX,
    };
    for mon in &mut start.enemy_party {
        let stats = calculate_stats(&mon.species, mon.level, mon.dvs, exp);
        mon.hp_exp = exp.hp;
        mon.attack_exp = exp.attack;
        mon.defense_exp = exp.defense;
        mon.speed_exp = exp.speed;
        mon.special_exp = exp.special;
        mon.max_hp = stats.max_hp;
        mon.hp = stats.max_hp;
        mon.attack = stats.attack;
        mon.defense = stats.defense;
        mon.speed = stats.speed;
        mon.special_attack = stats.special_attack;
        mon.special_defense = stats.special_defense;
    }
    start.enemy_pokemon.clone_from(&start.enemy_party[0]);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use anyhow::{Context, Result};
    use crystal_core::battle::start::materialize_trainer_party;
    use crystal_core::models::Trainer;

    use super::{INVERVEIL_TEAM, POLARISMA_TEAM, paddarray_team, saved_team, trainer};

    #[test]
    fn adena_and_ryan_have_distinct_teams() {
        let mut species = BTreeSet::new();
        let mut moves = BTreeSet::new();
        for member in &super::ADENA_PARTY {
            assert!(species.insert(member.species));
            assert!(member.moves.iter().all(|&name| moves.insert(name)));
            for opponent in &super::PARTY {
                assert_ne!(member.species, opponent.species);
                assert_ne!(member.item, opponent.item);
                assert!(member.moves.iter().all(|name| !opponent.moves.contains(name)));
            }
        }
    }

    #[test]
    #[ignore = "requires CRYSTAL_MINNESOTA_BATTLE_TEST_PACK"]
    fn saved_challenge_accepts_only_complete_lineups() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_MINNESOTA_BATTLE_TEST_PACK").context("Northstar pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let data = pack.data();
        let current = trainer(data).context("Ryan's team")?;
        let make = |team: &Trainer| {
            materialize_trainer_party(
                team,
                &data.pokemon,
                &data.learnsets,
                &data.moves,
                &data.growth_rates,
            )
            .map_err(|e| anyhow::anyhow!("{e}"))
        };
        let party = make(&current)?;
        assert_eq!(party.len(), 6);
        assert_eq!(party[0].species.id, "BANKMAW");
        assert!(party.iter().all(|p| p.level == 100));
        data.validate_saved_trainer_enemy_party(&current, &party, &party[0])?;
        let adena = super::adena(data).context("Adena's team")?;
        let challengers = make(&adena)?;
        assert_eq!(challengers.len(), 6);
        assert!(challengers.iter().all(|p| p.level == 100 && p.item.is_some()));
        data.validate_saved_trainer_enemy_party(&adena, &challengers, &challengers[0])?;
        let mut original = make(&saved_team(data, &adena, &POLARISMA_TEAM)?)?;
        data.validate_saved_trainer_enemy_party(&adena, &original, &original[0])?;
        assert!(data.validate_saved_trainer_enemy_party(&current, &original, &original[0]).is_err());
        original[1].moves.clone_from(&challengers[1].moves);
        assert!(data.validate_saved_trainer_enemy_party(&adena, &original, &original[0]).is_err());
        let mut saved = make(&saved_team(data, &current, &INVERVEIL_TEAM)?)?;
        data.validate_saved_trainer_enemy_party(&current, &saved, &saved[0])?;
        assert!(data.validate_saved_trainer_enemy_party(&adena, &saved, &saved[0]).is_err());
        saved[1].moves = party[1].moves.clone();
        assert!(data.validate_saved_trainer_enemy_party(&current, &saved, &saved[0]).is_err());
        let scaled = data.uses_scaled_trainer("", &current.trainer_id);
        let cap = if scaled { 100 } else { 94 };
        for ace in 94..=cap {
            let original = paddarray_team(data, &current, ace, scaled)?;
            let mut saved = make(&original)?;
            assert_eq!(saved[0].level, ace - 8);
            data.validate_saved_trainer_enemy_party(&current, &saved, &saved[0])?;
            saved[2].moves = party[2].moves.clone();
            assert!(data.validate_saved_trainer_enemy_party(&current, &saved, &saved[0]).is_err());
        }
        Ok(())
    }
}
