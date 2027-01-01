//! Ryan's evaluation of the competitive planner's public simulations.

use std::collections::BTreeSet;

use crystal_core::battle::damage::MoveCategory;
use crystal_core::battle::turn::{BattleCombatState, BattleSide};
use crystal_core::models::Stat;

use crate::GameDataSet;

/// Fill at most one unknown slot with a plausible tactical reply. Always leave
/// room for the strongest attack. All inputs come from public species data,
/// field effects and moves the player has already shown.
pub(crate) fn anticipate_reply(
    data: &GameDataSet,
    legal: &BTreeSet<String>,
    seen: &mut Vec<String>,
    spikes: bool,
) {
    if seen.len() >= 3 {
        return;
    }
    let threats = [
        "RAPID_SPIN",
        "SPORE",
        "BELLY_DRUM",
        "SWORDS_DANCE",
        "SLEEP_POWDER",
        "ENCORE",
        "LEECH_SEED",
        "RECOVER",
    ];
    for id in threats {
        if (id != "RAPID_SPIN" || spikes)
            && legal.contains(id)
            && data.moves.contains_key(id)
            && !seen.iter().any(|name| name == id)
        {
            seen.push(id.to_owned());
            break;
        }
    }
}

/// Charge for giving the same opponent consecutive free turns. The counters
/// reset on entry, including forced replacement. An imminent knockout can
/// still justify getting out immediately. Spikes damage is already simulated.
pub(crate) fn switch_margin(state: &BattleCombatState) -> i32 {
    if state.enemy_turns_taken == 0 && state.player_turns_taken > 0 {
        750
    } else {
        175
    }
}

/// Score consequences beyond the two simulated turns. A full HP bar is
/// worth 1,000 points to the shared planner. Even the largest positional
/// advantage here must cost less than giving up a healthy partner.
pub(crate) fn position_value(data: &GameDataSet, state: &BattleCombatState) -> i32 {
    let mut score = 0;
    let mut reserves = 0;
    let mut can_block_spin = false;
    for (index, member) in state.enemy_party.iter().enumerate() {
        let active = index == state.enemy_party_index;
        let mon = if active { &state.enemy } else { member };
        if mon.hp == 0 || mon.is_egg {
            continue;
        }
        reserves += i32::from(!active);
        can_block_spin |= mon.species.type1 == "GHOST" || mon.species.type2 == "GHOST";
        if mon.hp > mon.max_hp / 2
            && mon.moves.iter().any(|m| m.name == "BELLY_DRUM" && m.current_pp > 0)
        {
            score += 100;
        }
    }

    // Estimate future switches from Ryan's own remaining resources. Never
    // use the player's bench. The common evaluator already awards 100 for Spikes.
    if state.player_spikes {
        score += 60 * reserves + 60 * i32::from(can_block_spin);
    }
    if state.player.hp > 0 {
        if state.player_leech_seed_source == Some(BattleSide::Enemy) {
            score += if state.player_spikes { 190 } else { 110 };
        }
        if state.player.status.as_deref() == Some("SLEEP") {
            score += 140;
        }
        if let Some(lock) = &state.player_encore
            && data.moves.get(&lock.move_name).is_some_and(|m| m.power == 0)
        {
            score += 80 * i32::from(lock.turns_remaining.min(3));
        }
    }

    // A priority sweep can continue after a knockout. Discount boosts when
    // burned or low enough to be picked off by opposing priority.
    let active = &state.enemy;
    if active.hp > 0
        && active.status.as_deref() != Some("BURN")
        && active.moves.iter().any(|m| {
            m.current_pp > 0
                && data.moves.get(&m.name).is_some_and(|attack| attack.effect == "PRIORITY_HIT")
                && data.type_categories.moves.get(&m.name) == Some(&MoveCategory::Physical)
        })
    {
        let attack = active.stat_boosts.get(&Stat::Attack).copied().unwrap_or(0);
        let weight = if active.hp > active.max_hp / 4 { 65 } else { 20 };
        score += weight * i32::from(attack.clamp(0, 4));
    }
    score.min(900)
}
