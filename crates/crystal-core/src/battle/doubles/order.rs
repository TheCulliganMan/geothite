//! Plan all occupied positions before executing a single attack.

use std::cmp::Reverse;

use super::{
    Command, DoubleAction, DoubleTarget, MoveTargets, Position, Rules, active_index, move_targets,
};
use crate::battle::damage::Weather;
use crate::battle::turn::{
    self, BattleAction, BattleCombatState, BattleEvent, BattleSide, BattleTurnError,
    MovePriorityTable,
};
use crate::random::BattleRandomSource;

pub(super) fn initiative(
    state: &mut BattleCombatState,
    player: DoubleAction,
    partner: Option<DoubleAction>,
    rules: &Rules<'_>,
    priorities: &MovePriorityTable,
    rng: &mut dyn BattleRandomSource,
    events: &mut Vec<BattleEvent>,
) -> Result<Vec<Command>, BattleTurnError> {
    let mut commands = Vec::with_capacity(4);
    for partner in [false, true] {
        for side in [BattleSide::Player, BattleSide::Enemy] {
            let pos = Position { side, partner };
            pos.focus(state);
            turn::apply_berserk_gene_start_of_turn(
                state,
                side,
                rules.items,
                rules.multipliers,
                events,
            )?;
            if side == BattleSide::Player && state.player.hp > 0 {
                turn::activate_amulet_coin_for_player_battler(state, rules.items);
            }
            pos.focus(state);
        }
    }
    for (partner, action) in [(false, Some(player)), (true, partner)] {
        let Some(command) = action else { continue };
        let side = BattleSide::Player;
        let position = Position { side, partner };
        position.focus(state);
        turn::validate_active_battle_side_can_act(state, side, &command.action, false)?;
        if command.target == DoubleTarget::Partner && state.partner(side).is_none_or(|p| p.hp == 0)
        {
            return Err(BattleTurnError::InvalidDoubleTurn);
        }
        if let Some(index) = switch_index(&command.action)
            && commands
                .iter()
                .any(|prior: &Command| switch_index(&prior.command.action) == Some(index))
        {
            return Err(BattleTurnError::SwitchTargetAlreadyActive {
                side,
                party_index: index,
            });
        }
        commands.push(Command {
            position,
            actor: state.player_party_index,
            command,
            pursuit: false,
        });
        position.focus(state);
    }
    for partner in [false, true] {
        let side = BattleSide::Enemy;
        let position = Position { side, partner };
        if position.pokemon(state).hp == 0 {
            continue;
        }
        position.focus(state);
        let mut command = choose_move(state, rules, priorities, rng)?;
        if let BattleAction::Move { slot } = &command.action
            && turn::enemy_can_select_baton_pass(state, *slot, rules.moves)
            && let Some(party_index) = state.living_reserve_indices(side).find(|index| {
                !commands.iter().any(|other| {
                    other.position.side == side
                        && switch_index(&other.command.action) == Some(*index)
                })
            })
        {
            command.action = BattleAction::MoveSwitch {
                slot: *slot,
                party_index,
            };
        }
        commands.push(Command {
            position,
            actor: active_index(state, side),
            command,
            pursuit: false,
        });
        position.focus(state);
    }

    let mut ranked = Vec::with_capacity(commands.len());
    for command in &commands {
        let side = command.position.side;
        let target = Position {
            side: side.other(),
            partner: command.command.target == DoubleTarget::OtherOpponent,
        };
        command.position.focus(state);
        target.focus(state);
        let action = &command.command.action;
        let fallback = BattleAction::Move { slot: 0 };
        let opposing_action = commands
            .iter()
            .find(|c| c.position == target)
            .map_or(&fallback, |c| &c.command.action);
        let priority = turn::action_priority(
            state,
            side,
            action,
            opposing_action,
            rules.moves,
            rules.items,
            priorities,
        )?;
        let name = turn::effective_action_move_name_for_priority(state, side, action)?;
        let effect = name
            .as_ref()
            .and_then(|name| rules.moves.get(name))
            .map(|data| data.effect.as_str());
        let pursuit = priority == 11 && effect == Some("PURSUIT");
        let priority = match effect {
            Some("PROTECT" | "ENDURE") => 3,
            Some("PRIORITY_HIT") => 1,
            Some("FORCE_SWITCH") => -6,
            Some("COUNTER" | "MIRROR_COAT") => -5,
            _ if pursuit => 11,
            Some(_) => priority.saturating_sub(priorities.base_priority),
            None if matches!(
                action,
                BattleAction::Item { .. } | BattleAction::PartyItem { .. }
            ) =>
            {
                9
            }
            None => priority,
        };
        let (quick, speed, tie) = if priority >= 9 {
            // Menu actions are performed in position order. This also keeps
            // two sequential recovery items consistent with inventory preview.
            (false, u16::from(!command.position.partner), 0)
        } else {
            let quick = turn::quick_claw_parameter(state, side, rules.items)?
                .is_some_and(|rate| rng.battle_random_byte() < rate);
            (
                quick,
                turn::battle_speed(state, side, rules.multipliers)?,
                rng.battle_random_byte(),
            )
        };
        ranked.push((
            (priority, quick, speed, tie),
            Command {
                pursuit,
                ..command.clone()
            },
        ));
        target.focus(state);
        command.position.focus(state);
    }
    ranked.sort_by_key(|(rank, _)| Reverse(*rank));
    Ok(ranked.into_iter().map(|(_, command)| command).collect())
}

fn switch_index(action: &BattleAction) -> Option<usize> {
    match action {
        BattleAction::MoveSwitch { party_index, .. } | BattleAction::Switch { party_index } => {
            Some(*party_index)
        }
        _ => None,
    }
}

// Score legal targets separately. Spread actions use the sum of both forecasts,
// and a live grounded ally makes indiscriminate attacks less attractive.
fn choose_move(
    state: &mut BattleCombatState,
    rules: &Rules<'_>,
    priorities: &MovePriorityTable,
    rng: &mut dyn BattleRandomSource,
) -> Result<DoubleAction, BattleTurnError> {
    let side = BattleSide::Enemy;
    let candidates = turn::battle_moves(state, side)
        .iter()
        .enumerate()
        .filter(|(_, learned)| {
            learned.current_pp > 0
                && state
                    .enemy_disable
                    .as_ref()
                    .is_none_or(|d| d.turns_remaining == 0 || d.move_name != learned.name)
        })
        .map(|(slot, learned)| (slot, learned.name.clone()))
        .collect::<Vec<_>>();
    let mut best = None;
    for (slot, name) in candidates {
        let data = rules
            .moves
            .get(&name)
            .ok_or_else(|| BattleTurnError::MissingMoveData {
                side,
                move_name: name.clone(),
            })?;
        let range = move_targets(data, &state.enemy);
        let weather = turn::direct_weather_effect(data);
        let mut scores = [0, 0];
        for (index, score) in scores.iter_mut().enumerate() {
            let position = Position {
                side: BattleSide::Player,
                partner: index == 1,
            };
            if position.pokemon(state).hp == 0 {
                continue;
            }
            position.focus(state);
            let view = turn::preview_battle_move(
                state,
                side,
                data,
                rules.items,
                priorities,
                rules.multipliers,
                rules.categories,
                rules.effectiveness,
                rules.weather,
            )?;
            let hp = i32::from(state.player.hp.max(1));
            let urgency = match data.effect.as_str() {
                _ if weather == Some(state.weather) => -30,
                "RAIN_DANCE" | "SUNNY_DAY"
                    if weather.is_some_and(|w| partner_benefits_from_weather(state, rules, w)) =>
                {
                    65
                }
                "HEAL" | "MORNING_SUN" | "SYNTHESIS" | "MOONLIGHT" => {
                    if state.enemy.hp <= state.enemy.max_hp / 2 {
                        90
                    } else {
                        0
                    }
                }
                "PROTECT" | "ENDURE" if state.enemy_protect_counter > 0 => 0,
                "SPLASH" | "TELEPORT" => 0,
                "BATON_PASS" if state.living_reserve_indices(side).next().is_none() => 0,
                "SLEEP" | "POISON" | "TOXIC" | "PARALYZE" => {
                    if state.player.status.is_some() {
                        0
                    } else {
                        40
                    }
                }
                _ => 18,
            };
            *score = if let Some([low, high]) = view.damage_on_hit {
                let damage = (i32::from(low) + i32::from(high)) / 2;
                (damage.min(hp) * 100 / hp + if damage >= hp { 50 } else { 0 })
                    * i32::from(view.accuracy)
                    / 100
            } else {
                urgency
            };
            position.focus(state);
        }
        let target = if scores[1] > scores[0]
            || (scores[0] == scores[1] && rng.battle_random_byte() < 128)
        {
            DoubleTarget::OtherOpponent
        } else {
            DoubleTarget::Opponent
        };
        let mut score = match range {
            MoveTargets::AllOpponents | MoveTargets::Others => scores[0] + scores[1],
            _ => scores[0].max(scores[1]),
        };
        if range == MoveTargets::Others
            && state.partner(side).is_some_and(|p| {
                p.hp > 0
                    && !(data.move_type == "GROUND"
                        && (p.species.type1 == "FLYING" || p.species.type2 == "FLYING"))
            })
        {
            score -= 45;
        }
        if data.effect == "SELFDESTRUCT" && state.enemy.hp > state.enemy.max_hp / 3 {
            score -= 80;
        }
        let value = score + i32::from(rng.battle_random_byte() % 24);
        if best
            .as_ref()
            .is_none_or(|(previous, _, _)| value > *previous)
        {
            best = Some((value, slot, target));
        }
    }
    let (_, slot, target) = best.unwrap_or((0, 0, DoubleTarget::Opponent));
    let target = if turn::battle_moves(state, side)
        .get(slot)
        .and_then(|learned| rules.moves.get(&learned.name))
        .is_some_and(|data| move_targets(data, &state.enemy) == MoveTargets::Selected)
    {
        target
    } else {
        DoubleTarget::Automatic
    };
    Ok(DoubleAction {
        action: BattleAction::Move { slot },
        target,
    })
}

// Use the live partner's moves so the trainer adapts to replacements and
// scaled rematch teams. A likely knockout still outranks setting up weather.
fn partner_benefits_from_weather(
    state: &BattleCombatState,
    rules: &Rules<'_>,
    weather: Weather,
) -> bool {
    let Some(partner) = state.partner(BattleSide::Enemy).filter(|p| p.hp > 0) else {
        return false;
    };
    partner
        .moves
        .iter()
        .filter(|learned| learned.current_pp > 0)
        .filter_map(|learned| rules.moves.get(&learned.name))
        .any(|data| match weather {
            Weather::Rain => {
                data.effect == "THUNDER" || (data.power > 0 && data.move_type == "WATER")
            }
            Weather::Sun => {
                data.effect == "SOLARBEAM" || (data.power > 0 && data.move_type == "FIRE")
            }
            _ => false,
        })
}
