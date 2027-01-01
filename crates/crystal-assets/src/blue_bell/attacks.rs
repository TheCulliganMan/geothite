//! Append physical attacks to the verified Northstar move table. Indices of
//! previously learned moves and their presentation programs remain unchanged.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::battle::damage::MoveCategory;
use crystal_core::models::Move;
use crystal_core::systems::learnsets::LearnsetEntry;

use crate::GameDataSet;

struct Attack {
    id: &'static str,
    label: &'static str,
    template: &'static str,
    animation: &'static str,
    kind: &'static str,
    power: u16,
    accuracy: u8,
    pp: u8,
}

const ATTACKS: [Attack; 3] = [
    Attack {
        id: "ICICLE_CRASH", label: "Icicle Crash", template: "STOMP",
        animation: "ICE_SHARD", kind: "ICE", power: 85, accuracy: 90, pp: 10,
    },
    Attack {
        id: "HIGH_HORSEPOWER", label: "High Horsepower", template: "STRENGTH",
        animation: "EARTHQUAKE", kind: "GROUND", power: 95, accuracy: 95, pp: 10,
    },
    Attack {
        id: "GLACIAL_STOMP", label: "Glacial Stomp", template: "STOMP",
        animation: "BLIZZARD", kind: "ICE", power: 95, accuracy: 100, pp: 10,
    },
];

/// Extend the web and native catalogs with the same power, accuracy and effects.
///
/// # Errors
/// Rejects a missing base effect, occupied move ID or overflowing index.
pub fn add_moves(moves: &mut BTreeMap<String, Move>) -> Result<()> {
    let mut index = moves.values().map(|m| m.source_index).max().context("empty move table")?;
    for attack in &ATTACKS {
        index = index.checked_add(1).context("move table full")?;
        let mut row = moves.get(attack.template).context("missing ox attack effect")?.clone();
        row.source_index = index;
        row.name = attack.id.into();
        row.move_type = attack.kind.into();
        row.power = attack.power;
        row.accuracy = attack.accuracy;
        row.pp = attack.pp;
        ensure!(moves.insert(attack.id.into(), row).is_none(), "occupied move {}", attack.id);
    }
    Ok(())
}

/// Keep older partners' actual move slots intact. Newly encountered adults
/// finish with both types of STAB, Ground coverage and the signature stomp.
pub fn lessons(rows: &mut Vec<LearnsetEntry>) {
    rows.retain(|row| !matches!(row.1.as_str(),
        "ICICLE_CRASH" | "HIGH_HORSEPOWER" | "GLACIAL_STOMP"));
    // Keep every earlier lesson available from the Move Reminder.
    for row in rows.iter_mut() {
        row.0 = match (row.0, row.1.as_str()) {
            (37, "EARTHQUAKE") => 31,
            (41, "ENDURE") => 33,
            (46, "REVERSAL") => 35,
            (50, "DOUBLE_EDGE") => 36,
            (30, "PLAY_ROUGH") => 41,
            _ => row.0,
        };
    }
    rows.extend([
        LearnsetEntry(37, "ICICLE_CRASH".into()),
        LearnsetEntry(46, "HIGH_HORSEPOWER".into()),
        LearnsetEntry(50, "GLACIAL_STOMP".into()),
    ]);
    rows.sort_by_key(|row| row.0);
}

pub(crate) fn install(data: &mut GameDataSet) -> Result<()> {
    add_moves(&mut data.moves)?;
    for attack in &ATTACKS {
        let index = usize::from(data.moves[attack.id].source_index);
        ensure!(data.move_names.len() + 1 == index && data.battle_animation_table.len() == index,
            "misaligned Northstar attack tables");
        let source = data.moves.get(attack.animation).context("ox attack animation")?;
        let program = data.battle_animation_table[usize::from(source.source_index)].clone();
        data.battle_animation_table.push(program);
        data.move_names.push(attack.label.into());
        data.type_categories.moves.insert(attack.id.into(), MoveCategory::Physical);
    }
    lessons(data.learnsets.get_mut("BABEHEMOTH").context("Blue Ox learnset")?);
    Ok(())
}
