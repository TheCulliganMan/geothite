//! Ryan's post-League singles team. Both ends of the lineup are rod catches.
use crystal_core::battle::start::TrainerBattleStart;
use crystal_core::models::pokemon::StatExperience;
use crystal_core::models::{
    Dv, LearnedMove, Trainer, TrainerPartyPokemon, calculate_stats, max_move_pp,
};

use crate::GameDataSet;

struct Partner {
    species: &'static str,
    level: u8,
    item: &'static str,
    // HP, Attack, Defense, Speed and Special, using the same five stat
    // experience counters as a player's trained partners.
    training: [u16; 5],
    moves: [&'static str; 4],
}

// Keep the ace last so the level curve has a single, stable reference point.
// The battle AI can still bring it in early on a favorable matchup.
const PARTY: [Partner; 6] = [
    // Slow down faster sweepers and cover the team's special defenses.
    // Surf punishes a Ground switch into the two Electric moves.
    Partner {
        species: "PADDARRAY",
        level: 86,
        item: "MAGNET",
        training: [36_864, 4_096, 25_600, 57_600, 50_176],
        moves: ["THUNDERBOLT", "SURF", "THUNDER_WAVE", "LIGHT_SCREEN"],
    },
    // A free switch into Ground, Normal or Fighting. Confusion can stack
    // with paralysis. Hypnosis catches fresh opponents trying to switch in.
    Partner {
        species: "GLOAMOWL",
        level: 87,
        item: "SPELL_TAG",
        training: [25_600, 41_616, 16_384, 57_600, 41_616],
        moves: ["SHADOW_BALL", "GALE_ARC", "CONFUSE_RAY", "HYPNOSIS"],
    },
    // Stop a setup sweep. Bog Siphon uses its stronger physical attack,
    // while Giga Drain hits Water/Ground walls on the special side.
    Partner {
        species: "MOSQUITAN",
        level: 88,
        item: "LEFTOVERS",
        training: [57_600, 36_864, 50_176, 16_384, 36_864],
        moves: ["BOG_SIPHON", "POISON_JAB", "GIGA_DRAIN", "HAZE"],
    },
    // Immune to Electric and Dragon. Thaw Song clears party status,
    // including burns that would otherwise blunt Crappeller's sweep.
    Partner {
        species: "WAYWOLF",
        level: 89,
        item: "SOFT_SAND",
        training: [41_616, 57_600, 36_864, 20_736, 25_600],
        moves: ["EARTHQUAKE", "PLAY_ROUGH", "EXTREMESPEED", "THAW_SONG"],
    },
    // Pressure both defenses. Slash has a high critical rate and gives
    // Borealynx a physical answer to special walls that resist Fire and Ice.
    Partner {
        species: "BOREALYNX",
        level: 90,
        item: "SCOPE_LENS",
        training: [25_600, 41_616, 16_384, 65_535, 57_600],
        moves: ["RIMEBRAND", "ICE_BEAM", "SLASH", "AURORA_DOME"],
    },
    // All three attacks benefit from Swords Dance. Tip-Up Strike has
    // priority against faster opponents and covers Grass and Dragon.
    Partner {
        species: "CRAPPELLER",
        level: 94,
        item: "MIRACLEBERRY",
        training: [57_600, 65_535, 41_616, 36_864, 50_176],
        moves: ["WATERFALL", "IRON_HEAD", "TIP_UP_STRIKE", "SWORDS_DANCE"],
    },
];

/// Builds Ryan at his minimum levels for the Minnesota challenge scaler.
/// The house scripts supply both battle outcomes and their dialogue.
///
/// Earlier packs can contain the cabin without the full regional roster.
pub(super) fn trainer(data: &GameDataSet) -> Option<Trainer> {
    let champion = data.trainers.get("MN_CHAMPION")?;
    if !data.items.contains_key("FULL_RESTORE")
        || PARTY.iter().any(|member| {
            !data.minnesota_dex_members().any(|id| id == member.species)
                || !data.pokemon.contains_key(member.species)
                || !data.items.contains_key(member.item)
                || member.moves.iter().any(|&id| !data.moves.contains_key(id))
        })
    {
        return None;
    }
    let party = PARTY
        .iter()
        .map(|member| TrainerPartyPokemon {
            species: member.species.into(),
            level: member.level,
            item: Some(member.item.into()),
            moves: member
                .moves
                .iter()
                .map(|&name| LearnedMove {
                    name: name.into(),
                    current_pp: max_move_pp(data.moves[name].pp, 3),
                    pp_ups: 3,
                })
                .collect(),
            dvs: Dv::from_non_hp(15, 15, 15, 15),
        })
        .collect();

    Some(Trainer {
        name: "RYAN".into(),
        trainer_id: super::TRAINER.into(),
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

/// Compute stats at the final scaled levels. Battle activation takes a
/// separate copy of the lead, so update it along with the reserve party.
pub(crate) fn apply_training(start: &mut TrainerBattleStart) {
    for (mon, member) in start.enemy_party.iter_mut().zip(&PARTY) {
        let [hp, attack, defense, speed, special] = member.training;
        let exp = StatExperience { hp, attack, defense, speed, special };
        let stats = calculate_stats(&mon.species, mon.level, mon.dvs, exp);
        mon.hp_exp = hp;
        mon.attack_exp = attack;
        mon.defense_exp = defense;
        mon.speed_exp = speed;
        mon.special_exp = special;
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
