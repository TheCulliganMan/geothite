//! Exclusive regional lessons, battle effects and synchronized audio.

use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use crystal_core::battle::damage::MoveCategory;
use crystal_core::battle::turn;
use crystal_core::models::{LearnedMove, Move};
use serde::Deserialize;

use crate::lakelight::{self, LAKELIGHT_MOVES, SOURCE};
use crate::northstar_move_balance::{self, Learner};
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, LoadedCompiledGamePack};

const PREVIOUS_MOVES: usize = 279;

#[derive(Deserialize)]
struct Catalog {
    schema_version: u16,
    id: String,
    moves: Vec<Signature>,
}

#[derive(Deserialize)]
struct Signature {
    id: String,
    display_name: String,
    archive_name: Option<String>,
    kind: String,
    category: MoveCategory,
    battle: Move,
    learners: [Learner; 1],
}

fn signatures() -> Result<Vec<Signature>> {
    let mut catalog: Catalog = serde_json::from_str(SOURCE)?;
    // The original Lakelight edition is a pinned parent of later packs.
    // Reproduce its table here. Live runtimes project the current labels.
    for entry in &mut catalog.moves {
        if let Some(name) = entry.archive_name.take() {
            entry.display_name = name;
        }
    }
    ensure!(
        catalog.schema_version == 1
            && catalog.id == lakelight::MANIFEST
            && catalog.moves.len() == LAKELIGHT_MOVES.len(),
        "expected the complete Lakelight signature catalog"
    );
    let mut species = BTreeSet::new();
    for (index, entry) in catalog.moves.iter().enumerate() {
        let id = LAKELIGHT_MOVES[index];
        let mov = &entry.battle;
        ensure!(
            entry.kind == "signature"
                && entry.id == id
                && mov.name == id
                && entry.display_name.to_ascii_uppercase().replace(' ', "_") == id
                && species.insert(&entry.learners[0].runtime_name)
                && usize::from(mov.source_index) == PREVIOUS_MOVES + index + 1
                && entry.category != MoveCategory::Status
                && (1..=120).contains(&mov.power)
                && mov.accuracy == 100
                && (1..=40).contains(&mov.pp)
                && mov.effect_chance <= 100
                && turn::battle_move_effect_is_supported(&mov.effect),
            "invalid signature definition or duplicate learner for {id}"
        );
    }
    Ok(catalog.moves)
}

/// Build a standard and hosted Lakelight pair on Harbor Wilds or Puzzle Gyms.
/// The Harbor branch first receives the earlier nine move lessons and scripts.
///
/// # Errors
/// Rejects unrecognized or mixed parents, unavailable lessons, missing art or
/// sound, and any disagreement between hosted overlays and the standard game.
pub fn build_lakelight_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let harbor = standard.pack_content_hash()? == lakelight::HARBOR[0].1;
    let (parents, schema) = if harbor {
        (lakelight::HARBOR, 18)
    } else {
        (lakelight::PUZZLE_GYMS, 20)
    };
    crate::northstar_journey_revision::build_pair(
        standard,
        hosted,
        parents,
        schema,
        lakelight::MANIFEST,
        |pack| {
            if harbor {
                crate::northstar_battles_revision::install_moves(pack)?;
            }
            install(pack)
        },
    )
}

pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let data = &pack.data;
    crate::modern_move_split_modpack::verify_modern_categories(data)?;
    ensure!(
        data.moves.len() == PREVIOUS_MOVES
            && data.move_names.len() == PREVIOUS_MOVES
            && data.type_categories.moves.len() == PREVIOUS_MOVES
            && data.battle_animation_table.len() == PREVIOUS_MOVES + 1,
        "incomplete Northstar battle tables"
    );
    let roster = RegionalRoster::current()?;
    for signature in signatures()? {
        let [learner] = signature.learners;
        let id = signature.id;
        let data = &mut pack.data;
        let species = data
            .pokemon
            .get(&learner.runtime_name)
            .context("missing learner")?;
        let mov = signature.battle;
        let priority = turn::move_priority(&mov, &data.move_priorities)
            .map_err(|err| anyhow::anyhow!("priority for {id}: {err:?}"))?;
        ensure!(
            !data.moves.contains_key(&id)
                && (mov.move_type == species.type1 || mov.move_type == species.type2)
                && priority
                    == data.move_priorities.base_priority + i8::from(mov.effect == "PRIORITY_HIT"),
            "unexpected typing, priority or duplicate move for {id}"
        );
        data.move_names.push(signature.display_name);
        data.type_categories
            .moves
            .insert(id.clone(), signature.category);
        data.moves.insert(id.clone(), mov);
        data.battle_animation_table
            .push(crate::minnesota_signature_animations::animation_label(&id));
        northstar_move_balance::teach(pack, &roster, &learner, &id, None)?;
    }
    pack.report.moves = pack.data.moves.len();
    teach_trainers(pack, &roster)?;
    crate::lakelight_sounds::install(pack)?;
    crate::lakelight_animations::install(&mut pack.data, &mut pack.runtime_files)?;
    let labels = &pack.data.battle_animation_table[1..];
    ensure!(
        labels.iter().collect::<BTreeSet<_>>().len() == labels.len()
            && labels
                .iter()
                .all(|key| pack.data.battle_animations.contains_key(key)),
        "each move needs an independent battle script"
    );
    Ok(())
}

// Authored trainer sets bypass the automatic four most recent lessons. Keep
// their coverage and setup choices, trading one attack for the same type.
fn teach_trainers(pack: &mut CompiledGamePack, roster: &RegionalRoster) -> Result<()> {
    for (trainer, species, old, new) in [
        ("MN_LEAGUE_1", "MOTHOSAIC", "PSYCHIC_M", "TILE_VEIL"),
        ("MN_CHAMPION", "CHOIRBOG", "SLUDGE_BOMB", "BOG_CHORD"),
        ("MN_GYM_2_MASTER", "THUNDRAZE", "THUNDERBOLT", "HERD_ROLL"),
        ("MN_GYM_3_MASTER", "POLARISMA", "THUNDERBOLT", "POLE_STAR"),
        ("MN_GYM_4_MASTER", "GOALOSSUS", "ICE_BEAM", "BANK_SHOT"),
        ("MN_GYM_4_MASTER", "RIVETQUEEN", "IRON_HEAD", "HIVE_RIVET"),
        ("MN_GYM_7_MASTER", "PYROPINE", "FLAMETHROWER", "SAP_FLARE"),
    ] {
        let Some(team) = pack.data.trainers.get(trainer) else {
            // Master challenges are exclusive to the Puzzle Gyms lineage.
            ensure!(trainer.ends_with("_MASTER"), "missing {trainer}");
            continue;
        };
        for member in &team.party {
            ensure!(
                roster.target(pack, &member.species, Some(member.level))? == member.species,
                "invalid regional team for {trainer}"
            );
        }
        let member = pack
            .data
            .trainers
            .trainers
            .get_mut(trainer)
            .and_then(|team| team.party.iter_mut().find(|m| m.species == species))
            .with_context(|| format!("missing {species} on {trainer}"))?;
        ensure!(
            pack.data.learnsets[species]
                .iter()
                .any(|row| row.0 <= member.level && row.1 == new)
                && !member.moves.iter().any(|m| m.name == new)
                && pack.data.moves[old].move_type == pack.data.moves[new].move_type,
            "illegal {new} for {trainer}"
        );
        let slot = member
            .moves
            .iter_mut()
            .find(|m| m.name == old)
            .with_context(|| format!("missing {old} on {trainer}'s {species}"))?;
        *slot = LearnedMove {
            name: new.into(),
            current_pp: pack.data.moves[new].pp,
            pp_ups: 0,
        };
    }
    Ok(())
}

#[cfg(test)]
#[path = "lakelight_tests.rs"]
mod tests;
