//! Cabin challengers' evaluation of the competitive planner's public simulations.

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

/// Both counters reset on entry. Giving a fresh opponent a free turn risks
/// setup, especially when Ryan can already attack from a healthy position.
/// All margins use the planner's scale of 1,000 points per full HP bar.
pub(crate) fn switch_margin(state: &BattleCombatState) -> i32 {
    if state.enemy_turns_taken == 0 && state.player_turns_taken > 0 {
        return 750;
    }
    let healthy = state.enemy.status.is_none() && state.enemy.hp > state.enemy.max_hp / 2;
    let boosted = state.player.stat_boosts.values().any(|&stage| stage > 0);
    if healthy && (state.player_turns_taken == 0 || boosted) {
        1_050
    } else {
        175
    }
}

/// Keep a Full Restore for a more valuable turn while teammates remain.
/// A sleeping partner would otherwise lose its action. On the last partner
/// there is no future teammate to save the item for.
pub(crate) fn restore_margin(state: &BattleCombatState) -> i32 {
    const RESERVE_VALUE: i32 = 550;
    let active = &state.enemy;
    if state.living_reserve_indices(BattleSide::Enemy).next().is_none() {
        0
    } else if active.status.is_none() && active.hp > active.max_hp / 2 {
        RESERVE_VALUE * 2
    } else if active.status.as_deref() == Some("SLEEP") && active.sleep_turns > 1 {
        RESERVE_VALUE / 2
    } else {
        RESERVE_VALUE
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
    let foe = &state.player;
    if foe.hp > 0 {
        // A burn cuts the damage of a physical attacker beyond the search
        // horizon. Its value falls as the target approaches a knockout.
        if foe.status.as_deref() == Some("BURN") && foe.attack >= foe.special_attack {
            score += 270 * i32::from(foe.hp) / i32::from(foe.max_hp.max(1));
        }
        if foe.stat_boosts.get(&Stat::Attack).copied().unwrap_or(0) > 0 {
            score -= 135;
        }
        if state.player_leech_seed_source == Some(BattleSide::Enemy) {
            score += if state.player_spikes { 190 } else { 110 };
        }
        if foe.status.as_deref() == Some("SLEEP") {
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

// A revealed sleep move can use up two teammates' berries on a single pivot.
// Stay in to finish the exchange when awake, especially behind Safeguard.
pub(crate) fn adena_switch_margin(state: &BattleCombatState) -> i32 {
    let awake = state.enemy.status.as_deref() != Some("SLEEP");
    if awake && (state.enemy_safeguard_turns > 0 || showed_sleep(state)) {
        1_600
    } else if awake && state.enemy.hp > state.enemy.max_hp / 3 {
        650
    } else {
        switch_margin(state)
    }
}

fn showed_sleep(state: &BattleCombatState) -> bool {
    state.player_used_moves.iter().any(|id| {
        matches!(id.as_str(), "SPORE" | "SLEEP_POWDER" | "LOVELY_KISS" | "HYPNOSIS" | "SING")
    })
}

pub(crate) fn adena_position(data: &GameDataSet, state: &BattleCombatState) -> i32 {
    // The common planner values the immediate turn. Include the remaining
    // protected turns when weighing a screen against a damaging move.
    let turns = i32::from(state.enemy_safeguard_turns.min(4));
    // Wait for evidence before spending a healthy attacker's turn on coverage.
    let protection = if showed_sleep(state) { 220 } else { 45 };
    let wall = if state.player.attack >= state.player.special_attack { 90 } else { 20 };
    let screened = i32::from(state.enemy_reflect_turns.min(4)) * wall;
    position_value(data, state) + turns * protection + screened
}

// A slower partner facing a revealed sleep move risks immediately
// falling asleep again after a cure. Prefer a protected or faster reply.
pub(crate) fn adena_restore_margin(state: &BattleCombatState) -> i32 {
    if state.enemy_safeguard_turns == 0
        && showed_sleep(state)
        && state.enemy.status.as_deref() == Some("SLEEP")
        && state.enemy.speed <= state.player.speed
    {
        1_900
    } else {
        restore_margin(state)
    }
}
