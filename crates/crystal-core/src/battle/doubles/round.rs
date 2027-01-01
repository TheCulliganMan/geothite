//! Execute the initiative queue and pause it for mandatory switch choices.

use std::mem;

use super::targets::TargetContext;
use super::{Command, DoubleTarget, PendingTurn, Position, Rules, pair_mut};
use super::{effects, scene};
use crate::battle::damage::Weather;
use crate::battle::turn::{
    self, BattleAction, BattleCombatState, BattleEvent, BattleSide, BattleTurnError,
    BattleTurnOutcome,
};
use crate::random::BattleRandomSource;

const SIDES: [BattleSide; 2] = [BattleSide::Player, BattleSide::Enemy];

pub(super) fn positions() -> impl Iterator<Item = Position> {
    SIDES
        .into_iter()
        .flat_map(|side| [false, true].map(|partner| Position { side, partner }))
}

fn standing(state: &BattleCombatState, side: BattleSide) -> bool {
    state.pokemon(side).hp > 0 || state.partner(side).is_some_and(|mon| mon.hp > 0)
}

fn swap_both(state: &mut BattleCombatState) {
    for side in SIDES {
        state.swap_partner(side);
    }
}

fn sync_parties(
    state: &mut BattleCombatState,
    events: &[BattleEvent],
) -> Result<(), BattleTurnError> {
    turn::sync_active_combat_pokemon_into_parties(state, events)?;
    swap_both(state);
    turn::sync_active_combat_pokemon_into_parties(state, events)?;
    swap_both(state);
    Ok(())
}

pub(super) fn resolve(
    mut state: BattleCombatState,
    mut pending: PendingTurn,
    rules: &Rules<'_>,
    rng: &mut dyn BattleRandomSource,
    mut events: Vec<BattleEvent>,
) -> Result<BattleTurnOutcome, BattleTurnError> {
    let mut order = Vec::with_capacity(4);
    loop {
        // A spread attack resolves completely before replacing any target.
        collect_faints(&mut state, &mut pending);
        effects::release_inactive(&mut state);
        sync_parties(&mut state, &events)?;
        if !standing(&state, BattleSide::Player)
            && state
                .living_reserve_indices(BattleSide::Player)
                .next()
                .is_none()
        {
            break;
        }
        replace_enemies(&mut state, &mut pending, &mut events)?;
        if !standing(&state, BattleSide::Enemy) && standing(&state, BattleSide::Player) {
            break;
        }
        if state
            .living_reserve_indices(BattleSide::Player)
            .next()
            .is_some()
            && let Some(position) = positions()
                .find(|pos| pos.side == BattleSide::Player && pos.pokemon(&state).hp == 0)
        {
            pending.paused_partner = position.partner;
            position.focus(&mut state);
            pair_mut(&mut state).pending = Some(pending);
            return Ok(BattleTurnOutcome {
                state,
                order,
                events,
            });
        }
        if !standing(&state, BattleSide::Enemy) || pending.finished_effects {
            break;
        }
        if pending.remaining.is_empty() {
            end_of_round(&mut state, rules, rng, &mut events)?;
            pending.finished_effects = true;
            continue;
        }
        let command = pending.remaining.remove(0);
        let position = command.position;
        if command.actor != position.index(&state) || position.pokemon(&state).hp == 0 {
            continue;
        }
        execute(&mut state, &command, &mut pending, rules, rng, &mut events)?;
        pending.acted.push(position);
        order.push(position.side);
    }
    for side in SIDES {
        if state.pokemon(side).hp == 0 && standing(&state, side) {
            state.swap_partner(side);
        }
    }
    state.turn = state.turn.saturating_add(1);
    sync_parties(&mut state, &events)?;
    Ok(BattleTurnOutcome {
        state,
        order,
        events,
    })
}

fn collect_faints(state: &mut BattleCombatState, pending: &mut PendingTurn) {
    for position in positions() {
        let side = position.side;
        let index = position.index(state);
        if position.pokemon(state).hp > 0 || pending.fainted.contains(&(side, index)) {
            continue;
        }
        pending.fainted.push((side, index));
        scene::faint(state, position);
        let pair = pair_mut(state);
        pair.locked_targets
            .retain(|&(team, who, _)| (team, who) != (side, index));
        if side == BattleSide::Enemy {
            pair.defeated.push(index);
        } else {
            position.focus(state);
            state.player.status = None;
            state.player.sleep_turns = 0;
            state.player_spikes_zero_hp_unchecked = false;
            turn::apply_battle_faint_happiness(&mut state.player, state.enemy.level);
            position.focus(state);
        }
    }
}

fn replace_enemies(
    state: &mut BattleCombatState,
    pending: &mut PendingTurn,
    events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    let side = BattleSide::Enemy;
    for partner in [false, true] {
        let position = Position { side, partner };
        while position.pokemon(state).hp == 0 {
            let Some(party_index) = state.living_reserve_indices(side).next() else {
                break;
            };
            let before = scene::Field::capture(state);
            position.focus(state);
            turn::switch_battle_combat_pokemon_normally(state, side, party_index)?;
            events.push(BattleEvent::Switched { side, party_index });
            if turn::apply_switch_in_spikes(state, side, events) {
                events.push(BattleEvent::Fainted { side });
            }
            position.focus(state);
            scene::send_out(state, position, before);
            collect_faints(state, pending);
            sync_parties(state, events)?;
        }
    }
    Ok(())
}

fn execute(
    state: &mut BattleCombatState,
    command: &Command,
    pending: &mut PendingTurn,
    rules: &Rules<'_>,
    rng: &mut dyn BattleRandomSource,
    events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    let position = command.position;
    let before = scene::Field::capture(state);
    let side = position.side;
    let other = side.other();
    let action = &command.command.action;
    let last_action = !pending
        .remaining
        .iter()
        .any(|c| c.position.index(state) == c.actor && c.position.pokemon(state).hp > 0);
    position.focus(state);
    let move_name = turn::effective_action_move_name_for_priority(state, side, action)?;
    let data = move_name.as_ref().and_then(|name| rules.moves.get(name));
    let mut destination = command.command.target;
    if turn::battle_action_locked_before_menu(state, side)
        && let Some(&(_, _, target)) = pair_mut(state)
            .locked_targets
            .iter()
            .find(|&&(team, actor, _)| team == side && actor == command.actor)
    {
        destination = target;
    }
    let mut partner = destination == DoubleTarget::OtherOpponent;
    if let Some(data) = data {
        if matches!(data.effect.as_str(), "COUNTER" | "MIRROR_COAT" | "BIDE")
            && let Some((_, attacker)) = pending
                .damaged_by
                .iter()
                .rev()
                .find(|(victim, _)| *victim == position)
        {
            partner = attacker.partner;
        } else if data.effect == "RAMPAGE" || data.name == "STRUGGLE" {
            partner = rng.battle_random_byte() < 128;
        }
    }
    let mut target = Position {
        side: other,
        partner,
    };
    if target.pokemon(state).hp == 0 {
        target.partner = !target.partner;
    }
    let second = Position {
        side: other,
        partner: !target.partner,
    };
    let ally = Position {
        side,
        partner: !position.partner,
    };
    let prior = [other];
    let acted = pending.acted.contains(&target);
    target.focus(state);
    let pair = pair_mut(state);
    pair.context = TargetContext {
        slots: [position.slot(), target.slot(), second.slot(), ally.slot()],
        target: destination,
        other_acted: pending.acted.contains(&second),
        ally_acted: pending.acted.contains(&ally),
        ..TargetContext::default()
    };
    pair.last_action = last_action;
    let mut action_events = Vec::new();
    let name = state.pokemon(side).nickname.clone();
    turn::execute_action(
        state,
        side,
        action,
        command.pursuit,
        rules.moves,
        rules.items,
        rules.multipliers,
        rules.categories,
        rules.effectiveness,
        rules.weather,
        rng,
        if acted { &prior } else { &[] },
        false,
        &mut None,
        &mut action_events,
    )?;
    turn::check_unchecked_spikes_faint_after_action(state, side, &mut action_events);
    let locked = turn::battle_action_locked_before_menu(state, side);
    let pair = pair_mut(state);
    let context = mem::take(&mut pair.context);
    pair.last_action = false;
    pair.locked_targets
        .retain(|&(team, who, _)| (team, who) != (side, command.actor));
    if locked {
        pair.locked_targets.push((side, command.actor, destination));
    }
    if context.hit_primary {
        pending.damaged_by.push((target, position));
    }
    if context.hit_secondary {
        pending.damaged_by.push((second, position));
    }
    narrate_action(state, action, &name, &action_events);
    target.focus(state);
    position.focus(state);
    scene::action(
        state,
        before,
        position,
        action,
        context.moves,
        &action_events,
    );
    events.extend(action_events);
    Ok(())
}

fn narrate_action(
    state: &mut BattleCombatState,
    action: &BattleAction,
    name: &str,
    events: &[BattleEvent],
) {
    for event in events {
        let text = match event {
            BattleEvent::SwitchBlocked { .. } => format!("{name} can't switch!"),
            BattleEvent::ItemUsed { item_id, .. } => {
                let item = item_id.replace('_', " ");
                let target = match action {
                    BattleAction::PartyItem { party_index, .. } => state
                        .player_party
                        .get(*party_index)
                        .map_or(name, |mon| mon.nickname.as_str()),
                    _ => name,
                };
                format!("Used {item} on {target}!")
            }
            BattleEvent::SleepTurn { .. } => format!("{name} is asleep!"),
            BattleEvent::FrozenTurn { .. } => format!("{name} is frozen!"),
            BattleEvent::FullyParalyzed { .. } => format!("{name} is paralyzed!"),
            BattleEvent::ConfusionSelfDamage { .. } => format!("{name} hurt itself!"),
            BattleEvent::InfatuatedImmobilized { .. } => format!("{name} is in love!"),
            BattleEvent::Flinched { .. } => format!("{name} flinched!"),
            BattleEvent::RechargeTurn { .. } => format!("{name} must recharge!"),
            BattleEvent::NoPp { .. } => format!("{name} has no PP left!"),
            BattleEvent::DisabledMove { .. } => format!("{name}'s move is disabled!"),
            BattleEvent::DisobedienceIdle { .. } => format!("{name} won't obey!"),
            _ => continue,
        };
        pair_mut(state).narration.push(text);
    }
}

fn end_of_round(
    state: &mut BattleCombatState,
    rules: &Rules<'_>,
    rng: &mut dyn BattleRandomSource,
    events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    let before = scene::Field::capture(state);
    // The shared clocks tick once. Sandstorm's damage and all battler-local
    // counters visit each position, including a lone surviving partner.
    turn::apply_end_turn_weather(state, events);
    turn::apply_end_turn_safeguard(state, events);
    turn::apply_end_turn_screens(state, events);
    effects::tick_mist(state);
    scene::residual(state, before);
    effects::tick_delayed(state, rules, rng, events)?;
    let before = scene::Field::capture(state);
    for partner in [false, true] {
        if partner && state.weather == Weather::Sandstorm {
            turn::apply_end_turn_sandstorm_damage(state, events);
        }
        turn::apply_end_turn_leftovers(state, rules.items, events)?;
        for side in SIDES {
            turn::apply_post_action_residual_damage(state, side, events);
        }
        turn::apply_end_turn_trap(state, events);
        turn::apply_end_turn_perish_song(state, events);
        turn::apply_end_turn_mystery_berry(state, rules.moves, rules.items, events)?;
        turn::apply_end_turn_defrost(state, rng, events);
        for side in SIDES {
            if state.pokemon(side).hp > 0 {
                turn::apply_held_stat_boost(state, side, rules.items, rules.multipliers, events)?;
                turn::regional_food::end_turn(state, side, rules.moves, rules.multipliers, events)?;
                turn::apply_held_hp_healing(state, side, rules.items, events)?;
                turn::apply_held_status_healing(
                    state,
                    side,
                    rules.items,
                    rules.multipliers,
                    events,
                )?;
            }
        }
        turn::apply_end_turn_encore(state, events);
        turn::clear_end_turn_flinching(state);
        state.player_last_damage = None;
        state.enemy_last_damage = None;
        swap_both(state);
    }
    scene::residual(state, before);
    Ok(())
}
