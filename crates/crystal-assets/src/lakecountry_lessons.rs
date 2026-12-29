//! Older Windows packs embed the original Lake Country lesson table.
//! Apply the authored corrections after identity verification, never to save bytes.
use std::sync::OnceLock;

use serde::Deserialize;

use crystal_core::models::{Pokemon, max_move_pp};
use crystal_core::state::{BattleMemory, GameState};

use crate::GameDataSet;

pub(crate) const SOURCE: &str = include_str!("../../../planning/minnesota/pokemon/lakecountry-moves.json");

#[derive(Deserialize)]
struct Catalog {
    moves: Vec<Label>,
    training: Vec<Replacement>,
}

#[derive(Deserialize)]
struct Label {
    id: String,
    display_name: String,
    battle: Index,
}

#[derive(Deserialize)]
struct Index {
    source_index: u16,
}

#[derive(Deserialize)]
struct Replacement {
    runtime_name: String,
    level: u8,
    move_id: String,
}

fn catalog() -> &'static Catalog {
    static LESSONS: OnceLock<Catalog> = OnceLock::new();
    LESSONS.get_or_init(|| serde_json::from_str(SOURCE).expect("embedded Lake Country lessons"))
}

fn signatures() -> &'static [Label] {
    #[derive(Deserialize)]
    struct Signatures {
        moves: Vec<Label>,
    }
    static LABELS: OnceLock<Signatures> = OnceLock::new();
    &LABELS
        .get_or_init(|| {
            serde_json::from_str(crate::lakelight::SOURCE).expect("embedded Lakelight lessons")
        })
        .moves
}

/// The web guide also displays raw move IDs from historical packs.
pub fn display_name(id: &str) -> Option<&'static str> {
    catalog()
        .moves
        .iter()
        .chain(signatures())
        .find(|m| m.id == id)
        .map(|m| m.display_name.as_str())
}

/// Project a legacy pack row into the same lesson shown in the game.
pub fn lesson_at<'a>(species: &str, level: u8, id: &'a str) -> &'a str {
    if id != "CURD_CRUNCH" {
        return id;
    }
    for row in &catalog().training {
        if row.runtime_name == species && row.level == level {
            return &row.move_id;
        }
    }
    id
}

/// Patch only known pack entries. Unrecognized IDs, indices and authored
/// alternatives must not be silently overwritten.
pub fn apply(data: &mut GameDataSet) {
    if data.pokemon.contains_key("REVERLOON") {
        apply_labels(data, signatures());
    }
    if !data.pokemon.contains_key("CURDLET")
        || !data.moves.get("AGATE_PRISM").is_some_and(|m| m.source_index == 292)
    {
        return;
    }
    apply_labels(data, &catalog().moves);
    if !data.moves.get("CURD_CRUNCH").is_some_and(|m| m.source_index == 328) {
        return;
    }
    for row in &catalog().training {
        if data.moves.contains_key(&row.move_id)
            && let Some(lessons) = data.learnsets.get_mut(&row.runtime_name)
            && !lessons.iter().any(|learn| learn.1 == row.move_id)
            && let Some(old) = lessons.iter_mut()
                .find(|learn| learn.0 == row.level && learn.1 == "CURD_CRUNCH")
        {
            old.1.clone_from(&row.move_id);
        }
    }
    if let Some(script) = data.battle_animation_table.get(328)
        .and_then(|label| data.battle_animations.get_mut(label))
    {
        for line in script {
            if matches!(
                line.as_str(),
                "anim_sound 0, 1, SFX_COMET_PUNCH" | "anim_sound 0, 1, SFX_BITE"
            ) {
                *line = "anim_sound 0, 1, SFX_METRONOME".into();
            }
        }
    }
}

fn apply_labels(data: &mut GameDataSet, moves: &[Label]) {
    for m in moves {
        let i = m.battle.source_index;
        if data.moves.get(&m.id).is_some_and(|mov| mov.source_index == i)
            && let Some(old) = data.move_names.get_mut(usize::from(i) - 1)
            && *old != m.display_name
            && old.to_ascii_uppercase().replace(' ', "_") == m.id
        {
            old.clone_from(&m.display_name);
        }
    }
}

/// Battle memory and outstanding replacement prompts refer to exact slots.
/// Wait for the final outcome, including script-owned wild battles and links.
pub fn slots_in_use(state: &GameState) -> bool {
    !matches!(state.battle, BattleMemory::Inactive)
        || state.script_runtime.active_battle_combat.is_some()
        || state.pending_static_wild_terminal.is_some()
        || state.pending_move_learn.is_some()
        || !state.pending_move_learn_queue.is_empty()
        || state.link_session.link_mode != 0
}

/// Repair only the learned move on owned Minnesota partners, after the source
/// checksum has been checked. Never rewrite the save file or past family records.
pub fn restore_owned_moves(data: &GameDataSet, state: &mut GameState) -> bool {
    if slots_in_use(state)
        || !data.moves.get("CURD_CRUNCH").is_some_and(|m| m.source_index == 328)
        || !data.pokemon.contains_key("CURDLET")
    {
        return false;
    }
    let mut changed = false;
    for mon in state.storage.party.pokemon.iter_mut().flatten() {
        changed |= restore_partner(data, mon);
    }
    if changed {
        state.sync_party_from_storage();
    }
    for pc in &mut state.storage.pc_boxes {
        for mon in pc.pokemon.iter_mut().flatten() {
            changed |= restore_partner(data, mon);
        }
    }
    for site in std::iter::once(&mut state.day_care).chain(state.day_care_locations.values_mut()) {
        for mon in [&mut site.man.pokemon, &mut site.lady.pokemon]
            .into_iter()
            .flatten()
        {
            changed |= restore_partner(data, mon);
        }
    }
    changed
}

fn restore_partner(data: &GameDataSet, mon: &mut Pokemon) -> bool {
    // The family book identifies an incubating egg by its inherited moves.
    // The hatch step invokes us after matching that record.
    if mon.is_egg || mon.species.int_id <= 251 || mon.species.id == "CURDLET"
        || !mon.moves.iter().any(|m| m.name == "CURD_CRUNCH")
        || !data.minnesota_dex_members().any(|name| name == mon.species.id)
    {
        return false;
    }
    let Some(rows) = data.learnsets.get(&mon.species.id) else {
        return false;
    };
    let preferred = catalog().training.iter()
        .find(|row| row.runtime_name == mon.species.id)
        .map(|row| row.move_id.as_str());
    let mut changed = false;
    for i in 0..mon.moves.len() {
        if mon.moves[i].name != "CURD_CRUNCH" {
            continue;
        }
        // A shared level-up move can be inherited before its ordinary level.
        // Allow that only for the exact successor of the old shared lesson.
        // Descendants and duplicates prefer the latest unused legal attack.
        let replacement = rows.iter()
            .filter(|row| row.0 <= mon.level || Some(row.1.as_str()) == preferred)
            .filter(|row| row.1 != "CURD_CRUNCH")
            .filter(|row| !mon.moves.iter().any(|m| m.name == row.1))
            .filter_map(|row| data.moves.get(&row.1))
            .max_by_key(|mov| (Some(mov.name.as_str()) == preferred, mov.power > 0));
        if let Some(mov) = replacement {
            let slot = &mut mon.moves[i];
            slot.name.clone_from(&mov.name);
            slot.current_pp = slot.current_pp.min(max_move_pp(mov.pp, slot.pp_ups));
            changed = true;
        }
    }
    // A very young partner can already know every legal choice. In that
    // case close just the obsolete slot, never removing the last move.
    if mon.moves.iter().any(|m| m.name != "CURD_CRUNCH") {
        let count = mon.moves.len();
        mon.moves.retain(|m| m.name != "CURD_CRUNCH");
        changed |= count != mon.moves.len();
    }
    changed
}
