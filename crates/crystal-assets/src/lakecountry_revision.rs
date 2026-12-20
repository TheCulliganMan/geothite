//! Regional level-up lessons and their appearances in authored trainer parties.

use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use crystal_core::battle::damage::MoveCategory;
use crystal_core::battle::turn;
use crystal_core::models::{LearnedMove, Move};
use serde::Deserialize;

use crate::northstar_move_balance::{self, Learner};
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, LoadedCompiledGamePack, lakecountry_animations, northstar_friend};

use crate::lakecountry_lessons::SOURCE;

const PREVIOUS_MOVES: usize = 291;

#[derive(Deserialize)]
struct Catalog {
    schema_version: u16,
    id: String,
    moves: Vec<Lesson>,
    training: Vec<Training>,
}

#[derive(Deserialize)]
struct Training {
    move_id: String,
    #[serde(flatten)]
    learner: Learner,
}

#[derive(Deserialize)]
struct Lesson {
    id: String,
    display_name: String,
    description: String,
    kind: String,
    category: MoveCategory,
    battle: Move,
    learners: Vec<Learner>,
    trainer: TrainerLesson,
}

#[derive(Deserialize)]
struct TrainerLesson {
    id: String,
    runtime_name: String,
    replaces: String,
}

fn catalog() -> Result<Catalog> {
    let catalog: Catalog = serde_json::from_str(SOURCE)?;
    ensure!(
        catalog.schema_version == 1
            && catalog.id == northstar_friend::LAKECOUNTRY
            && catalog
                .moves
                .iter()
                .map(|entry| entry.id.as_str())
                .eq(lakecountry_animations::NEW_MOVES),
        "expected all sixty Lake Country lessons in animation order"
    );
    let mut trainers = BTreeSet::new();
    let mut names = BTreeSet::new();
    for (index, entry) in catalog.moves.iter().enumerate() {
        let battle = &entry.battle;
        ensure!(
            entry.kind == "regional"
                && !entry.display_name.trim().is_empty()
                && names.insert(entry.display_name.as_str())
                && entry.display_name.len() <= 12
                && entry.learners.iter().all(|learner| {
                    crystal_core::models::move_data::allows_signature(&learner.runtime_name, &entry.id)
                })
                && !entry.description.trim().is_empty()
                && battle.name == entry.id
                && usize::from(battle.source_index) == PREVIOUS_MOVES + index + 1
                && (entry.category == MoveCategory::Status) == (battle.power == 0)
                && battle.power <= 120
                && (1..=100).contains(&battle.accuracy)
                && (1..=40).contains(&battle.pp)
                && battle.effect_chance <= 100
                && turn::battle_move_effect_is_supported(&battle.effect)
                && trainers.insert(&entry.trainer.id)
                && entry.trainer.id.starts_with("MN_")
                && entry
                    .learners
                    .iter()
                    .any(|l| l.runtime_name == entry.trainer.runtime_name),
            "invalid Lake Country definition for {}",
            entry.id
        );
    }
    Ok(catalog)
}

/// Add Lake Country moves to the standard and hosted Polish editions.
/// Both resulting packs accept idle checkpoints from either parent and from
/// the first Lake Country edition.
///
/// # Errors
/// Rejects mismatched editions, invalid lessons, incomplete animations or
/// differences between the standard game and the expected hosted overlays.
pub fn build_lakecountry_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    crate::northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::POLISH_PAIR,
        35,
        northstar_friend::LAKECOUNTRY,
        install,
    )
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let data = &pack.data;
    crate::modern_move_split_modpack::verify_modern_categories(data)?;
    ensure!(
        data.moves.len() == PREVIOUS_MOVES
            && data.move_names.len() == PREVIOUS_MOVES
            && data.type_categories.moves.len() == PREVIOUS_MOVES
            && data.battle_animation_table.len() == PREVIOUS_MOVES + 1,
        "incomplete Polish move tables"
    );
    let roster = RegionalRoster::current()?;
    let catalog = catalog()?;
    for row in catalog.training {
        northstar_move_balance::teach(pack, &roster, &row.learner, &row.move_id, None)?;
    }
    for entry in catalog.moves {
        let id = entry.id;
        let data = &mut pack.data;
        let priority = turn::move_priority(&entry.battle, &data.move_priorities)
            .map_err(|err| anyhow::anyhow!("priority for {id}: {err:?}"))?;
        ensure!(
            !data.moves.contains_key(&id)
                && priority
                    == data.move_priorities.base_priority
                        + i8::from(entry.battle.effect == "PRIORITY_HIT"),
            "duplicate move or unexpected priority for {id}"
        );
        data.move_names.push(entry.display_name);
        data.type_categories
            .moves
            .insert(id.clone(), entry.category);
        data.moves.insert(id.clone(), entry.battle);
        data.battle_animation_table
            .push(crate::minnesota_signature_animations::animation_label(&id));
        for learner in entry.learners {
            northstar_move_balance::teach(pack, &roster, &learner, &id, None)?;
        }
        teach_trainer(pack, &roster, &entry.trainer, &id)
            .with_context(|| format!("{} on {}", id, entry.trainer.id))?;
    }
    pack.report.moves = pack.data.moves.len();
    lakecountry_animations::install(&mut pack.data, &mut pack.runtime_files)?;
    let labels = &pack.data.battle_animation_table[1..];
    ensure!(
        labels.len() == pack.report.moves
            && labels.iter().collect::<BTreeSet<_>>().len() == labels.len()
            && labels.iter().all(|label| pack
                .data
                .battle_animations
                .get(label)
                .is_some_and(|script| !script.is_empty())),
        "every move needs its own animation"
    );
    Ok(())
}

// Authored parties bypass default moves. Exchange only the chosen slot,
// preserving type coverage, support slots, held items and the rest of the team.
fn teach_trainer(
    pack: &mut CompiledGamePack,
    roster: &RegionalRoster,
    lesson: &TrainerLesson,
    id: &str,
) -> Result<()> {
    let team = pack.data.trainers.get(&lesson.id).context("trainer")?;
    for member in &team.party {
        ensure!(
            roster.target(pack, &member.species, Some(member.level))? == member.species,
            "unavailable team member {}",
            member.species
        );
    }
    let data = &mut pack.data;
    let member = data
        .trainers
        .trainers
        .get_mut(&lesson.id)
        .and_then(|team| {
            team.party
                .iter_mut()
                .find(|m| m.species == lesson.runtime_name)
        })
        .context("trainer's learner")?;
    let previous = data.moves.get(&lesson.replaces).context("original move")?;
    let battle = &data.moves[id];
    ensure!(
        (previous.power == 0) == (battle.power == 0)
            && (battle.power == 0 || previous.move_type == battle.move_type)
            && data.learnsets[&member.species]
                .iter()
                .any(|row| row.0 <= member.level && row.1 == id)
            && !member.moves.iter().any(|slot| slot.name == id),
        "ineligible lesson for {} at level {}",
        member.species,
        member.level
    );
    let slot = member
        .moves
        .iter_mut()
        .find(|slot| slot.name == lesson.replaces)
        .context("original trainer move slot")?;
    *slot = LearnedMove {
        name: id.into(),
        current_pp: battle.pp,
        pp_ups: 0,
    };
    Ok(())
}

#[cfg(test)]
#[path = "lakecountry_tests.rs"]
mod tests;
