//! Level-up progression for the active Northstar roster.

use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use crystal_core::battle::damage::MoveCategory;
use crystal_core::battle::turn;
use crystal_core::models::Move;
use crystal_core::systems::learnsets::LearnsetEntry;
use serde::Deserialize;

use crate::CompiledGamePack;
use crate::northstar_regional_roster::RegionalRoster;

const MANIFEST: &str = "northstar-moves-v1";
const SOURCE: &str = include_str!("../../../planning/minnesota/pokemon/northstar-moves.json");

#[derive(Deserialize)]
struct Catalog {
    schema_version: u16,
    id: String,
    moves: Vec<Definition>,
    training: Vec<Training>,
}

#[derive(Deserialize)]
struct Definition {
    id: String,
    display_name: String,
    category: MoveCategory,
    animation_donor: String,
    battle: Move,
    learners: Vec<Learner>,
}

#[derive(Deserialize)]
pub(crate) struct Learner {
    species_id: String,
    pub(crate) runtime_name: String,
    pub(crate) level: u8,
}

#[derive(Deserialize)]
struct Training {
    move_id: String,
    #[serde(flatten)]
    learner: Learner,
    previous_level: Option<u8>,
}

fn catalog() -> Result<Catalog> {
    let catalog: Catalog = serde_json::from_str(SOURCE)?;
    ensure!(
        catalog.schema_version == 1 && catalog.id == MANIFEST && catalog.moves.len() == 7,
        "invalid Northstar move supplement"
    );
    let mut names = BTreeSet::new();
    for (index, definition) in catalog.moves.iter().enumerate() {
        let battle = &definition.battle;
        ensure!(
            names.insert(&definition.id)
                && definition.id == battle.name
                && !definition.display_name.trim().is_empty()
                && usize::from(battle.source_index) == 273 + index
                && definition.category != MoveCategory::Status
                && (60..=75).contains(&battle.power)
                && battle.accuracy == 100
                && (10..=20).contains(&battle.pp)
                && battle.effect_chance <= 20
                && turn::battle_move_effect_is_supported(&battle.effect)
                && !definition.learners.is_empty(),
            "invalid Northstar move {}",
            definition.id
        );
    }
    Ok(catalog)
}

/// Extend the starter-signature pack before installing the animation programs.
/// Reject incomplete presentation tables and unreachable or duplicate lessons.
pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let catalog = catalog()?;
    let roster = RegionalRoster::current()?;
    let data = &pack.data;
    crate::modern_move_split_modpack::verify_modern_categories(data)?;
    ensure!(
        data.moves.len() == 272
            && data.type_categories.moves.len() == 272
            && data.move_names.len() == 272
            && data.battle_animation_table.len() == 273
            && data
                .moves
                .values()
                .map(|m| m.source_index)
                .collect::<BTreeSet<_>>()
                == (1..=272).collect(),
        "Northstar requires the complete starter-signature move and animation tables"
    );

    // The campaign parent predates the approved Fire/Water turtle redesign.
    for name in ["HISSIP", "CROSSPOUT", "CONTRAKETT"] {
        let species = pack
            .data
            .pokemon
            .get_mut(name)
            .context("softshell turtle")?;
        ensure!(
            roster.allowed.contains(name)
                && species.type1 == "FIRE"
                && matches!(species.type2.as_str(), "FIRE" | "DARK" | "WATER"),
            "unexpected softshell turtle typing for {name}"
        );
        species.type2 = "WATER".into();
    }
    pack.data.normalize_northstar_species();
    for row in catalog.training {
        teach(
            pack,
            &roster,
            &row.learner,
            &row.move_id,
            row.previous_level,
        )?;
    }
    for definition in catalog.moves {
        let data = &mut pack.data;
        let id = definition.id;
        let donor = data
            .moves
            .get(&definition.animation_donor)
            .with_context(|| format!("missing presentation donor for {id}"))?;
        let slot = data.battle_animation_table[usize::from(donor.source_index)].clone();
        let priority = turn::move_priority(&definition.battle, &data.move_priorities)
            .map_err(|error| anyhow::anyhow!("priority for {id}: {error:?}"))?;
        ensure!(
            priority == data.move_priorities.base_priority && !data.moves.contains_key(&id),
            "unexpected priority or duplicate move {id}"
        );
        data.move_names.push(definition.display_name);
        data.battle_animation_table.push(slot);
        data.type_categories
            .moves
            .insert(id.clone(), definition.category);
        data.moves.insert(id.clone(), definition.battle);
        for learner in definition.learners {
            teach(pack, &roster, &learner, &id, None)?;
        }
    }
    pack.report.moves = pack.data.moves.len();
    Ok(())
}

pub(crate) fn teach(
    pack: &mut CompiledGamePack,
    roster: &RegionalRoster,
    learner: &Learner,
    move_id: &str,
    previous_level: Option<u8>,
) -> Result<()> {
    let name = &learner.runtime_name;
    let level = learner.level;
    ensure!(
        roster.target(pack, name, Some(level))? == *name
            && pack.data.moves.contains_key(move_id)
            && (1..=100).contains(&level),
        "unavailable lesson {name} / {move_id} at {level}"
    );
    let number = pack.data.pokemon[name]
        .int_id
        .checked_sub(251)
        .context("regional species")?;
    let evolves_at = pack
        .data
        .evolutions
        .0
        .get(name)
        .context("regional evolution table")?
        .iter()
        .filter_map(|e| e.level)
        .min()
        .unwrap_or(100);
    ensure!(
        learner.species_id == format!("MN_{number:03}") && level <= evolves_at,
        "incorrect species ID or late lesson {name} / {move_id}"
    );
    let rows = pack
        .data
        .learnsets
        .get_mut(name)
        .context("regional learnset")?;
    ensure!(
        !rows.iter().any(|row| row.0 == level),
        "another lesson already occupies {name} level {level}"
    );
    match (previous_level, rows.iter_mut().find(|row| row.1 == move_id)) {
        (None, None) => rows.push(LearnsetEntry(level, move_id.into())),
        (Some(old), Some(row)) if row.0 == old && level < old => row.0 = level,
        _ => anyhow::bail!("unexpected previous lesson for {name} / {move_id}"),
    }
    rows.sort_by_key(|row| row.0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{RegionalRoster, catalog};

    #[test]
    fn northstar_move_balance_uses_distinct_active_lessons() {
        let catalog = catalog().expect("valid extension after starter signatures");
        let roster = RegionalRoster::current().expect("active roster");
        let mut lessons = BTreeSet::new();
        for (id, learner) in catalog
            .moves
            .iter()
            .flat_map(|m| m.learners.iter().map(|l| (&m.id, l)))
            .chain(catalog.training.iter().map(|t| (&t.move_id, &t.learner)))
        {
            assert!(roster.allowed.contains(&learner.runtime_name));
            assert!(lessons.insert((id, &learner.runtime_name)));
            assert!((1..=55).contains(&learner.level));
        }
        assert_eq!(lessons.len(), 44);
    }
}
