//! Reconcile only the old second type stored in a compatible idle checkpoint.
//! The runtime still checks the entire species record against the destination.

use crystal_core::models::Pokemon;
use crystal_core::state::GameState;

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
