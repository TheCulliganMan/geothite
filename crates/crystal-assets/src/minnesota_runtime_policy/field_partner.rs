//! Beacon's field actions and saved credits. Each rescue keeps its own name
//! so a party change, evolution or later nickname cannot rewrite a letter.

use crystal_core::state::GameState;

// Script values are one-based. Zero is the solo route for an exhausted team.
// The original Beacon archive knows only the first four actions.
pub(crate) const ROLES: &[(&str, &str)] = &[
    ("GRASS", "Grass"),
    ("FIRE", "Fire"),
    ("WATER", "Water"),
    ("NORMAL", "Call"),
    ("ELECTRIC", "Electric"),
    ("ICE", "Ice"),
    ("BUG", "Bug"),
    ("ROCK", "Rock"),
    ("GROUND", "Ground"),
    ("STEEL", "Steel"),
    ("DARK", "Dark"),
    ("POISON", "Poison"),
    ("PSYCHIC_TYPE", "Psychic"),
    ("DRAGON", "Dragon"),
    ("GHOST", "Ghost"),
    ("FAIRY", "Fairy"),
];

pub(crate) fn read(state: &mut GameState, variable: &str) {
    let remember = match variable {
        "VAR_MN_PARTNER_CELL"
        | "VAR_MN_PARTNER_BANK"
        | "VAR_MN_PARTNER_LADDER"
        | "VAR_MN_PARTNER_ROPE" => true,
        "VAR_MN_FIELD_PARTNER" => false,
        _ => return,
    };
    let partner = state
        .storage
        .party
        .pokemon
        .iter()
        .flatten()
        .find(|mon| !mon.is_egg && mon.hp > 0);
    let role = if let Some(mon) = partner {
        let index = ROLES
            .iter()
            .position(|(kind, _)| *kind == mon.species.type1)
            .map_or(4, |index| index + 1);
        if remember {
            let name = if mon.nickname.is_empty() {
                &mon.species.id
            } else {
                &mon.nickname
            };
            state
                .script_runtime
                .named_buffers
                .insert(variable.to_owned(), name.clone());
            index
        } else {
            index.min(4)
        }
    } else {
        0
    };
    state
        .script_runtime
        .variables
        .insert(variable.to_owned(), role.to_string());
}
