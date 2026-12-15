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

// The picker is a native script menu. It never reorders the party or writes
// a rescue letter while the player is browsing.
pub(crate) const FIRST: &str = "VAR_MN_HELP_FIRST";
pub(crate) const NEXT: &str = "VAR_MN_HELP_NEXT";
pub(crate) const PREVIEW: &str = "VAR_MN_HELP_PREVIEW";
const SLOT: &str = "VAR_MN_HELP_SLOT";

fn candidate(state: &GameState, after: Option<usize>) -> Option<usize> {
    let party = &state.storage.party.pokemon;
    let start = after.map_or(0, |index| index + 1);
    (start..party.len()).chain(0..start).find(|&index| {
        party[index]
            .as_ref()
            .is_some_and(|mon| !mon.is_egg && mon.hp > 0)
    })
}

fn select(state: &mut GameState, index: Option<usize>, variable: &str) {
    let another = index.is_some() && candidate(state, index) != index;
    let script = &mut state.script_runtime;
    if let Some(slot) = index {
        let mon = state.storage.party.pokemon[slot]
            .as_ref()
            .expect("eligible helper");
        let name = if mon.nickname.is_empty() {
            &mon.species.id
        } else {
            &mon.nickname
        };
        // Even matching nicknames are distinct. The longest preview is
        // twelve characters, leaving room for the five-character prompt.
        script
            .named_buffers
            .insert(PREVIEW.into(), format!("{} {name}", slot + 1));
        script.variables.insert(SLOT.into(), slot.to_string());
    } else {
        script.variables.remove(SLOT);
        script.named_buffers.remove(PREVIEW);
    }
    script
        .variables
        .insert(variable.to_owned(), u8::from(another).to_string());
}

pub(crate) fn read(state: &mut GameState, variable: &str) {
    if !matches!(variable, FIRST | NEXT | "VAR_MN_FIELD_PARTNER")
        && !variable.starts_with("VAR_MN_PARTNER_")
    {
        return;
    }
    let slot = state
        .script_runtime
        .variables
        .get(SLOT)
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&i| i < state.storage.party.pokemon.len());
    if matches!(variable, FIRST | NEXT) {
        let after = if variable == NEXT { slot } else { None };
        select(state, candidate(state, after), variable);
        return;
    }
    let remember = match variable {
        "VAR_MN_PARTNER_CELL"
        | "VAR_MN_PARTNER_BANK"
        | "VAR_MN_PARTNER_LADDER"
        | "VAR_MN_PARTNER_ROPE" => true,
        "VAR_MN_FIELD_PARTNER" => false,
        _ => return,
    };
    let party = &state.storage.party.pokemon;
    let partner = if remember && let Some(slot) = slot {
        party[slot].as_ref().filter(|mon| !mon.is_egg && mon.hp > 0)
    } else {
        party.iter().flatten().find(|mon| !mon.is_egg && mon.hp > 0)
    };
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
