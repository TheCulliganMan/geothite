//! Reconcile only the known legacy type pairs in a compatible checkpoint.
//! The runtime still checks the entire species record against the destination.

use crystal_assets::GameDataSet;
use crystal_core::models::pokemon::StatExperience;
use crystal_core::models::{Pokemon, PokemonSpecies, calculate_stats};
use crystal_core::state::{BattleMemory, GameState};

// The active pack's checksum did not change. Current slots can therefore
// contain the old species in both storage and a suspended battle.
pub(crate) fn restore_species_typings(data: &GameDataSet, state: &mut GameState) {
    let repair = |species: &mut PokemonSpecies| {
        let Some(current) = data.pokemon.get(&species.id) else {
            return;
        };
        if species == current {
            return;
        }
        let mut revised = species.clone();
        let prior = GameDataSet::normalize_northstar_species_record(&mut revised);
        let balance = GameDataSet::normalize_dex_balance_record(&mut revised);
        if (prior || balance) && revised == *current {
            *species = revised;
        }
    };
    // A suspended combat owns its exact already-calculated turn stats;
    // keep those numbers intact. Idle partners receive the reviewed base
    // stats now, retaining damage, HP=0, PP, move identities, status and DV.
    let idle = !crystal_assets::lakecountry_lessons::slots_in_use(state);
    let stats_changed = std::cell::Cell::new(false);
    visit_owned(state, |mon| {
        let old = mon.species.base_stats;
        repair(&mut mon.species);
        if idle && old != mon.species.base_stats {
            stats_changed.set(true);
            let stats = calculate_stats(
                &mon.species,
                mon.level,
                mon.dvs,
                StatExperience {
                    hp: mon.hp_exp,
                    attack: mon.attack_exp,
                    defense: mon.defense_exp,
                    speed: mon.speed_exp,
                    special: mon.special_exp,
                },
            );
            let damage = mon.max_hp.saturating_sub(mon.hp);
            mon.hp = if mon.hp == 0 {
                0
            } else {
                stats.max_hp.saturating_sub(damage).max(1)
            };
            mon.max_hp = stats.max_hp;
            mon.attack = stats.attack;
            mon.defense = stats.defense;
            mon.speed = stats.speed;
            mon.special_attack = stats.special_attack;
            mon.special_defense = stats.special_defense;
        }
    });
    if stats_changed.get() {
        state.sync_party_from_storage();
    }
    match &mut state.battle {
        BattleMemory::Inactive => {}
        BattleMemory::Wild {
            enemy_pokemon,
            enemy_party,
            ..
        }
        | BattleMemory::StaticWild {
            enemy_pokemon,
            enemy_party,
            ..
        }
        | BattleMemory::Trainer {
            enemy_pokemon,
            enemy_party,
            ..
        } => {
            repair(&mut enemy_pokemon.species);
            for mon in enemy_party {
                repair(&mut mon.species);
            }
        }
    }
    if let Some(combat) = &mut state.script_runtime.active_battle_combat {
        repair(&mut combat.player.species);
        repair(&mut combat.enemy.species);
        for mon in combat
            .player_party
            .iter_mut()
            .chain(&mut combat.enemy_party)
        {
            repair(&mut mon.species);
        }
        for transform in combat
            .player_transform
            .iter_mut()
            .chain(&mut combat.enemy_transform)
        {
            repair(&mut transform.species);
        }
    }
}

fn update(pokemon: &mut Pokemon) {
    let species = &mut pokemon.species;
    if species.type1 == "FIRE"
        && matches!(
            (species.id.as_str(), species.type2.as_str()),
            ("HISSIP", "FIRE") | ("CROSSPOUT" | "CONTRAKETT", "DARK")
        )
    {
        species.type2 = "WATER".into();
    }
}

pub(super) fn update_turtles(state: &mut GameState) {
    visit_owned(state, update);
}

fn visit_owned(state: &mut GameState, update: impl Fn(&mut Pokemon)) {
    for pokemon in state.storage.party.pokemon.iter_mut().flatten() {
        update(pokemon);
    }
    for pc_box in &mut state.storage.pc_boxes {
        for pokemon in pc_box.pokemon.iter_mut().flatten() {
            update(pokemon);
        }
    }
    for site in std::iter::once(&mut state.day_care).chain(state.day_care_locations.values_mut()) {
        for pokemon in [&mut site.man.pokemon, &mut site.lady.pokemon, &mut site.egg]
            .into_iter()
            .flatten()
        {
            update(pokemon);
        }
    }
    let contest = &mut state.bug_contest;
    for pokemon in contest
        .party_backup
        .iter_mut()
        .chain(&mut contest.caught_mon)
        .chain(&mut contest.pending_caught_mon)
    {
        update(pokemon);
    }
}

#[cfg(test)]
mod creature_progression_tests {
    use super::*;
    use crystal_core::models::{BaseStats, Dv, LearnedMove};
    #[test]
    fn quality_creature_migration_preserves_moves_damage_and_fainted_state() {
        let mut old = PokemonSpecies::new_for_tests(
            "MAYQUIP",
            BaseStats {
                hp: 36,
                attack: 39,
                defense: 31,
                speed: 64,
                special_attack: 53,
                special_defense: 39,
            },
        );
        old.int_id = 314;
        let mut current = old.clone();
        assert!(GameDataSet::normalize_northstar_species_record(
            &mut current
        ));
        let mut data = GameDataSet::default();
        data.pokemon.insert(current.id.clone(), current.clone());
        let mut state = GameState::default();
        let mut a = Pokemon::new_for_tests(old.clone(), 15, Dv::default());
        a.hp = a.max_hp - 7;
        a.moves = vec![LearnedMove {
            name: "TACKLE".into(),
            current_pp: 3,
            pp_ups: 1,
        }];
        let mut b = a.clone();
        b.hp = 0;
        let before = a.moves.clone();
        assert!(state.storage.party.add_pokemon(a));
        assert!(state.storage.party.add_pokemon(b));
        state.sync_party_from_storage();
        restore_species_typings(&data, &mut state);
        let a = state.storage.party.pokemon[0].as_ref().unwrap();
        let b = state.storage.party.pokemon[1].as_ref().unwrap();
        assert_eq!(a.species, current);
        assert_eq!(a.max_hp - a.hp, 7);
        assert_eq!(a.moves, before);
        assert_eq!(b.hp, 0);
        assert_eq!(b.species, current);
        let mut foreign = old;
        foreign.base_stats.hp += 1;
        assert!(!GameDataSet::normalize_northstar_species_record(
            &mut foreign
        ));
    }
}

#[cfg(test)]
mod dex_balance_migration_tests {
    use super::*;
    use crystal_core::models::{BaseStats, Dv, LearnedMove};
    #[test]
    fn dex_balance_voyagear_saved_move_damage_and_faint_are_preserved() {
        let old = PokemonSpecies::new_for_tests(
            "VOYAGEAR",
            BaseStats {
                hp: 90,
                attack: 115,
                defense: 90,
                speed: 85,
                special_attack: 60,
                special_defense: 90,
            },
        );
        let mut old = old;
        old.int_id = 263;
        let mut current = old.clone();
        assert!(GameDataSet::normalize_dex_balance_record(&mut current));
        let mut data = GameDataSet::default();
        data.pokemon.insert(current.id.clone(), current.clone());
        let mut state = GameState::default();
        let mut partner = Pokemon::new_for_tests(old.clone(), 38, Dv::default());
        partner.hp = partner.max_hp - 9;
        partner.moves = vec![LearnedMove {
            name: "ROCK_SMASH".into(),
            current_pp: 4,
            pp_ups: 1,
        }];
        let moves = partner.moves.clone();
        let mut fainted = partner.clone();
        fainted.hp = 0;
        assert!(state.storage.party.add_pokemon(partner));
        assert!(state.storage.party.add_pokemon(fainted));
        state.sync_party_from_storage();
        restore_species_typings(&data, &mut state);
        let a = state.storage.party.pokemon[0].as_ref().unwrap();
        let b = state.storage.party.pokemon[1].as_ref().unwrap();
        assert_eq!(a.species, current);
        assert_eq!(a.max_hp - a.hp, 9);
        assert_eq!(a.moves, moves);
        assert_eq!(b.hp, 0);
        assert_eq!(b.species, current);
        assert_eq!(a.species.base_stats.speed, 60);
        assert_eq!(a.species.base_stats.attack, 125);
        let mut foreign = old;
        foreign.base_stats.hp += 1;
        assert!(!GameDataSet::normalize_dex_balance_record(&mut foreign));
    }
}
