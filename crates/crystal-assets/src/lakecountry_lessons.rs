//! Older Windows packs embed the original Lake Country lesson table.
//! Apply the authored corrections after identity verification, never to save bytes.
use std::sync::OnceLock;

use serde::Deserialize;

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

/// The web guide also displays raw move IDs from historical packs.
pub fn display_name(id: &str) -> Option<&'static str> {
    catalog()
        .moves
        .iter()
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
    if !data.pokemon.contains_key("CURDLET")
        || !data.moves.get("AGATE_PRISM").is_some_and(|m| m.source_index == 292)
    {
        return;
    }
    for m in &catalog().moves {
        let i = m.battle.source_index;
        if data.moves.get(&m.id).is_some_and(|mov| mov.source_index == i)
            && let Some(old) = data.move_names.get_mut(usize::from(i) - 1)
            && *old != m.display_name
            && old.to_ascii_uppercase().replace(' ', "_") == m.id
        {
            old.clone_from(&m.display_name);
        }
    }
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
