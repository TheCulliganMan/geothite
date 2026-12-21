//! Reconcile only the old second type stored in a compatible checkpoint.
//! The runtime still checks the entire species record against the destination.

use crystal_assets::GameDataSet;
use crystal_core::models::{Pokemon, PokemonSpecies};
use crystal_core::state::{BattleMemory, GameState};

// The active pack's checksum did not change. Current slots can therefore
// contain the old species in both storage and a suspended battle.
pub(crate) fn restore_portabeau(data: &GameDataSet, state: &mut GameState) {
    let Some(current) = data.pokemon.get("PORTABEAU") else {
        return;
    };
    if current.type1 != "WATER" || current.type2 != "WATER" {
        return;
    }
    let repair = |species: &mut PokemonSpecies| {
        if species.id == current.id && species.type1 == current.type1 && species.type2 == "NORMAL" {
            species.type2.clone_from(&current.type2);
        }
    };
    visit_owned(state, |mon| repair(&mut mon.species));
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
