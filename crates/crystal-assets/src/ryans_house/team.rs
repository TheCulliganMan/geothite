//! Ryan's post-League singles team. These sets are exclusive to this encounter.
use anyhow::{Context, Result, ensure};
use crystal_core::battle::start::TrainerBattleStart;
use crystal_core::models::pokemon::StatExperience;
use crystal_core::models::{
    Dv, LearnedMove, Trainer, TrainerPartyPokemon, calculate_stats, max_move_pp,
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

const PARTY: [Partner; 6] = [
    // Fast sleep creates the opening for Spikes. Encore punishes setup or recovery.
    Partner {
        species: "INVERVEIL",
        item: "MIRACLEBERRY",
        moves: ["SPORE", "SPIKES", "ENCORE", "AEROBLAST"],
    },
    // Block Rapid Spin and threaten a trade even at low HP.
    Partner {
        species: "SHAWLTER",
        item: "LEFTOVERS",
        moves: ["SHADOW_BALL", "THUNDERBOLT", "ICE_BEAM", "DESTINY_BOND"],
    },
    // Haze stops a sweep. Earthquake punishes Steel switch-ins to Poison Jab.
    Partner {
        species: "MOSQUITAN",
        item: "LEFTOVERS",
        moves: ["BOG_SIPHON", "POISON_JAB", "EARTHQUAKE", "HAZE"],
    },
    // Absorb Fire and Water, force switches with seed and burns, and cure the team.
    Partner {
        species: "BARBELISK",
        item: "LEFTOVERS",
        moves: ["SACRED_FIRE", "LEECH_SEED", "RECOVER", "THAW_SONG"],
    },
    // Pivot into Electric. Sleep buys a turn for Belly Drum and priority.
    Partner {
        species: "WAYWOLF",
        item: "MIRACLEBERRY",
        moves: ["SPORE", "BELLY_DRUM", "EXTREMESPEED", "EARTHQUAKE"],
    },
    // All three attacks use Attack. ThunderPunch catches bulky Water switch-ins.
    Partner {
        species: "CRAPPELLER",
        item: "MIRACLEBERRY",
        moves: ["WATERFALL", "THUNDERPUNCH", "TIP_UP_STRIKE", "SWORDS_DANCE"],
    },
];

/// Older packs can include the cabin without the complete regional battle catalog.
pub(super) fn trainer(data: &GameDataSet) -> Option<Trainer> {
    let champion = data.trainers.get("MN_CHAMPION")?;
    if !data.items.contains_key("FULL_RESTORE")
        || PARTY.iter().any(|member| {
            !data.minnesota_dex_members().any(|id| id == member.species)
                || !data.pokemon.contains_key(member.species)
                || !data.items.contains_key(member.item)
        })
    {
        return None;
    }
    let party = PARTY.iter().map(|member| member.at_level(data, 100)).collect::<Option<_>>()?;

    Some(Trainer {
        name: "RYAN".into(),
        trainer_id: super::TRAINER.into(),
        // Class and approach music are checked against existing saves. The
        // final battle selects its own policy and score by trainer ID.
        trainer_class: "FISHER".into(),
        party,
        win_quote: String::new(),
        lose_quote: String::new(),
        // Each slot is spent independently by the competitive trainer AI.
        items: vec![Some("FULL_RESTORE".into()), Some("FULL_RESTORE".into())],
        base_reward: champion.base_reward,
        ai_move_flags: champion.ai_move_flags,
        ai_item_switch_flags: champion.ai_item_switch_flags,
        ai_layers: champion.ai_layers.clone(),
        encounter_music: "MUSIC_MN_TIGHT_LINE".into(),
    })
}

/// Reconstruct the only earlier lineup for the regular save identity check.
/// The saved lead selects a version and the ace selects its level offset.
/// Never source the expected moves or individual levels from saved slots.
pub(crate) fn prior_opponent(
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
    use anyhow::{Context, Result};
    use crystal_core::battle::start::materialize_trainer_party;
    use crystal_core::models::Trainer;

    use super::{prior_opponent, trainer};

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
        assert!(party.iter().all(|p| p.level == 100));
        data.validate_saved_trainer_enemy_party(&current, &party, &party[0])?;
        let scaled = data.uses_scaled_trainer("", &current.trainer_id);
        let cap = if scaled { 100 } else { 94 };
        for ace in 94..=cap {
            let original = prior_opponent(data, &current, ace, scaled)?;
            let mut saved = make(&original)?;
            assert_eq!(saved[0].level, ace - 8);
            data.validate_saved_trainer_enemy_party(&current, &saved, &saved[0])?;
            saved[2].moves = party[2].moves.clone();
            assert!(data.validate_saved_trainer_enemy_party(&current, &saved, &saved[0]).is_err());
        }
        Ok(())
    }
}
